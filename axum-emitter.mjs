import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  createTypeSpecLibrary,
  emitFile,
  getBaseFileName,
  getDiscriminator,
  getDoc,
  getEncode,
  getFormat,
  getMaxItems,
  getMaxLength,
  getMaxValueAsNumeric,
  getMaxValueExclusiveAsNumeric,
  getMinItems,
  getMinLength,
  getMinValueAsNumeric,
  getMinValueExclusiveAsNumeric,
  getPattern,
  getSourceLocation,
  getSummary,
  isArrayModelType,
  isNullType,
  isRecordModelType,
  isService,
  isVoidType,
  joinPaths,
  MANIFEST,
  navigateTypesInNamespace,
  NoTarget,
  paramMessage,
  resolveEncodedName,
  serializeValueAsJson,
} from "@typespec/compiler";
import { getAllHttpServices, getHeaderFieldName, getHttpPart, isSharedRoute } from "@typespec/http";
import { getExtensions } from "@typespec/openapi";
import { getOneOf } from "@typespec/openapi3";
import { getNs, isAttribute, isUnwrapped } from "@typespec/xml";

// Strict and reserved Rust 2024 keywords that can result from snake_case conversion.
const rustKeywords = new Set([
  "abstract",
  "as",
  "async",
  "await",
  "become",
  "box",
  "break",
  "const",
  "continue",
  "crate",
  "do",
  "dyn",
  "else",
  "enum",
  "extern",
  "false",
  "final",
  "fn",
  "for",
  "gen",
  "if",
  "impl",
  "in",
  "let",
  "loop",
  "macro",
  "match",
  "mod",
  "move",
  "mut",
  "override",
  "priv",
  "pub",
  "ref",
  "return",
  "self",
  "static",
  "struct",
  "super",
  "trait",
  "true",
  "try",
  "type",
  "typeof",
  "unsafe",
  "unsized",
  "use",
  "virtual",
  "where",
  "while",
  "yield",
]);

export const $lib = createTypeSpecLibrary({
  name: "axum",
  emitter: {
    options: {
      type: "object",
      additionalProperties: false,
      properties: {
        stub: { type: "boolean" },
        service: { type: "string", nullable: true },
        "deny-unknown-fields": { type: "boolean" },
      },
    },
  },
  diagnostics: {
    "format-failed": {
      severity: "error",
      messages: { default: paramMessage`rustfmt failed for ${"filename"}. ${"reason"}` },
    },
    unsupported: {
      severity: "error",
      messages: { default: paramMessage`${"reason"}` },
    },
  },
});

/**
 * Emitter entry point. Selects the HTTP service (optionally by `service`), converts each
 * operation into a trait method and route, renders the payload models and authorization
 * types, formats the result with rustfmt, and writes `<service>_api.rs`. Anything the
 * emitter cannot represent is reported as an `unsupported` diagnostic and nothing is written.
 *
 * @param {object} context Emitter context from the TypeSpec compiler.
 * @param {object} context.program The compiled TypeSpec program.
 * @param {string} context.emitterOutputDir Directory the Rust file is written to.
 * @param {object} context.options Emitter options (`stub`, `service`, `deny-unknown-fields`).
 */
export async function $onEmit({ program, emitterOutputDir, options }) {
  const [services, diagnostics] = getAllHttpServices(program);
  program.reportDiagnostics(diagnostics);
  if (program.hasError()) return;

  const reportUnsupported = (target, reason) => {
    $lib.reportDiagnostic(program, { code: "unsupported", target, format: { reason } });
  };

  // `service` picks one service by namespace name, so a contract can import
  // another service's models without emitting its operations.
  const selected = options.service
    ? services.filter((candidate) => candidate.namespace.name === options.service)
    : services;
  const [service] = selected;
  if (
    selected.length !== 1 ||
    !isService(program, service.namespace) ||
    !/^[A-Z][A-Za-z0-9]*$/.test(service.namespace.name) ||
    !service.operations.length
  ) {
    reportUnsupported(
      NoTarget,
      options.service
        ? `Expected one @service named ${options.service} with HTTP operations.`
        : "Expected one named @service with HTTP operations.",
    );
    return;
  }

  const methods = [];
  const stubMethods = [];
  const credentialSources = new Set();
  let hasResponseResult = false;
  const payloadModels = new Map();
  const operationNameCounts = new Map();
  for (const { operation } of service.operations) {
    const name = rustIdentifier(operation.name);
    operationNameCounts.set(name, (operationNameCounts.get(name) ?? 0) + 1);
  }
  const methodNames = new Set();
  const routes = new Map();
  const queryModels = new Map();
  const inputNames = new Set([`${service.namespace.name}Api`, "State", "Json", "Future"]);
  const wireTypes = new Set();
  if (service.operations.some((endpoint) => rustAuthorization(endpoint.authentication ?? service.authentication)[0])) {
    for (const name of [
      "Credential",
      "CredentialRequirement",
      "AuthorizationError",
      "Authorizer",
      "CredentialSource",
      "RequiredCredential",
    ])
      inputNames.add(name);
  }
  const modelNames = new Set();
  navigateTypesInNamespace(service.namespace, {
    model: (model) => {
      if (model.name) modelNames.add(rustModelName(model.name));
    },
  });
  const layout = createPayloadLayout();
  const typedHttp = createTypedHttp(program, payloadModels, inputNames, rustIdentifier, wireTypes, modelNames, layout);
  for (const endpoint of service.operations) {
    const { operation, parameters, verb } = endpoint;
    const baseName = rustIdentifier(operation.name);
    const name = operationNameCounts.get(baseName) > 1 ? scopedOperationName(operation, service.namespace) : baseName;
    if (!/^[a-z][a-z0-9_]*$/.test(name) || methodNames.has(name)) {
      reportUnsupported(operation, "Expected a distinct operation name usable in Rust.");
      continue;
    }
    const [authorization, authorizationError] = rustAuthorization(endpoint.authentication ?? service.authentication);
    if (authorizationError) {
      reportUnsupported(operation, authorizationError);
      continue;
    }
    if (endpoint.overloading || endpoint.overloads?.length) {
      reportUnsupported(operation, "Overloaded HTTP operations are unsupported.");
      continue;
    }
    if (!["get", "head", "put", "post", "patch", "delete"].includes(verb)) {
      reportUnsupported(operation, `HTTP method ${verb.toUpperCase()} is unsupported.`);
      continue;
    }
    const [bindings, bindingError] = rustParameters(program, endpoint, name, wireTypes);
    if (bindingError) {
      reportUnsupported(operation, `${verb.toUpperCase()} ${endpoint.path}: ${bindingError}`);
      continue;
    }

    const operationRoutes = bindings.routes.map(({ path, shape }) => ({
      path,
      shape,
      route: routes.get(shape) ?? { path, handlers: new Map() },
    }));
    const body = parameters.body;
    const selection = {
      query: bindings.querySelector,
      media: body?.contentTypes ?? [],
      shared: isSharedRoute(program, operation),
    };
    const collision = operationRoutes.find(({ route }) => {
      const existing = route.handlers.get(verb);
      return existing && !canShareHandler(existing, selection, authorization);
    });
    if (collision) {
      reportUnsupported(
        operation,
        `Axum route collision for ${verb.toUpperCase()} ${collision.path} and ${collision.route.path}.`,
      );
      continue;
    }
    if (verb === "head" && body) {
      reportUnsupported(operation, "HEAD requests with a body are unsupported.");
      continue;
    }
    const { query } = bindings;
    const operationInputs = [...bindings.typeNames, ...(query ? [query.name] : [])];
    const duplicateInput = operationInputs.find((input) => inputNames.has(input));
    if (duplicateInput) {
      reportUnsupported(operation, `Generated input type ${duplicateInput} is already in use.`);
      continue;
    }

    for (const input of operationInputs) inputNames.add(input);
    let response;
    let requestArguments;
    let responseResult;
    try {
      const stem = operationTypeStem(name);
      const result = typedHttp.response(stem, endpoint.responses, verb, Boolean(body));
      response = result.type;
      responseResult = result.responseResult;
      requestArguments = typedHttp.request(stem, bindings, body, result.accept, operationRoutes[0]);
    } catch (error) {
      if (!(error instanceof UnsupportedBinding)) throw error;
      reportUnsupported(operation, `${verb.toUpperCase()} ${endpoint.path}: ${error.message}`);
      continue;
    }

    if (query) {
      if (query.validation.length) {
        query.validationError = queryValidationErrorModel(program, endpoint.responses);
      }
      queryModels.set(query.name, query);
    }
    const argumentsList = ["state: State<Self::State>"];
    if (authorization) {
      for (const { source } of authorization.flat()) credentialSources.add(source);
      argumentsList.push("authorization: axum::Extension<std::sync::Arc<Self::AuthContext>>");
    }
    argumentsList.push(...requestArguments);
    const names = argumentsList.map((argument) => argument.split(":")[0]);
    if (new Set(names).size !== names.length) {
      reportUnsupported(operation, `${verb.toUpperCase()} ${endpoint.path}: Conflicting handler argument names.`);
      continue;
    }
    methodNames.add(name);
    const handler = { name, authorization, responseResult, argumentsList, selection };
    if (responseResult) hasResponseResult = true;
    for (const { shape, route } of operationRoutes) {
      const existing = route.handlers.get(verb);
      route.handlers.set(
        verb,
        existing ? { authorization, alternatives: [...(existing.alternatives ?? [existing]), handler] } : handler,
      );
      routes.set(shape, route);
    }
    // The trait method and its stub implementation carry the same documentation.
    const methodDocs = (indent) => [
      ...rustDocs(program, operation, indent),
      ...bindings.headers.map(
        ({ name: header, optional }) =>
          `${indent}/// Request header: \`${header}\` (${optional ? "optional" : "required"}).`,
      ),
    ];
    methods.push(
      [
        ...methodDocs("    "),
        `    fn ${name}(`,
        ...argumentsList.map((argument) => `        ${argument},`),
        `    ) -> impl Future<Output = ${response}> + Send;`,
      ].join("\n"),
    );
    if (options.stub) {
      stubMethods.push(
        [
          ...methodDocs("        "),
          `        async fn ${name}(`,
          ...argumentsList.map((argument) => `            _${argument},`),
          `        )${response === "()" ? "" : ` -> ${response}`} {`,
          "            unimplemented!()",
          "        }",
        ].join("\n"),
      );
    }
  }

  if (program.hasError()) return;

  for (const type of wireTypes) inputNames.add(type);
  const models = renderPayloadModels(
    program,
    payloadModels,
    inputNames,
    rustIdentifier,
    reportUnsupported,
    wireTypes,
    layout,
    options["deny-unknown-fields"] !== false,
  );
  if (program.hasError() || program.compilerOptions.dryRun) return;

  const traitName = `${service.namespace.name}Api`;
  const routerCalls = [];
  for (const { path, handlers: routeHandlers } of routes.values()) {
    const handlers = [];
    const ordered = [...routeHandlers].sort(([left], [right]) => (left === "head") - (right === "head"));
    if (ordered.some(([, handler]) => handler.authorization)) {
      for (const [index, [verb, handler]] of ordered.entries()) {
        const indent = index ? "                    " : "                ";
        if (index) handlers.push("                .merge(");
        handlers.push(
          `${index ? indent : "            "}axum::routing::MethodRouter::new()`,
          ...renderRouteHandler(verb, handler, indent),
        );
        if (handler.authorization) handlers.push(...renderAuthLayer(handler.authorization, indent));
        if (index) {
          handlers[handlers.length - 1] += ",";
          handlers.push("                )");
        }
      }
    } else {
      handlers.push("            axum::routing::MethodRouter::new()");
      for (const [verb, handler] of ordered) handlers.push(...renderRouteHandler(verb, handler, "                "));
    }
    routerCalls.push("        .route(", `            ${JSON.stringify(path)},`, `${handlers.join("\n")},`, "        )");
  }

  const queryErrors = renderQueryError(queryModels);
  const typesUseJson = queryErrors.length > 0;
  const hasAuthorization = credentialSources.size > 0;
  const typeDeclarations = [
    ...Array.from(queryModels.values()).flatMap(renderQueryModel),
    ...([...queryModels.values()].some(({ objects }) => objects.length)
      ? ["", ...helpers.queryObject.trim().split("\n")]
      : []),
    ...[...wireTypes].flatMap((type) => ["", ...helpers[type].trim().split("\n")]),
    ...models,
    ...queryErrors,
    ...typedHttp.declarations(),
    ...(hasAuthorization ? renderAuthorization(credentialSources) : []),
  ];
  const mimeImports = [...typedHttp.mimeImports].sort();
  const typesImports = [...(typesUseJson ? ["Json"] : []), ...mimeImports.filter((name) => name !== "Mime")];
  const types = typeDeclarations.length
    ? [
        "",
        "pub mod types {",
        ...(typesImports.length ? [`    ${renderImport("super", typesImports)}`] : []),
        ...typeDeclarations.slice(typesImports.length ? 0 : 1).map((line) => (line ? `    ${line}` : "")),
        "}",
      ]
    : [];

  const moduleDocs = rustDocs(program, service.namespace, "", "//!");
  const content = [
    ...(moduleDocs.length ? [...moduleDocs, ""] : []),
    "use axum::extract::State;",
    ...(hasResponseResult ? ["use axum::http::StatusCode;"] : []),
    ...(typesUseJson ? ["use axum::Json;"] : []),
    ...(mimeImports.length ? [renderImport("mime", mimeImports)] : []),
    "use std::future::Future;",
    "",
    ...(hasAuthorization
      ? [
          "/// Build the API routes using the given state and credential verifier.",
          `pub fn router<T: ${traitName} + 'static>(`,
          "    state: T::State,",
          "    authorize: impl types::Authorizer<T::State, T::AuthContext>,",
          ") -> axum::Router {",
        ]
      : [
          "/// Build the API routes with state still to be supplied by the caller.",
          `pub fn router<T: ${traitName} + 'static>() -> axum::Router<T::State> {`,
        ]),
    "    axum::Router::new()",
    ...routerCalls,
    ...(hasAuthorization ? ["        .with_state(state)"] : []),
    "}",
    "",
    ...rustDocs(program, service.namespace, ""),
    `pub trait ${traitName} {`,
    "    type State: Clone + Send + Sync + 'static;",
    ...(hasAuthorization ? ["    type AuthContext: Send + Sync + 'static;"] : []),
    ...typedHttp.associatedTypes.map((type) => `    type ${type}: serde::Serialize + Send;`),
    "",
    methods.join("\n\n"),
    "}",
    ...types,
    ...renderCompileTest(traitName, stubMethods, hasAuthorization, typedHttp.associatedTypes),
    "",
  ].join("\n");
  const filename = `${snakeCase(service.namespace.name)}_api.rs`;
  const source = getBaseFileName(getSourceLocation(service.namespace).file.path);
  const result = spawnSync("rustfmt", ["--edition", "2024", "--emit", "stdout"], {
    input: content,
    encoding: "utf8",
    maxBuffer: Math.max(1024 * 1024, Buffer.byteLength(content) * 4),
  });
  if (result.error || result.status !== 0) {
    $lib.reportDiagnostic(program, {
      code: "format-failed",
      target: service.namespace,
      format: {
        filename,
        reason: result.error?.message || result.stderr?.trim() || `rustfmt exited with status ${result.status}.`,
      },
    });
    return;
  }

  const rust = result.stdout;
  await emitFile(program, {
    path: joinPaths(emitterOutputDir, filename),
    content: [
      "// @generated by the TypeSpec Axum emitter. DO NOT EDIT.",
      `// File             ${filename}`,
      `// TypeSpec source  ${JSON.stringify(source)}`,
      `// Rust SHA-256     ${createHash("sha256").update(rust, "utf8").digest("hex")}`,
      `// TypeSpec version ${MANIFEST.version}`,
      "",
      rust,
    ].join("\n"),
  });
}

/**
 * Renders a `use` declaration, using braces when several names are imported.
 */
function renderImport(module, names) {
  const items = names.length === 1 ? names[0] : `{${names.join(", ")}}`;
  return `use ${module}::${items};`;
}

/**
 * Renders one `.get(...)`-style route call. Operations that share a route (by content type
 * or query value) are rendered with a dispatching handler instead.
 *
 * @param {string} verb Axum routing method name, such as `get` or `post`.
 * @param {object} handler Handler description, or a group of shared-route alternatives.
 * @param {string} indent Indentation prefix for each emitted line.
 * @returns {string[]} Lines of Rust.
 */
function renderRouteHandler(verb, handler, indent) {
  if (handler.alternatives || handler.selection?.query) {
    return renderSharedHandler(verb, handler.alternatives ?? [handler], indent);
  }
  const body = renderHandler(handler, indent);
  body[0] = `${indent}.${verb}(${body[0]}`;
  body[body.length - 1] += ")";
  return body;
}

/**
 * Decides whether an operation can join an existing handler on the same method and path.
 * Both must have identical authorization, and the request must be distinguishable: a
 * different value for the same query parameter, or disjoint request content types.
 *
 * @returns {boolean}
 */
function canShareHandler(existing, selection, authorization) {
  if (JSON.stringify(existing.authorization) !== JSON.stringify(authorization)) return false;
  return (existing.alternatives ?? [existing]).every(({ selection: prior }) => {
    if (prior.query || selection.query) {
      if (!prior.query || !selection.query) return true;
      return prior.query.name === selection.query.name && prior.query.value !== selection.query.value;
    }
    return (
      prior.shared &&
      selection.shared &&
      prior.media.length &&
      selection.media.length &&
      !prior.media.some((contentType) => selection.media.includes(contentType))
    );
  });
}

/**
 * Renders the handler expression for one operation: either the bare trait method, or a
 * closure that wraps its `Result` into a JSON or status-only response.
 *
 * @returns {string[]} Lines of Rust.
 */
function renderHandler({ name, responseResult, argumentsList }, indent) {
  if (!responseResult) return [`T::${name}`];
  const args = argumentsList.map((argument) => argument.split(":")[0]).join(", ");
  const errors = responseResult.errorStatuses ? `Some(&${JSON.stringify(responseResult.errorStatuses)})` : "None";
  const result = `T::${name}(${args}).await`;
  const response = responseResult.empty
    ? `types::status_result(${result}, ${responseResult.successStatus}, ${errors})`
    : `types::json_result(${result}, ${errors})`;
  return [`|${args}| async move {`, `${indent}    ${response}`, `${indent}}`];
}

/**
 * Renders a handler for operations that share a verb and path. It dispatches on the
 * `?name=value` query selector first, then on the request `Content-Type`, and delegates to
 * the matching operation's handler. Falls back to 415 or 404 when nothing matches.
 *
 * @returns {string[]} Lines of Rust.
 */
function renderSharedHandler(verb, handlers, indent) {
  const candidates = handlers.filter(({ selection }) => !selection.query);
  const mediaDispatch = candidates.length > 1;
  const lines = [`${indent}.${verb}(|State(state): State<T::State>, request: axum::extract::Request| async move {`];
  if (mediaDispatch)
    lines.push(
      `${indent}    let media = match types::body_media(request.headers()) {`,
      `${indent}        Ok(media) => media,`,
      `${indent}        Err(error) => return axum::response::IntoResponse::into_response(error),`,
      `${indent}    };`,
    );
  const ordered = [...handlers.filter(({ selection }) => selection.query), ...candidates];
  for (const handler of ordered) {
    const { query, media } = handler.selection;
    const condition = query
      ? `form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes()).any(|(name, value)| name == ${quote(query.name)} && value == ${quote(query.value)})`
      : mediaDispatch
        ? `matches!(media.as_ref().map(Mime::essence_str), ${media.map((value) => `Some(${quote(value)})`).join(" | ")})`
        : undefined;
    if (condition) lines.push(`${indent}    if ${condition} {`);
    const prefix = indent + (condition ? "        " : "    ");
    const call = renderHandler(handler, prefix + "    ");
    lines.push(
      `${prefix}${condition ? "return " : ""}axum::handler::Handler::call(`,
      `${prefix}    ${call[0]}`,
      ...call.slice(1),
    );
    lines[lines.length - 1] += ",";
    lines.push(`${prefix}    request,`, `${prefix}    state,`, `${prefix}).await${condition ? ";" : ""}`);
    if (condition) lines.push(`${indent}    }`);
  }
  if (candidates.length !== 1) {
    const status = mediaDispatch ? "UNSUPPORTED_MEDIA_TYPE" : "NOT_FOUND";
    lines.push(`${indent}    axum::response::IntoResponse::into_response(axum::http::StatusCode::${status})`);
  }
  lines.push(`${indent}})`);
  return lines;
}

/**
 * Renders the `compile_test` module for `stub` output: a stub trait implementation whose
 * handlers are `unimplemented!()`, plus a test that builds the router.
 *
 * @returns {string[]} Lines of Rust, or none when there are no methods.
 */
function renderCompileTest(traitName, methods, hasAuthorization, associatedTypes) {
  if (!methods.length) return [];
  return [
    "",
    "#[cfg(test)]",
    "mod compile_test {",
    "    use super::*;",
    "",
    "    struct Stub;",
    "",
    `    impl ${traitName} for Stub {`,
    "        type State = ();",
    "",
    ...(hasAuthorization ? ["        type AuthContext = ();", ""] : []),
    ...associatedTypes.map((type) => `        type ${type} = ();`),
    methods.join("\n\n"),
    "    }",
    "",
    ...(hasAuthorization
      ? [
          "    async fn authorize(_: (), _: Vec<types::CredentialRequirement>) -> Result<(), types::AuthorizationError> {",
          "        Err(types::AuthorizationError::Unauthorized)",
          "    }",
          "",
        ]
      : []),
    "    #[test]",
    "    fn builds_router() {",
    hasAuthorization
      ? "        let _: axum::Router = router::<Stub>((), authorize);"
      : "        let _: axum::Router = router::<Stub>().with_state(());",
    "    }",
    "}",
  ];
}

/**
 * Renders a query-string struct together with its `FromRequestParts` implementation. The
 * implementation decodes the query, parses bracketed object parameters, and applies
 * integer bound checks, returning 400 on failure.
 *
 * @returns {string[]} Lines of Rust.
 */
function renderQueryModel({ name, fields, validation, validationError, enumLines, objects }) {
  return [
    "",
    payloadDerives,
    `pub struct ${name} {`,
    ...fields,
    "}",
    ...enumLines,
    "",
    `impl<S: Send + Sync> axum::extract::FromRequestParts<S> for ${name} {`,
    "    type Rejection = axum::response::Response;",
    "",
    "    async fn from_request_parts(",
    "        parts: &mut axum::http::request::Parts,",
    "        _state: &S,",
    "    ) -> Result<Self, Self::Rejection> {",
    `        let ${objects.length ? "mut " : ""}input: Self = serde_html_form::from_str(parts.uri.query().unwrap_or_default())`,
    "            .map_err(|_| axum::response::IntoResponse::into_response(axum::http::StatusCode::BAD_REQUEST))?;",
    ...objects.map(
      ({ field, wire, members, nullable }) =>
        `        input.${field} = parse_query_object(parts.uri.query().unwrap_or_default(), ${quote(wire)}, ${members ? `Some(&[${members.map(([name, json]) => `(${quote(name)}, ${json})`).join(", ")}])` : "None"}, ${nullable})` +
        `.map_err(axum::response::IntoResponse::into_response)?${nullable ? "" : ".flatten()"};`,
    ),
    ...validation.flatMap(({ field, optional, minimum, maximum, message }) => {
      const value = optional ? "value" : `input.${field}`;
      let invalid;
      if (minimum !== undefined && maximum !== undefined) {
        invalid = `!(${minimum}..=${maximum}).contains(&${value})`;
      } else if (minimum !== undefined) {
        invalid = `${value} < ${minimum}`;
      } else {
        invalid = `${value} > ${maximum}`;
      }
      const condition = optional ? `input.${field}.is_some_and(|value| ${invalid})` : invalid;
      const explanation = JSON.stringify(message);
      const rejection = validationError
        ? [
            `            return Err(invalid_query(${validationError} {`,
            "                code: axum::http::StatusCode::BAD_REQUEST.as_u16().into(),",
            `                message: ${explanation}.into(),`,
            "            }));",
          ]
        : [`            return Err(fallback_query_error(${explanation}));`];
      return [`        if ${condition} {`, ...rejection, "        }"];
    }),
    "        Ok(input)",
    "    }",
    "}",
  ];
}

/**
 * Renders the helpers that build 400 responses for failed query validation. A fallback
 * `{code, message}` body is emitted only when some operation lacks its own error model.
 *
 * @returns {string[]} Lines of Rust, empty when no query validation exists.
 */
function renderQueryError(queryModels) {
  const validatedQueries = [...queryModels.values()].filter(({ validation }) => validation.length);
  if (!validatedQueries.length) return [];

  const lines = [
    "",
    "fn invalid_query(body: impl serde::Serialize) -> axum::response::Response {",
    "    let status = axum::http::StatusCode::BAD_REQUEST;",
    "    axum::response::IntoResponse::into_response((status, Json(body)))",
    "}",
  ];
  if (validatedQueries.every(({ validationError }) => validationError)) return lines;

  return [
    ...lines,
    "",
    "fn fallback_query_error(message: &'static str) -> axum::response::Response {",
    "    #[derive(serde::Serialize)]",
    "    struct ValidationError {",
    "        code: u16,",
    "        message: &'static str,",
    "    }",
    "",
    "    invalid_query(ValidationError {",
    "        code: axum::http::StatusCode::BAD_REQUEST.as_u16(),",
    "        message,",
    "    })",
    "}",
  ];
}

/**
 * Converts a TypeSpec name to `snake_case`, splitting acronyms and camelCase boundaries.
 */
function snakeCase(name) {
  return name
    .replace(/([A-Z]+)([A-Z][a-z])/g, "$1_$2")
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .toLowerCase();
}

/**
 * Converts a name to a snake_case Rust identifier, suffixing `_` when it is a keyword.
 */
function rustIdentifier(name) {
  const snake = snakeCase(name.replace(/[-/']/g, "_"));
  return rustKeywords.has(snake) ? `${snake}_` : snake;
}

/**
 * Builds the Rust method name for an operation, prefixing any enclosing interface and
 * namespaces below the service namespace so that same-named operations stay distinct.
 */
function scopedOperationName(operation, serviceNamespace) {
  const names = [operation.name];
  if (operation.interface) names.unshift(operation.interface.name);
  for (
    let namespace = operation.namespace;
    namespace && namespace !== serviceNamespace;
    namespace = namespace.namespace
  ) {
    names.unshift(namespace.name);
  }
  return rustIdentifier(names.join("_"));
}

/**
 * Converts a snake_case name to PascalCase, for deriving type names from operations.
 */
function operationTypeStem(name) {
  return name
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join("");
}

/**
 * Maps a TypeSpec model name to a valid Rust type name.
 *
 * @returns {string|undefined} The PascalCase name, or `undefined` if the name cannot be mapped.
 */
function rustModelName(name) {
  name = name.replace(/^_+/, "");
  if (/^[A-Z][A-Za-z0-9]*$/.test(name)) return name;
  if (/^[A-Za-z][A-Za-z0-9]*(?:[-_.][A-Za-z0-9]+)*$/.test(name)) {
    return operationTypeStem(snakeCase(name.replace(/[-.]/g, "_")));
  }
}

/**
 * Translates an operation's path, query and header parameters into Rust. Produces route
 * patterns, the path and query extractors (with validation and any helper enums or
 * structs), header requirements, and the query selector used by shared routes.
 *
 * @returns {Array} A one-element array with the translated parameters, or
 * `[undefined, reason]` when the parameters are unsupported.
 */
function rustParameters(program, endpoint, operationName, wireTypes) {
  const queryFields = [];
  const queryValidation = [];
  const queryObjects = [];
  const queryNames = new Set();
  const enumLines = [];
  const pathTypes = [];
  const typeNames = [];
  const headers = [];
  const headerNames = new Set();
  const captures = new Map();
  let optionalCapture;

  for (const parameter of endpoint.parameters.parameters) {
    const { type: kind, name, param } = parameter;
    const identifier = kind === "query" ? name.replace(/^\$/, "").replace(/\[\]$/, "") : name;
    const nullable = kind === "query" ? nullableMember(program, param.type) : undefined;
    const declaredType = nullable ?? param.type;
    const array = kind === "query" && parameter.explode && program.checker.isStdType(declaredType, "Array");
    const valueType = array ? declaredType.indexer.value : declaredType;
    let rustType = kind === "header" ? rustScalar(program, valueType) : parameterScalar(program, valueType, wireTypes);
    const values = kind !== "header" && stringLiterals(valueType);
    const typeLines = kind === "path" ? pathTypes : enumLines;
    const typeStem = operationTypeStem(operationName) + operationTypeStem(rustIdentifier(identifier));
    if (values) {
      rustType = typeStem + (kind === "path" ? "Path" : "");
      const lines = renderLiteralEnum(rustType, values);
      if (!lines) return [undefined, `Unsupported string literals for ${kind} parameter "${name}".`];
      typeLines.push(...lines);
      typeNames.push(rustType);
    }
    if (array && rustType) rustType = `Vec<${rustType}>`;
    let listAlias;
    if (!rustType && valueType.kind === "Union") {
      const union = parameterUnion(program, valueType, kind, parameter.explode, typeStem);
      if (union) {
        rustType = union.type;
        typeLines.push(...union.lines);
        typeNames.push(...union.names);
        listAlias = union.listAlias;
      }
    }
    const object =
      !rustType && kind === "query" && param.optional && param.defaultValue === undefined
        ? queryObjectType(program, valueType, typeStem)
        : undefined;
    if (object) {
      rustType = object.type;
      enumLines.push(...object.lines);
      if (object.named) typeNames.push(rustType);
    }
    if (kind === "header") {
      const wireName = name.toLowerCase();
      if (wireName === "content-type" && endpoint.parameters.body) continue;
      const list = program.checker.isStdType(param.type, "Array");
      const item = list ? param.type.indexer.value : param.type;
      const allowed = stringLiterals(item);
      if (
        wireName === "content-type" ||
        (!allowed && rustScalar(program, item) !== "String") ||
        !isHttpHeaderName(wireName) ||
        headerNames.has(wireName) ||
        getEncode(program, param) ||
        param.defaultValue !== undefined
      ) {
        return [
          undefined,
          `Unsupported request header "${name}". Expected a distinct plain string header other than Content-Type.`,
        ];
      }
      headerNames.add(wireName);
      headers.push({ name, optional: param.optional, property: param, list, allowed });
      continue;
    }
    if (!["path", "query"].includes(kind) || !rustType || !/^[a-zA-Z][a-zA-Z0-9_-]*$/.test(identifier)) {
      return [undefined, `Unsupported ${kind} parameter "${name}".`];
    }
    if (getEncode(program, param) || (kind === "path" && param.defaultValue !== undefined)) {
      return [undefined, `Unsupported encoding or default for ${kind} parameter "${name}".`];
    }
    if (kind === "path") {
      const style = param.optional ? "path" : "simple";
      if (parameter.allowReserved || parameter.style !== style) {
        return [undefined, `Unsupported serialization style for path parameter "${name}".`];
      }
      const capture = `{${name}}`;
      if (captures.has(capture)) return [undefined, `Duplicate path parameter "${name}".`];
      if (param.optional) optionalCapture = `{/${name}}`;
      captures.set(capture, { name: rustIdentifier(name), wireName: name, type: rustType, property: param });
      continue;
    }

    const fieldName = rustIdentifier(identifier.replaceAll("-", "_"));
    if (queryNames.has(fieldName)) return [undefined, `Query fields collide at Rust field "${fieldName}".`];
    queryNames.add(fieldName);
    if (object) {
      if (hasPayloadConstraints(program, param))
        return [undefined, `Unsupported query object constraints for "${name}".`];
      queryObjects.push({ field: fieldName, wire: name, members: object.members, nullable: nullable !== undefined });
      queryFields.push(
        ...rustDocs(program, param, "    "),
        "    #[serde(skip)]",
        `    pub ${fieldName}: Option<${nullable ? `Option<${rustType}>` : rustType}>,`,
      );
      continue;
    }
    const min = getMinValueAsNumeric(program, param);
    const max = getMaxValueAsNumeric(program, param);
    if (min || max) {
      const minimum = min ? rustIntegerValue(min, rustType) : undefined;
      const maximum = max ? rustIntegerValue(max, rustType) : undefined;
      if ((min && minimum === undefined) || (max && maximum === undefined)) {
        return [undefined, `Query bounds for "${name}" must fit its Rust integer type.`];
      }
      let message;
      if (minimum !== undefined && maximum !== undefined) {
        message = `${name} must be between ${minimum} and ${maximum}`;
      } else if (minimum !== undefined) {
        message = `${name} must be at least ${minimum}`;
      } else {
        message = `${name} must be at most ${maximum}`;
      }
      queryValidation.push({ field: fieldName, optional: param.optional, minimum, maximum, message });
    }
    queryFields.push(...rustDocs(program, param, "    "));
    if (param.defaultValue !== undefined) {
      const value = rustDefault(param.defaultValue, rustType, values);
      if (value === undefined) return [undefined, `Unsupported default for query parameter "${name}".`];
      const defaultName = `default_${rustIdentifier(operationName)}_${fieldName}`;
      const returnType = param.optional ? `Option<${rustType}>` : rustType;
      const expression = param.optional ? `Some(${value})` : value;
      enumLines.push("", `fn ${defaultName}() -> ${returnType} { ${expression} }`);
      queryFields.push(`    #[serde(default = "${defaultName}")]`);
    }
    if (fieldName !== name) queryFields.push(`    #[serde(rename = ${JSON.stringify(name)})]`);
    if (listAlias) queryFields.push(`    #[serde(alias = ${quote(name + "[]")})]`);
    queryFields.push(`    pub ${fieldName}: ${param.optional ? `Option<${rustType}>` : rustType},`);
  }

  const uri = endpoint.uriTemplate.replace(/\{\?[^{}]+\}$/, "");
  const queryStart = uri.indexOf("?");
  const template = queryStart < 0 ? uri : uri.slice(0, queryStart);
  const selector = queryStart < 0 ? undefined : uri.slice(queryStart + 1);
  const querySelector = selector && /^([a-zA-Z][a-zA-Z0-9_-]*)=([a-zA-Z0-9._~-]+)$/.exec(selector);
  if (selector !== undefined && !querySelector) return [undefined, `Unsupported route query selector "${selector}".`];
  const pathCaptures = [...captures.keys()];
  let routePaths;
  if (optionalCapture && template.endsWith(optionalCapture)) {
    if (captures.size !== 1) return [undefined, "Optional captures require a single path parameter."];
    const basePath = template.slice(0, -optionalCapture.length);
    routePaths = [
      [basePath || "/", []],
      [`${basePath}/${pathCaptures[0]}`, pathCaptures],
    ];
  } else if (!optionalCapture && template === endpoint.path.split("?")[0]) {
    routePaths = [[template, pathCaptures]];
  } else {
    return [
      undefined,
      `Unsupported route template "${endpoint.uriTemplate}". Optional path captures must be trailing segments.`,
    ];
  }

  const routes = routePaths.map(([path, captures]) => ({ path, shape: axumRouteShape(path, captures) }));
  if (routes.some(({ shape }) => !shape)) {
    return [undefined, `Route "${endpoint.uriTemplate}" must use simple static segments and full-segment captures.`];
  }
  const pathFields = [...captures.values()];
  if (new Set(pathFields.map(({ name }) => name)).size !== pathFields.length) {
    return [undefined, "Path parameter names collide in Rust."];
  }
  const path =
    pathFields.length === 1
      ? { ...pathFields[0], optional: Boolean(optionalCapture) }
      : pathFields.length
        ? { fields: pathFields }
        : undefined;
  let query;
  if (queryFields.length) {
    const name = operationTypeStem(operationName) + "Query";
    query = { name, fields: queryFields, validation: queryValidation, enumLines, objects: queryObjects };
  }
  return [
    {
      routes,
      path,
      query,
      headers,
      pathTypes,
      typeNames,
      querySelector: querySelector ? { name: querySelector[1], value: querySelector[2] } : undefined,
    },
  ];
}

/**
 * Converts a TypeSpec path into an Axum route, replacing capture segments with `{}`.
 *
 * @returns {string|undefined} The route shape, or `undefined` for unsupported paths such as
 * partial-segment captures or characters Axum cannot route.
 */
function axumRouteShape(path, captures) {
  const segments = path.slice(1).split("/");
  const isCapture = (segment) => captures.includes(segment);
  if (
    !path.startsWith("/") ||
    captures.some((capture) => segments.filter((segment) => segment === capture).length !== 1) ||
    !segments.every(
      (segment, index) =>
        isCapture(segment) || /^[a-z0-9._~%+-]+$/i.test(segment) || (segment === "" && index === segments.length - 1),
    )
  ) {
    return undefined;
  }
  return "/" + segments.map((segment) => (isCapture(segment) ? "{}" : segment)).join("/");
}

/**
 * Maps `string`, `int32`, and `int64`/`integer` to their Rust types.
 */
function rustScalar(program, type) {
  if (program.checker.isStdType(type, "string")) return "String";
  if (program.checker.isStdType(type, "int32")) return "i32";
  if (program.checker.isStdType(type, "int64") || program.checker.isStdType(type, "integer")) return "i64";
}

/**
 * Maps a scalar used by a path, query or header parameter to its Rust type, walking up the
 * scalar's base types. Registers the date/time wire wrappers it needs in `wireTypes`.
 *
 * @returns {string|undefined} The Rust type, or `undefined` when unsupported or custom-encoded.
 */
function parameterScalar(program, type, wireTypes) {
  for (let scalar = type; scalar?.kind === "Scalar"; scalar = scalar.baseScalar) {
    if (getEncode(program, scalar)) return;
    if (program.checker.isStdType(scalar, "boolean")) return "bool";
    if (program.checker.isStdType(scalar, "plainDate")) {
      wireTypes.add("IsoDate");
      return "IsoDate";
    }
    if (program.checker.isStdType(scalar, "utcDateTime")) {
      wireTypes.add("Rfc3339DateTime");
      return "Rfc3339DateTime";
    }
    const plain = rustScalar(program, scalar);
    if (plain) return plain;
  }
}

/**
 * Maps an object-valued query parameter (for example `metadata[key]=value`) to either a
 * `BTreeMap<String, String>` or a generated struct of simple scalar fields.
 *
 * @returns {object|undefined} The Rust type and any struct lines, or `undefined` when the
 * model has constraints, inheritance or fields the query form cannot express.
 */
function queryObjectType(program, type, name) {
  if (type.kind !== "Model" || isArrayModelType(type) || type.baseModel || hasPayloadConstraints(program, type)) return;
  if (type.indexer) {
    if (type.properties.size || !isRecordModelType(type) || typedScalar(program, type.indexer.value) !== "String")
      return;
    return { type: "std::collections::BTreeMap<String, String>", lines: [] };
  }
  const members = [];
  const lines = ["", payloadDerives, `pub struct ${name} {`];
  const names = new Set();
  for (const property of type.properties.values()) {
    const scalar = typedScalar(program, property.type);
    const wire = resolveEncodedName(program, property, json);
    const field = rustIdentifier(property.name);
    if (
      !["String", "bool", "i32", "i64"].includes(scalar) ||
      hasPayloadConstraints(program, property) ||
      getEncode(program, property) ||
      property.defaultValue !== undefined ||
      !/^[a-z][a-z0-9_]*$/.test(field) ||
      !/^[a-zA-Z][a-zA-Z0-9_.-]*$/.test(wire) ||
      names.has(field)
    )
      return;
    names.add(field);
    members.push([wire, scalar !== "String"]);
    lines.push(...rustDocs(program, property, "    "));
    if (field !== wire) lines.push(`    #[serde(rename = ${quote(wire)})]`);
    lines.push(`    pub ${field}: ${property.optional ? `Option<${scalar}>` : scalar},`);
  }
  return { type: name, lines: [...lines, "}"], members, named: true };
}

/**
 * Maps a two-variant union used as a parameter. Handles a literal or list of the same
 * literals in an exploded query, and `string | integer` unions in a path.
 *
 * @returns {object|undefined} The Rust type, its declaration lines and names, or `undefined`.
 */
function parameterUnion(program, union, kind, explode, stem) {
  const variants = [...union.variants.values()].map(({ type }) => type);
  if (kind === "query" && explode && variants.length === 2) {
    const list = variants.find((type) => program.checker.isStdType(type, "Array"));
    const scalar = variants.find((type) => type !== list);
    const literals = scalar && stringLiterals(scalar);
    const listLiterals = list && stringLiterals(list.indexer.value);
    if (
      literals?.length &&
      listLiterals?.length &&
      literals.length === listLiterals.length &&
      literals.every((value) => listLiterals.includes(value))
    ) {
      const lines = renderLiteralEnum(stem, literals);
      if (lines) return { type: `Vec<${stem}>`, names: [stem], lines, listAlias: true };
    }
  }
  const other = variants.find((type) => !program.checker.isStdType(type, "string"));
  if (variants.length !== 2 || !other || !variants.some((type) => program.checker.isStdType(type, "string"))) return;
  if (kind === "path" && rustScalar(program, other)?.startsWith("i")) {
    const type = stem + "Path";
    const integer = rustScalar(program, other);
    return {
      type,
      names: [type],
      lines: [
        "",
        "#[derive(Clone, Debug, serde::Deserialize)]",
        '#[serde(from = "String")]',
        `pub enum ${type} { Integer(${integer}), Text(String) }`,
        `impl From<String> for ${type} {`,
        "    fn from(value: String) -> Self {",
        "        match value.parse() {",
        "            Ok(number) => Self::Integer(number),",
        "            Err(_) => Self::Text(value),",
        "        }",
        "    }",
        "}",
      ],
    };
  }
  if (kind !== "query") return;
  if (isNullType(other)) return { type: "String", names: [], lines: [] };
  if (!explode || !program.checker.isStdType(other, "Array")) return;
  const item = other.indexer.value;
  const literals = stringLiterals(item);
  const itemType = literals ? stem + "Item" : "String";
  if (!literals && !program.checker.isStdType(item, "string")) return;
  const itemLines = literals ? renderLiteralEnum(itemType, literals) : [];
  if (!itemLines) return;
  const lines = [
    ...itemLines,
    "",
    "#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]",
    '#[serde(try_from = "Vec<String>", untagged)]',
    `pub enum ${stem} { One(String), Many(Vec<${itemType}>) }`,
    `impl TryFrom<Vec<String>> for ${stem} {`,
    "    type Error = &'static str;",
    "    fn try_from(mut values: Vec<String>) -> Result<Self, Self::Error> {",
    "        if values.len() == 1 { return Ok(Self::One(values.pop().unwrap())); }",
    ...(literals
      ? [
          "        let values = values.iter().map(|value| match value.as_str() {",
          ...literals.map((value) => `            ${quote(value)} => Ok(${itemType}::${literalVariant(value)}),`),
          '            _ => Err("invalid query item"),',
          "        }).collect::<Result<_, _>>()?;",
        ]
      : []),
    "        Ok(Self::Many(values))",
    "    }",
    "}",
  ];
  return { type: stem, names: literals ? [stem, itemType] : [stem], lines };
}

/**
 * Renders a deserializer for a path parameter that enforces numeric bounds, string
 * lengths and regex patterns. Throws an unsupported-binding error for other constraints.
 *
 * @returns {object|undefined} The function name and its Rust lines, or `undefined` when the
 * parameter has no constraints.
 */
function pathFieldValidation(program, property, type, name) {
  const targets = [property];
  for (let scalar = property.type; scalar?.kind === "Scalar"; scalar = scalar.baseScalar) targets.push(scalar);
  const checks = new Map();
  const patterns = new Set();
  for (const target of targets) {
    expect(
      ![getFormat, getMinItems, getMaxItems].some((read) => read(program, target) !== undefined),
      `Unsupported value constraint for path parameter "${property.name}".`,
    );
    for (const bound of payloadFieldBounds(program, target, type)) {
      // The message names the parameter and the limit, which the caller sees in the 400 response.
      const message = boundMessage(...bound, type).replace(/^value (must )?(have|be)/, "must $2");
      checks.set(renderBoundCheck(...bound), `path parameter ${quote(property.name)} ${message}`);
    }
    const pattern = getPattern(program, target);
    if (pattern !== undefined) {
      expect(type === "String", `Pattern constraints require a string path parameter "${property.name}".`);
      const translated = portablePattern(pattern);
      expect(translated, `Unsupported regex pattern for path parameter "${property.name}".`);
      patterns.add(translated);
    }
  }
  if (!checks.size && !patterns.size) return;
  return {
    name,
    lines: [
      "",
      `fn ${name}<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<${type}, D::Error> {`,
      `    let value = <${type} as serde::Deserialize>::deserialize(deserializer)?;`,
      ...[...checks].map(
        ([condition, message]) =>
          `    if ${condition.replace("*value", "value")} { return Err(serde::de::Error::custom(${quote(message)})); }`,
      ),
      ...[...patterns].flatMap((pattern, index) => [
        `    static PATTERN_${index}: std::sync::OnceLock<Result<regex::Regex, regex::Error>> = std::sync::OnceLock::new();`,
        `    let pattern = PATTERN_${index}.get_or_init(|| regex::Regex::new(${quote(pattern)})).as_ref().map_err(serde::de::Error::custom)?;`,
        `    if !pattern.is_match(&value) { return Err(serde::de::Error::custom(${quote(`path parameter ${quote(property.name)} does not match the pattern ${pattern}`)})); }`,
      ]),
      "    Ok(value)",
      "}",
    ],
  };
}

/**
 * Checks that a TypeSpec `@pattern` also works as a Rust `regex` pattern and normalizes
 * `\d` to `[0-9]`.
 *
 * @returns {string|undefined} The translated pattern, or `undefined` when it uses lookaround,
 * flags, backreferences, non-ASCII characters or other unportable syntax.
 */
function portablePattern(pattern) {
  if (pattern === "^(?![\\s\\S]*[\\r\\n])[a-zA-Z0-9_.-]+$") pattern = "^[a-zA-Z0-9_.-]+$";
  if (
    !/^[ -~]+$/.test(pattern) ||
    /\(\?(?!:)|\\(?:[^dS\\.^$|?*+(){}\[\]/-])/.test(pattern) ||
    (pattern.match(/(?<!\\)\[(?:\\.|[^\]\\])*\]/g) ?? []).some((group) => /&&|--|~~/.test(group))
  )
    return;
  try {
    new RegExp(pattern, "u");
  } catch {
    return;
  }
  return pattern.replace(/\\(d|\\|.)/g, (escape, token) => (token === "d" ? "[0-9]" : escape));
}

/**
 * Renders a numeric default as an integer literal, or `undefined` when it is outside the
 * range of the Rust integer type (`i8` to `u64`).
 */
function rustIntegerValue(value, type) {
  const match = /^([iu])(8|16|32|64)$/.exec(type);
  if (!match) return;
  const signed = match[1] === "i";
  const limit = 1n << BigInt(Number(match[2]) - Number(signed));
  const integer = value.asBigInt();
  if (integer !== null && integer >= (signed ? -limit : 0n) && integer < limit) return integer.toString();
}

/**
 * Renders a TypeSpec default value as a Rust expression of the given type (strings,
 * numbers, booleans, null, arrays and literal enum members).
 *
 * @returns {string|undefined} The Rust expression, or `undefined` when it cannot be represented.
 */
function rustDefault(value, type, literals) {
  if (type.startsWith("Option<")) {
    if (value.valueKind === "NullValue") return "None";
    const inner = rustDefault(value, type.slice(7, -1), literals);
    if (inner !== undefined) return `Some(${inner})`;
  }
  if (value.valueKind === "NumericValue") {
    if (/^f(32|64)$/.test(type) && Number.isFinite(value.value.asNumber())) return `${value.value}_${type}`;
    if (type === "serde_json::Number")
      return `${quote(value.value.toString())}.parse().expect("valid TypeSpec number")`;
    return rustIntegerValue(value.value, type);
  }
  if (value.valueKind === "BooleanValue" && type === "bool") return String(value.value);
  if (value.valueKind === "ArrayValue" && type.startsWith("Vec<")) {
    const members = value.values.map((member) => rustDefault(member, type.slice(4, -1)));
    if (members.every((member) => member !== undefined)) return `vec![${members.join(", ")}]`;
  }
  if (value.valueKind === "EnumValue") {
    const member = value.value.value ?? value.value.name;
    if (literals?.includes(member)) return `${type}::${literalVariant(member)}`;
  }
  if (value.valueKind !== "StringValue") return;
  if (literals?.includes(value.value)) return `${type}::${literalVariant(value.value)}`;
  if (type === "String" && value.value.isWellFormed() && !/[\u0000-\u001f]/u.test(value.value)) {
    return `String::from(${quote(value.value)})`;
  }
}

/**
 * Renders `@summary` and `@doc` text as Rust doc comments, adjusting Markdown so Rustdoc
 * renders it correctly.
 *
 * @param {string} prefix Comment marker: `///` for items or `//!` for the module.
 * @returns {string[]} Lines of Rust, empty when the target has no documentation.
 */
function rustDocs(program, target, indent, prefix = "///") {
  const summary = getSummary(program, target)?.trim();
  const description = getDoc(program, target)?.trim();
  const paragraphs = [summary, description === summary ? undefined : description].filter(Boolean);
  if (!paragraphs.length) return [];

  // Make Markdown's implicit blockquote continuation explicit for Rustdoc.
  const markdown = paragraphs.join("\n\n").replace(/(^> [^\r\n]+\r?\n)(?=[A-Za-z])/gm, "$1> ");
  let fence;
  let listIndent = 0;
  return (
    markdown
      .split(/\r\n|\r|\n/)
      .map((line) => {
        const match = /^(\s*(?:>\s*)*)(`{3,}|~{3,})(.*)$/.exec(line);
        if (fence) {
          if (match && match[2][0] === fence[0] && match[2].length >= fence.length && !match[3].trim())
            fence = undefined;
          return line;
        }
        if (match) {
          const [, prefix, marker, info] = match;
          fence = marker;
          listIndent = 0;
          // Rustdoc treats an unlabeled fence as Rust code.
          return info.trim() ? line : `${prefix}${marker}text`;
        }
        const item = /^ *(?:[-+*]|\d{1,9}[.)]) +(?=\S)/.exec(line);
        if (item) listIndent = item[0].length;
        else if (!line.trim() || /^(?: {0,3})(?:[>#<]|---|___|\*\*\*)/.test(line)) listIndent = 0;
        else if (listIndent && line.length - line.trimStart().length < listIndent)
          line = " ".repeat(listIndent) + line.trimStart();
        return line;
      })
      // Clippy rejects tab characters in doc comments.
      .map((line) => (line.trim() ? `${indent}${prefix} ${line.replaceAll("\t", "    ")}` : `${indent}${prefix}`))
  );
}

/**
 * Returns the Rust model name of a body that is a single `application/json` model.
 */
function jsonModel(body) {
  if (
    body?.bodyKind === "single" &&
    body.contentTypes.length === 1 &&
    body.contentTypes[0] === "application/json" &&
    body.type.kind === "Model"
  ) {
    const name = rustModelName(body.type.name);
    if (name !== "Self") return name;
  }
}

/**
 * Finds the model the service uses for 400 responses when it is shaped like
 * `{ code: int32, message: string }`, so failed query validation can return the
 * service's own error type.
 *
 * @returns {string|undefined} The Rust model name, or `undefined` if there is none.
 */
function queryValidationErrorModel(program, responses) {
  const response =
    responses.find(({ statusCodes }) => statusCodes === 400) ??
    responses.find(({ statusCodes }) => statusCodes === "*");
  const body = response?.responses[0]?.body;
  const name = jsonModel(body);
  if (!name || body.type.properties.size !== 2) return undefined;

  const code = body.type.properties.get("code");
  const message = body.type.properties.get("message");
  if (
    code &&
    !code.optional &&
    program.checker.isStdType(code.type, "int32") &&
    message &&
    !message.optional &&
    program.checker.isStdType(message.type, "string")
  ) {
    return name;
  }
}

// Authorization middleware.
/**
 * Tests whether `name` is a valid HTTP header field name (an RFC 9110 token).
 */
function isHttpHeaderName(name) {
  return /^[!#$%&'*+.^_\u0060|~0-9a-z-]+$/i.test(name);
}

/**
 * Converts an operation's authentication into credential requirements. The result is a
 * list of alternatives, each a list of requirements, which the router checks before the body
 * is decoded.
 *
 * @returns {Array} `[alternatives]` where `undefined` means anonymous, or
 * `[undefined, reason]` for an unsupported scheme.
 */
function rustAuthorization(authentication) {
  if (!authentication) return [undefined];
  const alternatives = [];
  for (const { schemes } of authentication.options) {
    const requirements = [];
    for (const scheme of schemes) {
      if (scheme.type === "noAuth" && schemes.length === 1) continue;

      let source;
      let name;
      let scopes = [];
      if (scheme.type === "apiKey" && scheme.in === "header" && isHttpHeaderName(scheme.name)) {
        source = "ApiKey";
        name = scheme.name.toLowerCase();
      } else if (
        scheme.type === "apiKey" &&
        scheme.in === "query" &&
        scheme.name &&
        scheme.name.isWellFormed() &&
        !/[\u0000-\u001f\u007f]/u.test(scheme.name)
      ) {
        source = "QueryApiKey";
        name = scheme.name;
      } else if (scheme.type === "http" && scheme.scheme.toLowerCase() === "bearer") {
        source = "Bearer";
      } else if (scheme.type === "http" && scheme.scheme.toLowerCase() === "basic") {
        source = "Basic";
      } else if (scheme.type === "oauth2" && scheme.flows.length === 1) {
        source = "Bearer";
        scopes = scheme.flows[0].scopes.map(({ value }) => value);
      } else {
        return [
          undefined,
          `Unsupported authentication scheme "${scheme.id}". Expected a header or query API key, HTTP Basic or Bearer, or single-flow OAuth2.`,
        ];
      }
      if (![scheme.id, ...scopes].every((value) => value.isWellFormed() && !/[\u0000-\u001f]/u.test(value))) {
        return [undefined, `Unsupported authentication scheme or scope name for "${scheme.id}".`];
      }
      requirements.push({ scheme: scheme.id, source, name, scopes });
    }
    alternatives.push(requirements);
  }
  if (alternatives.some((requirements) => !requirements.length)) {
    return alternatives.length === 1 ? [undefined] : [undefined, "Optional authentication is unsupported."];
  }
  return [alternatives];
}

/**
 * Renders the shared authorization types, including Basic or query API key support only
 * when some operation uses them.
 *
 * @param {Set<string>} sources Credential sources used by the service.
 */
function renderAuthorization(sources) {
  return ["", ...authorizationTypes(sources.has("Basic"), sources.has("QueryApiKey")).trim().split("\n")];
}

/**
 * Renders the `route_layer` that runs the caller's authorizer against the credential
 * alternatives of one route.
 *
 * @returns {string[]} Lines of Rust.
 */
function renderAuthLayer(alternatives, indent) {
  return [
    `${indent}.route_layer(axum::middleware::from_fn_with_state(`,
    `${indent}    {`,
    `${indent}        const ALTERNATIVES: &[&[types::RequiredCredential]] = &[`,
    ...alternatives.flatMap((requirements) => [
      `${indent}            &[`,
      ...requirements.flatMap(({ scheme, source, name, scopes }) => [
        `${indent}                types::RequiredCredential {`,
        `${indent}                    scheme: ${JSON.stringify(scheme)},`,
        `${indent}                    source: types::CredentialSource::${source}${name === undefined ? "" : `(${quote(name)})`},`,
        `${indent}                    scopes: &${JSON.stringify(scopes)},`,
        `${indent}                },`,
      ]),
      `${indent}            ],`,
    ]),
    `${indent}        ];`,
    `${indent}        (state.clone(), authorize.clone(), ALTERNATIVES)`,
    `${indent}    },`,
    `${indent}    types::authorize_request::<T::State, T::AuthContext, _>,`,
    `${indent}))`,
  ];
}

/**
 * Source text for the authorization types and request middleware (credentials, errors,
 * the `Authorizer` trait and `authorize_request`).
 *
 * @param {boolean} basic Include HTTP Basic credential support.
 * @param {boolean} queryApiKey Include query-string API key support.
 */
function authorizationTypes(basic, queryApiKey) {
  return `
/// Credentials for the verifier. Treat these values as secrets.
pub enum Credential {
    ApiKey(String),${basic ? "\n    Basic { username: String, password: String }," : ""}
    Bearer(String),
}

pub enum AuthorizationError {
    Unauthorized,
    Forbidden,
}

/// One credential and the permissions required of it in this alternative.
pub struct CredentialRequirement {
    pub scheme: &'static str,
    pub credential: Credential,
    pub scopes: &'static [&'static str],
}

/// Implemented automatically by async verifier functions passed to the router.
pub trait Authorizer<S, C>: Clone + Send + Sync + 'static {
    fn verify(
        &self,
        state: S,
        required: Vec<CredentialRequirement>,
    ) -> impl std::future::Future<Output = Result<C, AuthorizationError>> + Send;
}

impl<S, C, F, Fut> Authorizer<S, C> for F
where
    F: Fn(S, Vec<CredentialRequirement>) -> Fut + Clone + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<C, AuthorizationError>> + Send,
{
    fn verify(
        &self,
        state: S,
        required: Vec<CredentialRequirement>,
    ) -> impl std::future::Future<Output = Result<C, AuthorizationError>> + Send {
        self(state, required)
    }
}

#[allow(dead_code)]
pub(super) enum CredentialSource {
    ApiKey(&'static str),${basic ? "\n    Basic," : ""}${queryApiKey ? "\n    QueryApiKey(&'static str)," : ""}
    Bearer,
}

pub(super) struct RequiredCredential {
    pub(super) scheme: &'static str,
    pub(super) source: CredentialSource,
    pub(super) scopes: &'static [&'static str],
}

pub(super) async fn authorize_request<S, C, A>(
    axum::extract::State((state, authorize, alternatives)): axum::extract::State<(
        S, A, &'static [&'static [RequiredCredential]],
    )>,
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response
where
    S: Clone + Send + Sync + 'static,
    C: Send + Sync + 'static,
    A: Authorizer<S, C>,
{
    use axum::{http::{StatusCode, header}, response::IntoResponse};

    let mut forbidden = None;
    'alternatives: for requirements in alternatives {
        let mut credentials = Vec::with_capacity(requirements.len());
        let mut bearer = false;
        for requirement in *requirements {
            let credential = match requirement.source {
                CredentialSource::ApiKey(name) => single_header(request.headers(), name)
                    .map(|key| Credential::ApiKey(key.to_owned())),${
                      basic
                        ? `
                CredentialSource::Basic => single_header(request.headers(), header::AUTHORIZATION.as_str())
                    .and_then(basic_credentials),`
                        : ""
                    }${
                      queryApiKey
                        ? `
                CredentialSource::QueryApiKey(name) => query_api_key(request.uri().query(), name),`
                        : ""
                    }
                CredentialSource::Bearer => {
                    bearer = true;
                    single_header(request.headers(), "authorization")
                        .and_then(bearer_token)
                        .map(|token| Credential::Bearer(token.to_owned()))
                }
            };
            let Some(credential) = credential else { continue 'alternatives };
            credentials.push(CredentialRequirement {
                scheme: requirement.scheme,
                credential,
                scopes: requirement.scopes,
            });
        }
        match authorize.verify(state.clone(), credentials).await {
            Ok(context) => {
                request.extensions_mut().insert(std::sync::Arc::new(context));
                return next.run(request).await;
            }
            Err(AuthorizationError::Unauthorized) => {}
            Err(AuthorizationError::Forbidden) => forbidden = Some(forbidden.unwrap_or(false) || bearer),
        }
    }

    match forbidden {
        Some(true) => (StatusCode::FORBIDDEN, [(header::WWW_AUTHENTICATE, "Bearer error=\\\"insufficient_scope\\\"")]).into_response(),
        Some(false) => StatusCode::FORBIDDEN.into_response(),${
          basic
            ? `
        None => {
            let mut response = StatusCode::UNAUTHORIZED.into_response();
            let mut sources = alternatives.iter().flat_map(|set| set.iter());
            if sources.clone().any(|requirement| matches!(requirement.source, CredentialSource::Basic)) {
                response.headers_mut().append(
                    header::WWW_AUTHENTICATE,
                    axum::http::HeaderValue::from_static(r#"Basic realm="API", charset="UTF-8""#),
                );
            }
            if sources.any(|requirement| matches!(requirement.source, CredentialSource::Bearer)) {
                response.headers_mut().append(header::WWW_AUTHENTICATE, axum::http::HeaderValue::from_static("Bearer"));
            }
            response
        }`
            : `
        None if alternatives.iter().flat_map(|set| set.iter()).any(|requirement| matches!(requirement.source, CredentialSource::Bearer)) =>
            (StatusCode::UNAUTHORIZED, [(header::WWW_AUTHENTICATE, "Bearer")]).into_response(),
        None => StatusCode::UNAUTHORIZED.into_response(),`
        }
    }
}

fn single_header<'a>(headers: &'a axum::http::HeaderMap, name: &str) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    let value = values.next()?.to_str().ok()?;
    (values.next().is_none() && !value.is_empty()).then_some(value)
}

fn bearer_token(value: &str) -> Option<&str> {
    let (scheme, token) = value.split_once(' ')?;
    let token = token.trim_start_matches(' ');
    let data = token.trim_end_matches('=');
    (scheme.eq_ignore_ascii_case("Bearer") && !data.is_empty() &&
        data.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-._~+/".contains(&byte)))
        .then_some(token)
}${
    basic
      ? `

fn basic_credentials(value: &str) -> Option<Credential> {
    use base64::{Engine, engine::general_purpose::STANDARD};

    let (scheme, encoded) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("Basic") { return None; }
    let decoded = String::from_utf8(STANDARD.decode(encoded.trim_start_matches(' ')).ok()?).ok()?;
    if decoded.bytes().any(|byte| byte.is_ascii_control()) { return None; }
    let (username, password) = decoded.split_once(':')?;
    Some(Credential::Basic { username: username.to_owned(), password: password.to_owned() })
}`
      : ""
  }${
    queryApiKey
      ? `

fn query_api_key(query: Option<&str>, name: &str) -> Option<Credential> {
    let mut keys = form_urlencoded::parse(query?.as_bytes())
        .filter_map(|(parameter, value)| (parameter == name).then_some(value));
    let key = keys.next()?;
    if keys.next().is_some() || key.is_empty() || key.bytes().any(|byte| byte.is_ascii_control()) {
        return None;
    }
    Some(Credential::ApiKey(key.into_owned()))
}`
      : ""
  }
`;
}

// Typed HTTP requests and responses.
const json = "application/json";
const xml = "application/xml";
const form = "application/x-www-form-urlencoded";
const bytes = "application/octet-stream";
const serverSentEvents = "text/event-stream";
const jsonMediaAliases = new Set(["application/vnd.github.object"]);
const media = {
  [json]: { variant: "Json", mimeConstant: "APPLICATION_JSON" },
  [xml]: { variant: "Xml" },
  [form]: { variant: "Form", mimeConstant: "APPLICATION_WWW_FORM_URLENCODED" },
  [bytes]: { variant: "Bytes", mimeConstant: "APPLICATION_OCTET_STREAM" },
};
const statusType = "axum::http::StatusCode";
const responseType = "axum::response::Response";
const dateTime = "jiff::Timestamp";
const quote = JSON.stringify;

/**
 * Derives an enum variant name from a media type, for example `application/json` becomes
 * `ApplicationJson`.
 */
function mimeVariant(contentType) {
  return contentType
    .split(/[^a-z0-9]+/i)
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join("");
}

/**
 * Classifies a media type for a request or response body.
 *
 * @param {string} contentType The media type.
 * @param {"request"|"response"} direction Whether the body is sent or received.
 * @param {string} contentKind The body's content kind, such as `text` or `bytes`.
 * @returns {object|undefined} The variant name and codec, or `undefined` when unsupported.
 */
function bodyMediaType(contentType, direction, contentKind) {
  if (Object.hasOwn(media, contentType)) {
    if (direction === "response" && contentType === form) return;
    return { ...media[contentType], codec: contentType, header: contentType === bytes ? bytes : undefined };
  }
  if (direction === "response" && contentType === "*/*" && (contentKind === "text" || contentKind === "bytes")) {
    return { variant: "AnyMedia", codec: contentKind === "bytes" ? bytes : "text", wildcard: true };
  }
  if (direction === "response" && contentType === serverSentEvents) {
    return { variant: "EventStream", codec: serverSentEvents };
  }
  if (!/^[a-z0-9][a-z0-9!#$&^_.+%-]*\/[a-z0-9][a-z0-9!#$&^_.+%-]*$/i.test(contentType)) return;
  const textMedia =
    /^(text\/|application\/vnd\.)/.test(contentType) ||
    contentType.endsWith("-stream") ||
    contentType === "application/sdp";
  const codec =
    contentKind === "bytes"
      ? bytes
      : /\+json$/i.test(contentType) || jsonMediaAliases.has(contentType)
        ? json
        : contentKind === "text" && textMedia
          ? "text"
          : undefined;
  if (codec) return { variant: mimeVariant(contentType), codec, header: contentType };
}

/**
 * Tests whether a scalar derives from `bytes` without a custom encoding.
 */
function isBinaryScalar(program, type) {
  for (let scalar = type; scalar?.kind === "Scalar"; scalar = scalar.baseScalar) {
    if (getEncode(program, scalar)) return false;
    if (program.checker.isStdType(scalar, "bytes")) return true;
  }
  return false;
}

class UnsupportedBinding extends Error {}

/**
 * Asserts that a contract feature is supported. Throws `UnsupportedBinding`, which the
 * emitter reports as an `axum/unsupported` diagnostic.
 */
function expect(condition, message) {
  if (!condition) throw new UnsupportedBinding(message);
}

/**
 * For a two-member union of a type and `null`, returns the non-null type.
 *
 * @returns {object|undefined} The non-null member, or `undefined` if the union is anything else
 * or an exclusive `@oneOf` whose members overlap.
 */
function nullableMember(program, type, target = type) {
  if (type.kind !== "Union" || type.variants.size !== 2) return;
  const members = [...type.variants.values()].map(({ type }) => type);
  const nonNull = members.filter((member) => !isNullType(member));
  if (nonNull.length !== 1) return;
  const [member] = nonNull;
  const disjoint = ["Model", "Scalar", "Enum", "String", "Number", "Boolean", "Tuple"].includes(member.kind);
  if (disjoint || (!getOneOf(program, type) && !getOneOf(program, target))) return member;
}

/**
 * Builds the converter between TypeSpec HTTP bodies and responses and Rust types. Its closures
 * translate request bodies (JSON, XML, forms, multipart, binary, text), responses (status codes,
 * headers, server-sent events) and the supporting extractors, collecting the declarations,
 * trait associated types and helper code the generated module needs.
 *
 * @param {object} program The compiled TypeSpec program.
 * @param {Map} payloadModels Payload models that need generated Rust types.
 * @param {Set<string>} names Reserved Rust type names, updated as types are generated.
 * @returns {object} The converter functions, plus the declarations and associated types it collected.
 */
function createTypedHttp(program, payloadModels, names, rustIdentifier, wireTypes, modelNames, layout) {
  const declarations = [];
  const associatedTypes = [];
  const payloadNames = new Map();
  const xmlModels = new Map();
  const xmlLists = new Map();
  const support = new Set();
  const mimeImports = new Set();

  /**
   * Claims a generated Rust type name, failing if it is already in use.
   * @returns {string} The reserved name.
   */
  function reserve(name) {
    expect(!names.has(name), `Generated type "${name}" is already in use.`);
    names.add(name);
    return name;
  }

  /**
   * Registers a model as a payload type and returns its Rust name. Fails when two different
   * models resolve to the same name.
   * @param {object} model The TypeSpec model.
   * @param {string} [nameHint] The name to use when the model is anonymous.
   */
  function namedModel(model, nameHint) {
    if (payloadNames.has(model)) return payloadNames.get(model);
    const name = model.name ? rustModelName(model.name) : nameHint;
    expect(name && name !== "Self", "Expected a named payload model.");
    expect(
      !payloadModels.has(name) || payloadModels.get(name) === model,
      `Distinct payload models resolve to the same Rust name "${name}".`,
    );
    payloadModels.set(name, model);
    payloadNames.set(model, name);
    return name;
  }

  /**
   * Maps a TypeSpec type to its Rust payload type, registering any model it refers to. Handles
   * dates, scalars, literal enums, unions, arrays and maps. Fails with an unsupported binding for
   * anything else.
   * @returns {string} The Rust type.
   */
  function payloadType(type, nameHint) {
    const part = getHttpPart(program, type);
    if (part) return payloadType(part.type, nameHint);
    expect(
      !hasPayloadConstraints(program, type) || numericLiteralsSatisfyBounds(program, type),
      "Additional payload constraints are unsupported.",
    );
    if (program.checker.isStdType(type, "plainDate")) {
      wireTypes.add("IsoDate");
      return "IsoDate";
    }
    if (program.checker.isStdType(type, "utcDateTime")) {
      wireTypes.add("Rfc3339DateTime");
      return "Rfc3339DateTime";
    }
    const scalar = typedScalar(program, type);
    if (scalar) return scalar;
    if (isBinaryScalar(program, type)) {
      wireTypes.add("Base64Bytes");
      return "Base64Bytes";
    }
    if (type.kind === "Intrinsic" && type.name === "unknown") return "serde_json::Value";
    const nullable = nullableMember(program, type);
    if (nullable) return `Option<${payloadType(nullable, nameHint)}>`;
    expect(
      ["Model", "Union", "Enum", "String", "Number"].includes(type.kind),
      "Expected a model, union, array, or primitive payload.",
    );
    if (isArrayModelType(type) && program.checker.isStdType(type, "Array")) {
      return `Vec<${payloadType(type.indexer.value, `${nameHint}Item`)}>`;
    }
    if (program.checker.isStdType(type, "Record")) {
      return `std::collections::BTreeMap<String, ${payloadType(type.indexer.value, `${nameHint}Value`)}>`;
    }
    return namedModel(type, nameHint);
  }

  /**
   * Chooses the Rust type that carries a body for a codec: raw bytes, text, a server-sent event
   * stream, or a JSON, XML or form payload type.
   * @param {object} body The HTTP body.
   * @param {string} contentType The codec key from `bodyMediaType`.
   * @param {string} nameHint Name for any anonymous model in the body.
   * @returns {string} The Rust type.
   */
  function bodyCodec(body, contentType, nameHint) {
    expect(body.bodyKind === "single", "Expected a single payload.");
    if (contentType === bytes) {
      expect(isBinaryScalar(program, body.type), "Octet-stream requires a bytes payload.");
      return "axum::body::Bytes";
    }
    if (contentType === "text") {
      expect(program.checker.isStdType(body.type, "string"), "Text media requires a string payload.");
      return "String";
    }
    if (contentType === serverSentEvents) {
      if (!support.has("serverSentEvents")) {
        reserve("ServerSentEvents");
        reserve("ServerSentEvent");
        support.add("serverSentEvents");
      }
      return `ServerSentEvents<${payloadType(body.type, nameHint + "Event")}>`;
    }
    return payloadType(body.type, nameHint);
  }

  /**
   * Classifies a body's media type for a direction, failing when it is unsupported.
   * @param {"request"|"response"} direction
   * @returns {object} The variant name and codec from `bodyMediaType`.
   */
  function mediaFor(body, contentType, direction) {
    const kind = program.checker.isStdType(body.type, "string")
      ? "text"
      : isBinaryScalar(program, body.type)
        ? "bytes"
        : undefined;
    const selected = bodyMediaType(contentType, direction, kind);
    expect(selected, `Unsupported ${direction} media type "${contentType}".`);
    return selected;
  }

  /**
   * Builds the handler arguments for one operation: path, query, headers, `Accept` and body.
   * Declares the types each argument needs and reserves their names.
   * @param {string} stem PascalCase prefix for generated type names.
   * @param {object} bindings Translated parameters from `rustParameters`.
   * @returns {string[]} Rust argument declarations.
   */
  function request(stem, bindings, body, accept, { path: requested, route }) {
    const args = [];
    declarations.push(...bindings.pathTypes);
    if (bindings.path?.fields) {
      const name = reserve(stem + "Path");
      const canonical = route.path.split("/");
      const captures = new Map(
        requested
          .split("/")
          .flatMap((segment, index) =>
            segment.startsWith("{") ? [[segment.slice(1, -1), canonical[index].slice(1, -1)]] : [],
          ),
      );
      const fields = bindings.path.fields.map((field) => ({
        ...field,
        validation: pathFieldValidation(
          program,
          field.property,
          field.type,
          `validate_${snakeCase(name)}_${field.name}`,
        ),
      }));
      declarations.push(
        "",
        "#[derive(serde::Deserialize)]",
        `pub struct ${name} {`,
        ...fields.flatMap(({ name, wireName, type, property, validation }) => [
          ...rustDocs(program, property, "    "),
          ...(name === captures.get(wireName) ? [] : [`    #[serde(rename = ${quote(captures.get(wireName))})]`]),
          ...(validation ? [`    #[serde(deserialize_with = "${validation.name}")]`] : []),
          `    pub ${name}: ${type},`,
        ]),
        "}",
        ...fields.flatMap(({ validation }) => validation?.lines ?? []),
      );
      args.push(`path: axum::extract::Path<types::${name}>`);
    } else if (bindings.path) {
      const { name, type, optional, property } = bindings.path;
      const validation = pathFieldValidation(program, property, type, `validate_${snakeCase(stem)}_path`);
      const pathType = validation ? reserve(stem + "Path") : undefined;
      if (validation)
        declarations.push(
          "",
          "#[derive(serde::Deserialize)]",
          `pub struct ${pathType}(#[serde(deserialize_with = "${validation.name}")] pub ${type});`,
          ...validation.lines,
        );
      const qualified =
        pathType || bindings.typeNames.includes(type) || wireTypes.has(type) ? `types::${pathType ?? type}` : type;
      const extractor = `axum::extract::Path<${qualified}>`;
      args.push(`${name}: ${optional ? `Option<${extractor}>` : extractor}`);
    }
    if (bindings.query) args.push(`query: types::${bindings.query.name}`);
    if (bindings.headers.length) {
      const name = renderHeaders(stem, bindings.headers);
      args.push(`headers: types::${name}`);
    }
    if (accept) {
      if (!support.has("accept")) reserve("Accept");
      support.add("accept");
      args.push("accept: types::Accept");
    }
    if (body) args.push(requestBody(stem, body));
    return args;
  }

  /**
   * Declares the request headers struct and its extractor, including list and enumerated headers.
   * @returns {string} The generated struct name.
   */
  function renderHeaders(stem, headers) {
    support.add("header");
    const name = reserve(stem + "Headers");
    const fields = new Map();
    for (const { name: header, optional, property, list, allowed } of headers) {
      const wireName = header.toLowerCase();
      const field = rustIdentifier(wireName.replaceAll("-", "_"));
      expect(/^[a-z][a-z0-9_]*$/.test(field) && !fields.has(field), `Unsupported Rust field for header "${header}".`);
      let read = `request_header(&parts.headers, ${quote(wireName)})`;
      if (list || allowed) {
        const allowedValues = `&${quote(allowed ?? [])}`;
        if (list) {
          support.add("arrayHeader");
          read += `.and_then(|value| value.map(|value| parse_header_list(value, ${allowedValues})).transpose())`;
        } else {
          read += `.and_then(|value| if value.as_deref().is_none_or(|text| ${quote(allowed)}.contains(&text)) { Ok(value) } else { Err(${statusType}::BAD_REQUEST) })`;
        }
      }
      const value = optional ? read : `${read}.and_then(|value| value.ok_or(${statusType}::BAD_REQUEST))`;
      const type = list ? "Vec<String>" : "String";
      fields.set(field, {
        type: optional ? `Option<${type}>` : type,
        docs: rustDocs(program, property, "    "),
        extract: `${value}.map_err(axum::response::IntoResponse::into_response)?`,
      });
    }
    declarations.push(
      "",
      `pub struct ${name} {`,
      ...[...fields].flatMap(([field, { type, docs }]) => [...docs, `    pub ${field}: ${type},`]),
      "}",
      "",
      `impl<S: Send + Sync> axum::extract::FromRequestParts<S> for ${name} {`,
      `    type Rejection = ${responseType};`,
      "",
      "    async fn from_request_parts(",
      "        parts: &mut axum::http::request::Parts,",
      "        _state: &S,",
      "    ) -> Result<Self, Self::Rejection> {",
      "        Ok(Self {",
      ...[...fields].map(([field, { extract }]) => `            ${field}: ${extract},`),
      "        })",
      "    }",
      "}",
    );
    return name;
  }

  /**
   * Builds the argument for a request body. Declares an extractor that selects the codec from
   * `Content-Type` when an operation accepts several, and delegates multipart bodies.
   * @returns {string} A Rust argument declaration.
   */
  function requestBody(stem, body) {
    if (body.bodyKind === "multipart") return multipartRequest(stem, body);
    support.add("body");
    mimeImports.add("Mime");
    const parameter = rustIdentifier(body.property?.name ?? "body");
    expect(
      /^[a-z][a-z0-9_]*$/.test(parameter),
      `Unsupported Rust argument for body parameter "${body.property?.name ?? "body"}".`,
    );
    const optional = Boolean(body.property?.optional);
    const contentTypes = [...new Set(body.contentTypes)];
    expect(contentTypes.length, "Expected a request body media type.");
    const types = contentTypes.map((contentType) => {
      const media = mediaFor(body, contentType, "request");
      const type = bodyCodec(body, media.codec, `${stem}RequestBody`);
      return { contentType, type, ...media };
    });
    expect(
      ![
        "Self",
        "String",
        "Vec",
        "Option",
        "Result",
        "Some",
        "None",
        "Ok",
        "Err",
        "From",
        "Into",
        "Clone",
        "Send",
        "Sync",
      ].includes(stem),
      `Request type "${stem}" conflicts with a Rust name used by the emitter.`,
    );
    const name = reserve(modelNames.has(stem) ? stem + "RequestBody" : stem);
    const hasVariants = types.length > 1;
    declarations.push(
      "",
      "#[derive(Debug)]",
      ...(hasVariants
        ? [`pub enum ${name} {`, ...types.map(({ variant, type }) => `    ${variant}(${type}),`), "}"]
        : [`pub struct ${name}(pub ${types[0].type});`]),
    );

    const read = types.map(({ contentType, codec, type, variant, mimeConstant }) => {
      if (mimeConstant) mimeImports.add(mimeConstant);
      const rustValue = mimeConstant
        ? `${mimeConstant}.as_ref()`
        : contentType === xml
          ? "APPLICATION_XML"
          : quote(contentType);
      let value;
      if (codec === json) {
        value = `axum::Json::<${type}>::from_bytes(&data).map_err(axum::response::IntoResponse::into_response)?.0`;
      } else if (contentType === xml) {
        const wire = xmlModel(body.type);
        support.add("xmlMedia");
        support.add("xmlRead");
        value = `read_xml::<${wire.name}>(&data, ${quote(wire.root)}).map_err(axum::response::IntoResponse::into_response)?.into()`;
      } else if (contentType === form) {
        const fields = formFields(body.type, "request");
        if (!support.has("form")) {
          reserve("FormField");
          reserve("FormValue");
          support.add("form");
        }
        value = `read_form::<${type}>(&data, &[\n${fields
          .map(([field, kind]) => `                (${quote(field)}, ${kind}),\n`)
          .join("")}            ]).map_err(axum::response::IntoResponse::into_response)?`;
      } else if (codec === "text") {
        value =
          "std::str::from_utf8(&data).map_err(|_| axum::response::IntoResponse::into_response(axum::http::StatusCode::BAD_REQUEST))?.to_owned()";
      } else {
        value = "data";
      }
      const constructor = hasVariants ? `Self::${variant}` : "Self";
      const pattern = mimeConstant ? `Some(media) if media == ${rustValue}` : `Some(${rustValue})`;
      return `            ${pattern} => ${constructor}(${value}),`;
    });

    declarations.push(
      "",
      `impl<S: Send + Sync> axum::extract::${optional ? "OptionalFromRequest" : "FromRequest"}<S> for ${name} {`,
      `    type Rejection = ${responseType};`,
      "",
      "    async fn from_request(",
      "        request: axum::extract::Request,",
      "        state: &S,",
      `    ) -> Result<${optional ? "Option<Self>" : "Self"}, Self::Rejection> {`,
      "        let content_type = body_media(request.headers())",
      "            .map_err(axum::response::IntoResponse::into_response)?;",
      "        let data = <axum::body::Bytes as axum::extract::FromRequest<S>>::from_request(request, state)",
      "            .await.map_err(axum::response::IntoResponse::into_response)?;",
      ...(optional ? ["        if data.is_empty() {", "            return Ok(None);", "        }"] : []),
      "        let body = match content_type.as_ref().map(super::Mime::essence_str) {",
      ...read,
      `            _ => return Err(axum::response::IntoResponse::into_response(${statusType}::UNSUPPORTED_MEDIA_TYPE)),`,
      "        };",
      optional ? "        Ok(Some(body))" : "        Ok(body)",
      "    }",
      "}",
    );
    return `${parameter}: ${optional ? `Option<types::${name}>` : `types::${name}`}`;
  }

  /**
   * Declares a multipart request model and its extractor. Parts are read by name, required parts
   * are checked, and unknown parts are rejected with 400.
   * @returns {string} A Rust argument declaration.
   */
  function multipartRequest(stem, body) {
    expect(body.multipartKind === "model" && !body.property.optional, "Expected a required named multipart body.");
    const name = reserve(modelNames.has(stem) ? stem + "RequestBody" : stem);
    const argument = rustIdentifier(body.property.name);
    expect(/^[a-z][a-z0-9_]*$/.test(argument), "Expected a usable multipart body argument.");
    const names = new Set();
    const readBytes = "part.bytes().await.map_err(axum::response::IntoResponse::into_response)?";
    const readValue = `multipart_value(${readBytes}).map_err(axum::response::IntoResponse::into_response)?`;
    const fields = body.parts.map((part) => {
      const { name: wire, optional } = part;
      const field = rustIdentifier(wire);
      expect(
        /^[a-z][a-z0-9_]*$/.test(field) && !names.has(field) && !part.headers.length && part.body.bodyKind === "single",
        `Unsupported multipart part "${wire}".`,
      );
      names.add(field);
      const stem = name + operationTypeStem(field);
      const declared = part.body.type;
      const isBytes = (type) => isBinaryScalar(program, type);
      const isFiles = (type) => type.kind === "Model" && isArrayModelType(type) && isBytes(type.indexer.value);
      const alternatives = declared.kind === "Union" ? [...declared.variants.values()].map(({ type }) => type) : [];
      const binaryUnion = alternatives.length > 0 && alternatives.every((type) => isBytes(type) || isFiles(type));
      const repeated = part.multi || isFiles(declared) || binaryUnion;
      const binary = isBytes(declared) || isFiles(declared) || binaryUnion;
      const byteType = "axum::body::Bytes";
      let type;
      let parse;
      let checks = [];
      let nullable = false;
      if (binary) {
        type = byteType;
        parse = readBytes;
      } else if (alternatives.some(isBytes)) {
        const jsonTypes = alternatives.filter((type) => !isBytes(type));
        expect(
          jsonTypes.length === 1 && !repeated,
          `Unsupported file and data alternatives in multipart part "${wire}".`,
        );
        const payload = payloadType(jsonTypes[0], stem + "Json");
        type = reserve(stem + "Part");
        declarations.push(
          "",
          "#[derive(Debug)]",
          `pub enum ${type} {`,
          `    File(${byteType}),`,
          `    Json(${payload}),`,
          "}",
        );
        support.add("multipartValue");
        mimeImports.add("Mime");
        mimeImports.add("APPLICATION_JSON");
        parse = `if part.content_type().and_then(|value| value.parse::<super::Mime>().ok())
                    .is_some_and(|media| media.essence_str() == APPLICATION_JSON.as_ref()) {
                    ${type}::Json(${readValue})
                } else {
                    ${type}::File(${readBytes})
                }`;
      } else {
        const member = nullableMember(program, declared);
        const scalar = typedScalar(program, member ?? declared);
        if (scalar && scalar !== dateTime) {
          nullable = member !== undefined;
          type = nullable ? `Option<${scalar}>` : scalar;
          const targets = [declared, ...(member ? [member] : [])];
          checks = targets.flatMap((target) => {
            expect(
              !hasPayloadConstraints(program, target, unsupportedPayloadConstraints),
              `Unsupported constraints in multipart part "${wire}".`,
            );
            return payloadFieldBounds(program, target, scalar);
          });
        } else {
          type = payloadType(declared, stem + "Value");
        }
        support.add("multipartValue");
        parse = readValue;
      }
      return { wire, field, type, repeated, optional, parse, checks, nullable, property: part.property };
    });
    const badRequest = `axum::response::IntoResponse::into_response(${statusType}::BAD_REQUEST)`;
    function validatePart({ checks, nullable }) {
      if (!checks.length) return [];
      const operandFor = (operand) =>
        (nullable ? operand : operand.replace("*value", "value")).replace('"invalid decimal"', badRequest);
      const condition = checks
        .map(([operand, op, bound]) => renderBoundCheck(operandFor(operand), op, bound))
        .join(" || ");
      const guard = nullable
        ? `let Some(value) = &value && ${checks.length > 1 ? `(${condition})` : condition}`
        : condition;
      return [`                    if ${guard} { return Err(${badRequest}); }`];
    }
    declarations.push(
      "",
      "#[derive(Debug)]",
      `pub struct ${name} {`,
      ...fields.flatMap(({ field, type, repeated, optional, property }) => [
        ...rustDocs(program, property, "    "),
        `    pub ${field}: ${repeated ? `Vec<${type}>` : optional ? `Option<${type}>` : type},`,
      ]),
      "}",
      "",
      `impl<S: Send + Sync> axum::extract::FromRequest<S> for ${name} {`,
      `    type Rejection = ${responseType};`,
      "",
      "    async fn from_request(request: axum::extract::Request, state: &S) -> Result<Self, Self::Rejection> {",
      "        let mut multipart = axum::extract::Multipart::from_request(request, state).await",
      "            .map_err(axum::response::IntoResponse::into_response)?;",
      ...fields.map(({ field, repeated }) => `        let mut field_${field} = ${repeated ? "Vec::new()" : "None"};`),
      "        while let Some(part) = multipart.next_field().await.map_err(axum::response::IntoResponse::into_response)? {",
      "            match part.name() {",
      ...fields.flatMap(({ wire, field, type, repeated, parse, checks, nullable }) => [
        `                Some(${quote(wire)})${repeated ? ` | Some(${quote(wire + "[]")})` : ""} => {`,
        ...(!repeated ? [`                    if field_${field}.is_some() { return Err(${badRequest}); }`] : []),
        `                    let value: ${type} = ${parse};`,
        ...validatePart({ checks, nullable }),
        repeated
          ? `                    field_${field}.push(value);`
          : `                    field_${field} = Some(value);`,
        "                }",
      ]),
      `                _ => return Err(${badRequest}),`,
      "            }",
      "        }",
      ...fields
        .filter(({ repeated, optional }) => repeated && !optional)
        .map(({ field }) => `        if field_${field}.is_empty() { return Err(${badRequest}); }`),
      "        Ok(Self {",
      ...fields.map(
        ({ field, repeated, optional }) =>
          `            ${field}: field_${field}${repeated || optional ? "" : `.ok_or_else(|| ${badRequest})?`},`,
      ),
      "        })",
      "    }",
      "}",
    );
    return `${argument}: types::${name}`;
  }

  /**
   * Declares the response type for an operation, with a variant for each status code and media
   * type, and its `IntoResponse` implementation.
   * @param {string} stem PascalCase prefix for generated type names.
   * @param {Array} responses The operation's HTTP responses.
   * @param {string} verb The HTTP method.
   * @param {boolean} hasRequestBody Whether the operation has a request body.
   * @returns {object} The Rust return type and whether it needs the `Accept` header.
   */
  function response(stem, responses, verb, hasRequestBody) {
    const variants = new Map();
    const mediaTypes = new Set();
    const statuses = new Set();
    const bodyAliases = new Map();
    let mapType;
    for (const { statusCodes, responses: contents } of responses) {
      expect(
        statusCodes === "*" || (Number.isInteger(statusCodes) && statusCodes >= 200 && statusCodes <= 599),
        `Unsupported status "${JSON.stringify(statusCodes)}".`,
      );
      if (statusCodes !== "*") statuses.add(statusCodes);
      for (const content of contents) {
        const body = content.body?.bodyKind === "single" && isVoidType(content.body.type) ? undefined : content.body;
        const headers = Object.values(content.headers ?? {});
        expect(verb !== "head" || !body, "HEAD responses with a body are unsupported.");
        expect(!body || ![204, 205, 304].includes(statusCodes), `Response ${statusCodes} cannot carry a body.`);
        expect(!body || body.contentTypes.length, `Response ${statusCodes} has no payload media type.`);
        for (const contentType of body ? body.contentTypes : [undefined]) {
          const status = statusCodes === "*" ? "Default" : `Status${statusCodes}`;
          let variant = status;
          let type;
          const selected = body && mediaFor(body, contentType, "response");
          if (selected) {
            mediaTypes.add(contentType);
            variant += selected.variant;
            if (
              selected.codec === json &&
              isRecordModelType(body.type) &&
              !body.type.properties.size &&
              typedScalar(program, body.type.indexer.value)
            ) {
              mapType ??= reserve(stem.startsWith("Get") ? stem.slice(3) : stem + "Body");
              type = mapType;
            } else {
              type = bodyCodec(body, selected.codec, `${stem}${variant}Body`);
              if (
                body.type.kind !== "Model" ||
                program.checker.isStdType(body.type, "Array") ||
                program.checker.isStdType(body.type, "Record")
              ) {
                if (!bodyAliases.has(type)) {
                  const suffix = bodyAliases.size ? `${variant}Body` : hasRequestBody ? "ResponseBody" : "Body";
                  const alias = reserve(stem + suffix);
                  bodyAliases.set(type, alias);
                  layout.alias(alias, type);
                  declarations.push("", `pub type ${alias} = ${type};`);
                }
                type = bodyAliases.get(type);
              }
            }
          }
          expect(!variants.has(variant), `Duplicate response variant "${variant}".`);
          variants.set(variant, { statusCodes, contentType, type, body, headers, selected });
        }
      }
    }
    if (mapType) associatedTypes.push(mapType);
    const successes = [...variants.values()].filter(({ statusCodes }) => statusCodes >= 200 && statusCodes < 300);
    const [success] = successes;
    if (
      successes.length === 1 &&
      (!success.body || (success.statusCodes === 200 && success.contentType === json)) &&
      [...variants.values()].every(
        (variant) =>
          !variant.headers.length &&
          (variant === success || (!variant.body && (variant.statusCodes === "*" || variant.statusCodes >= 400))),
      )
    ) {
      const empty = !success.body;
      support.add("checkedErrorStatus");
      support.add(empty ? "statusResult" : "jsonResult");
      const payload = empty ? "()" : mapType ? `Self::${mapType}` : `types::${success.type}`;
      return {
        type: `Result<${payload}, StatusCode>`,
        accept: false,
        responseResult: {
          empty,
          successStatus: success.statusCodes,
          errorStatuses: variants.has("Default") ? undefined : [...statuses].filter((status) => status >= 400),
        },
      };
    }

    let responseName = stem + "Response";
    while (modelNames.has(responseName)) responseName = responseName.replace(/Response$/, "HttpResponse");
    const name = reserve(responseName);
    const generic = mapType ? `<${mapType}>` : "";
    const variantFields = [];
    const renderVariants = [];
    for (const [variant, { statusCodes, type, body, headers, selected }] of variants) {
      const fields = new Map();
      const values = [];
      if (statusCodes === "*") fields.set("status", { type: statusType });
      if (body) fields.set("body", { type });
      if (selected?.wildcard) fields.set("content_type", { type: "axum::http::HeaderValue" });
      for (const property of headers) {
        const wire = getHeaderFieldName(program, property).toLowerCase();
        const field = rustIdentifier(wire.replaceAll("-", "_"));
        const type = typedScalar(program, property.type);
        const encoding = getEncode(program, property);
        expect(
          (type === dateTime ? encoding?.encoding === "rfc3339" : !encoding) &&
            isHttpHeaderName(wire) &&
            /^[a-z][a-z0-9_]*$/.test(field) &&
            ["String", "i32", "i64", "serde_json::Number", dateTime].includes(type) &&
            !fields.has(field),
          `Unsupported response header "${wire}".`,
        );
        fields.set(field, {
          type: property.optional ? `Option<${type}>` : type,
          docs: rustDocs(program, property, "        "),
        });
        values.push({ wire, field, type, optional: property.optional });
      }
      const fieldNames = [...fields.keys()];
      variantFields.push([...fields.values()].map(({ type }) => type));
      const tuple = statusCodes === "*" && fields.size === 1;
      const pattern = tuple ? "(status)" : fields.size ? ` { ${fieldNames.join(", ")} }` : "";
      const status = statusCodes === "*" ? "status" : `${statusType}::from_u16(${statusCodes}).unwrap()`;
      let expression = status;
      let directResponse = false;
      if (selected?.codec === json) expression = `(${status}, axum::Json(body))`;
      if (selected?.codec === "text" || selected?.codec === bytes) expression = `(${status}, body)`;
      if (selected?.codec === serverSentEvents) expression = `(${status}, body.into_sse())`;
      if (selected?.codec === xml) {
        const wire = xmlResponse(body.type);
        support.add("xmlMedia");
        support.add("xmlWrite");
        expression = `xml_response(${status}, ${quote(wire.root)}, ${wire.value})`;
        directResponse = true;
      }
      const convert = (expr) => (directResponse ? expr : `axum::response::IntoResponse::into_response(${expr})`);
      const guards = [];
      if (statusCodes === "*" && (statuses.size || body)) {
        const forbidden = new Set([...statuses, ...(body ? [204, 205, 304] : [])]);
        const guard = `matches!(status.as_u16(), ${[...forbidden].join(" | ")})${body ? " || status.is_informational()" : ""}`;
        const statusPattern = tuple ? "(status)" : " { status, .. }";
        guards.push(
          `            Self::${variant}${statusPattern} if ${guard} => axum::response::IntoResponse::into_response(${statusType}::INTERNAL_SERVER_ERROR),`,
        );
      }
      const responseHeaders = [];
      if (headers.length) support.add("responseHeader");
      if (selected?.wildcard) {
        mimeImports.add("Mime");
        responseHeaders.push(
          '                let valid = content_type.to_str().ok().and_then(|value| value.parse::<super::Mime>().ok()).is_some_and(|value| value.type_().as_str() != "*" && value.subtype().as_str() != "*");',
          `                if !valid { return axum::response::IntoResponse::into_response(${statusType}::INTERNAL_SERVER_ERROR); }`,
          "                response.headers_mut().insert(axum::http::header::CONTENT_TYPE, content_type);",
        );
      } else if (selected?.header) {
        responseHeaders.push(
          `                response.headers_mut().insert(axum::http::header::CONTENT_TYPE, axum::http::HeaderValue::from_static(${quote(selected.header)}));`,
        );
      }
      for (const { wire, field, type, optional } of values) {
        const value = type === "String" ? `Some(${field})` : `Some(${field}.to_string())`;
        const failed = `!response_header(&mut response, ${quote(wire)}, ${value})`;
        const condition = optional ? `let Some(${field}) = ${field} && ${failed}` : failed;
        responseHeaders.push(
          `                if ${condition} {`,
          `                    return axum::response::IntoResponse::into_response(${statusType}::INTERNAL_SERVER_ERROR);`,
          "                }",
        );
      }
      renderVariants.push((types) => {
        const declaration =
          fields.size === 0
            ? [`    ${variant},`]
            : tuple
              ? [`    ${variant}(${types[0]}),`]
              : [
                  `    ${variant} {`,
                  ...[...fields].flatMap(([field, { docs = [] }], index) => [
                    ...docs,
                    `        ${field}: ${types[index]},`,
                  ]),
                  "    },",
                ];
        const unbox = fieldNames.flatMap((field, index) =>
          types[index] !== fields.get(field).type && !(field === "body" && selected?.codec === json)
            ? [`                let ${field} = *${field};`]
            : [],
        );
        const result = convert(expression);
        const signature = `            Self::${variant}${pattern} =>`;
        const body = responseHeaders.length
          ? [`                let mut response = ${result};`, ...responseHeaders, "                response"]
          : [`                ${result}`];
        const arms =
          unbox.length || responseHeaders.length
            ? [`${signature} {`, ...unbox, ...body, "            }"]
            : [`${signature} ${result},`];
        return { declaration, arms: [...guards, ...arms] };
      });
    }
    declarations.push(() => {
      const boxed = layout.boxVariants(variantFields);
      const variants = renderVariants.map((render, index) => render(boxed[index]));
      return [
        "",
        `pub enum ${name}${generic} {`,
        ...variants.flatMap(({ declaration }) => declaration),
        "}",
        "",
        `impl${mapType ? `<${mapType}: serde::Serialize>` : ""} axum::response::IntoResponse for ${name}${generic} {`,
        `    fn into_response(self) -> ${responseType} {`,
        "        match self {",
        ...variants.flatMap(({ arms }) => arms),
        "        }",
        "    }",
        "}",
      ];
    });
    return { type: `types::${name}${mapType ? `<Self::${mapType}>` : ""}`, accept: mediaTypes.size > 1 };
  }

  /**
   * Lists the fields of a URL-encoded form model with how each value is encoded: text, JSON, or
   * an array.
   * @returns {Array} Wire name and field encoding for each property.
   */
  function formFields(type, target) {
    expect(type.kind === "Model" && !type.indexer && !type.baseModel, "URL-encoded forms require a plain model.");
    return [...type.properties.values()].map((property) => {
      const kind = (type) => {
        if (type.kind === "Model" && isArrayModelType(type)) return `FormField::Array(${kind(type.indexer.value)})`;
        const scalar = typedScalar(program, type);
        if (scalar === "String" || scalar === dateTime || stringLiterals(type)) return "FormValue::Text";
        if (type.kind === "Model" || scalar === "bool" || (scalar && /^(?:i|u|f)\d+$/.test(scalar)))
          return "FormValue::Json";
        throw new UnsupportedBinding(`Unsupported form field "${property.name}" in ${target}.`);
      };
      const value = kind(property.type);
      expect(!value.startsWith("FormField::Array(FormField"), "Nested form arrays are unsupported.");
      return [
        resolveEncodedName(program, property, json),
        value.startsWith("FormField") ? value : `FormField::One(${value})`,
      ];
    });
  }

  /**
   * Declares the wire struct for an XML model, renaming fields to their XML names and recording
   * each model once. Fails for recursive models.
   * @returns {object} The generated struct name and root element.
   */
  function xmlModel(type) {
    expect(type.kind === "Model" && !type.indexer && !type.baseModel, "Expected a plain XML model.");
    if (xmlModels.has(type)) {
      const wire = xmlModels.get(type);
      expect(wire.lines, `Recursive XML model "${type.name}" is unsupported.`);
      return wire;
    }
    const model = namedModel(type);
    const name = reserve(`${model}XmlWire`);
    const root = xmlName(type);
    const wire = { name, root };
    xmlModels.set(type, wire);
    const fields = [];
    const arrays = [];
    for (const property of type.properties.values()) {
      const field = rustIdentifier(property.name.replaceAll("-", "_"));
      const wireName = xmlName(property);
      expect(
        !isAttribute(program, property) && !isUnwrapped(program, property) && !getEncode(program, property),
        `Unsupported XML encoding on "${model}.${property.name}".`,
      );
      const scalar = typedScalar(program, property.type);
      let inner = scalar;
      let into = `value.${field}`;
      let from = into;
      const attributes = [];
      if (stringLiterals(property.type)) {
        inner =
          model +
          field
            .split("_")
            .map((word) => word[0]?.toUpperCase() + word.slice(1))
            .join("");
      } else if (property.type.kind === "Model" && isArrayModelType(property.type)) {
        const element = property.type.indexer.value;
        const item = typedScalar(program, element);
        const elementWire = item ? undefined : xmlModel(element);
        const elementName = xmlName(element);
        expect(item !== dateTime, "XML arrays of datetime scalars are unsupported.");
        inner = reserve(
          name +
            field
              .split("_")
              .map((part) => part[0]?.toUpperCase() + part.slice(1))
              .join(""),
        );
        arrays.push(
          "",
          "#[derive(serde::Serialize, serde::Deserialize)]",
          `struct ${inner} {`,
          `    #[serde(rename = ${quote(elementName)}, default)]`,
          `    items: Vec<${item ?? elementWire.name}>,`,
          "}",
        );
        const map = (expr) => (elementWire ? `${expr}.into_iter().map(Into::into).collect()` : expr);
        into = property.optional
          ? `${into}.map(|items| ${inner} { items: ${map("items")} })`
          : `${inner} { items: ${map(into)} }`;
        from = property.optional ? `${from}.map(|wrapper| ${map("wrapper.items")})` : map(`${from}.items`);
      } else if (!scalar && property.type.kind === "Model") {
        inner = xmlModel(property.type).name;
        into += property.optional ? ".map(Into::into)" : ".into()";
        from = into;
      }
      expect(inner, `Unsupported XML property "${model}.${property.name}".`);
      if (property.optional) attributes.push('#[serde(skip_serializing_if = "Option::is_none")]');
      fields.push({
        field,
        into,
        from,
        lines: [
          `    #[serde(rename = ${quote(wireName)})]`,
          ...attributes.map((attribute) => `    ${attribute}`),
          `    ${field}: ${property.optional ? `Option<${inner}>` : inner},`,
        ],
      });
    }
    wire.lines = [
      ...arrays,
      "",
      "#[derive(serde::Serialize, serde::Deserialize)]",
      `struct ${name} {`,
      ...fields.flatMap(({ lines }) => lines),
      "}",
      ...[
        [model, name, "into"],
        [name, model, "from"],
      ].flatMap(([source, dest, direction]) => [
        "",
        `impl From<${source}> for ${dest} {`,
        `    fn from(value: ${source}) -> Self {`,
        "        Self {",
        ...fields.map(({ field, [direction]: expression }) => `            ${field}: ${expression},`),
        "        }",
        "    }",
        "}",
      ]),
    ];
    return wire;
  }

  /**
   * Reads the XML name of a type or property. Fails for namespaces and names Rust cannot use.
   * @returns {string}
   */
  function xmlName(target) {
    const name = resolveEncodedName(program, target, xml);
    expect(!getNs(program, target) && /^[a-zA-Z_][a-zA-Z0-9_.-]*$/.test(name), `Unsupported XML name "${name}".`);
    return name;
  }

  /**
   * Describes how to serialize an XML response body: a string, a list of models, or a model.
   * @returns {object} The root element and the expression that builds the wire value.
   */
  function xmlResponse(type) {
    if (program.checker.isStdType(type, "string")) {
      if (!support.has("xmlScalar")) {
        reserve("XmlString");
        support.add("xmlScalar");
      }
      return { root: "string", value: "XmlString { text: body }" };
    }
    if (type.kind === "Model" && isArrayModelType(type)) {
      const wire = xmlModel(type.indexer.value);
      let name = xmlLists.get(type.indexer.value);
      if (!name) {
        name = reserve(`${wire.name}List`);
        xmlLists.set(type.indexer.value, name);
        declarations.push(
          "",
          "#[derive(serde::Serialize)]",
          `struct ${name} {`,
          `    #[serde(rename = ${quote(wire.root)})]`,
          `    items: Vec<${wire.name}>,`,
          "}",
        );
      }
      return { root: wire.root + "s", value: `${name} { items: body.into_iter().map(Into::into).collect() }` };
    }
    const wire = xmlModel(type);
    return { root: wire.root, value: `${wire.name}::from(body)` };
  }

  return {
    request,
    response,
    associatedTypes,
    mimeImports,
    declarations: () => [
      ...declarations.flatMap((declaration) => (typeof declaration === "function" ? declaration() : declaration)),
      ...[...xmlModels.values()].flatMap(({ lines }) => lines),
      ...[...support].flatMap((feature) => ["", ...helpers[feature].trim().split("\n")]),
    ],
  };
}

const helpers = {
  Base64Bytes: `
/// A byte sequence encoded as a base64 string in JSON.
#[derive(Clone, Debug)]
pub struct Base64Bytes(pub Vec<u8>);

impl serde::Serialize for Base64Bytes {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        serializer.serialize_str(&STANDARD.encode(&self.0))
    }
}

impl<'de> serde::Deserialize<'de> for Base64Bytes {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        let encoded = <String as serde::Deserialize>::deserialize(deserializer)?;
        STANDARD.decode(encoded).map(Self).map_err(serde::de::Error::custom)
    }
}
`,
  optionalNullableUnixTimestamp: `
mod optional_nullable_unix_timestamp {
    use jiff::{Timestamp, fmt::serde::timestamp::second::optional};

    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<Option<Timestamp>>, D::Error> {
        optional::deserialize(deserializer).map(Some)
    }

    pub(super) fn serialize<S: serde::Serializer>(value: &Option<Option<Timestamp>>, serializer: S) -> Result<S::Ok, S::Error> {
        optional::serialize(value.as_ref().unwrap_or(&None), serializer)
    }
}
`,
  optionalUnixTimestamp: `
fn deserialize_optional_unix_timestamp<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<jiff::Timestamp>, D::Error> {
    jiff::fmt::serde::timestamp::second::required::deserialize(deserializer).map(Some)
}
`,
  multipartValue: `
fn multipart_value<T: serde::de::DeserializeOwned>(bytes: axum::body::Bytes) -> Result<T, axum::http::StatusCode> {
    if let Ok(value) = serde_json::from_slice(&bytes) {
        return Ok(value);
    }
    let value = std::str::from_utf8(&bytes)
        .ok().and_then(|text| serde_json::from_value(serde_json::Value::String(text.to_owned())).ok());
    value.ok_or(axum::http::StatusCode::UNPROCESSABLE_ENTITY)
}
`,
  queryObject: `
fn parse_query_object<T: serde::de::DeserializeOwned>(
    query: &str, name: &str, fields: Option<&[(&str, bool)]>, nullable: bool,
) -> Result<Option<Option<T>>, axum::http::StatusCode> {
    use axum::http::StatusCode;
    let mut object = serde_json::Map::new();
    let mut is_null = false;
    for (key, raw) in form_urlencoded::parse(query.as_bytes()) {
        if key == name {
            if !nullable || is_null || raw != "null" { return Err(StatusCode::BAD_REQUEST); }
            is_null = true;
            continue;
        }
        let Some(field) = key.strip_prefix(name).and_then(|key| key.strip_prefix('[')) else { continue };
        let field = field.strip_suffix(']').filter(|field| !field.is_empty() && !field.contains(['[', ']']))
            .ok_or(StatusCode::BAD_REQUEST)?;
        let is_json = match fields {
            None => false,
            Some(fields) => fields.iter().find(|(candidate, _)| *candidate == field)
                .map(|(_, is_json)| *is_json).ok_or(StatusCode::BAD_REQUEST)?,
        };
        let value = if is_json {
            serde_json::from_str(&raw).map_err(|_| StatusCode::BAD_REQUEST)?
        } else {
            serde_json::Value::String(raw.into_owned())
        };
        if object.insert(field.to_owned(), value).is_some() { return Err(StatusCode::BAD_REQUEST); }
    }
    if is_null {
        return if object.is_empty() { Ok(Some(None)) } else { Err(StatusCode::BAD_REQUEST) };
    }
    if object.is_empty() { return Ok(None); }
    serde_json::from_value(serde_json::Value::Object(object)).map(|value| Some(Some(value))).map_err(|_| StatusCode::BAD_REQUEST)
}
`,
  arrayHeader: `
fn parse_header_list(value: String, allowed: &[&str]) -> Result<Vec<String>, axum::http::StatusCode> {
    value.split(',').map(|part| {
        let text = part.trim();
        if text.is_empty() || !allowed.is_empty() && !allowed.contains(&text) {
            Err(axum::http::StatusCode::BAD_REQUEST)
        } else {
            Ok(text.to_owned())
        }
    }).collect()
}
`,
  serverSentEvents: `
/// An event in a server-sent stream.
pub enum ServerSentEvent<T> {
    Data(T),
    Named { name: String, data: T },
    Done,
}

type EventStream<T> = std::pin::Pin<Box<dyn futures_util::Stream<Item = Result<ServerSentEvent<T>, axum::Error>> + Send>>;

pub struct ServerSentEvents<T>(EventStream<T>);

impl<T: serde::Serialize + Send + 'static> ServerSentEvents<T> {
    pub fn new(stream: impl futures_util::Stream<Item = Result<ServerSentEvent<T>, axum::Error>> + Send + 'static) -> Self {
        Self(Box::pin(stream))
    }

    fn into_sse(self) -> impl axum::response::IntoResponse {
        use axum::response::sse::Event;
        use futures_util::StreamExt as _;
        axum::response::Sse::new(self.0.map(|event| match event? {
            ServerSentEvent::Data(data) => Event::default().json_data(data),
            ServerSentEvent::Named { name, data } => {
                if name.contains(['\\r', '\\n']) {
                    return Err(axum::Error::new(std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid event name")));
                }
                Event::default().event(name).json_data(data)
            }
            ServerSentEvent::Done => Ok(Event::default().data("[DONE]")),
        }))
    }
}
`,
  IsoDate: `
#[derive(Clone, Copy, Debug, serde::Deserialize, serde::Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct IsoDate(pub jiff::civil::Date);

impl TryFrom<String> for IsoDate {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let bytes = value.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err("expected a YYYY-MM-DD date");
        }
        value.parse::<jiff::civil::Date>().map(Self).map_err(|_| "invalid date")
    }
}

impl From<IsoDate> for String {
    fn from(date: IsoDate) -> Self {
        date.0.to_string()
    }
}
`,
  Rfc3339DateTime: `
#[derive(Clone, Copy, Debug, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
pub struct Rfc3339DateTime(pub jiff::Timestamp);
`,
  checkedErrorStatus: `
fn checked_error_status(
    status: axum::http::StatusCode,
    success_status: u16,
    error_statuses: Option<&[u16]>,
) -> axum::http::StatusCode {
    let code = status.as_u16();
    if code == success_status || error_statuses.is_some_and(|declared| !declared.contains(&code)) {
        axum::http::StatusCode::INTERNAL_SERVER_ERROR
    } else {
        status
    }
}
`,
  jsonResult: `
pub(super) fn json_result<T>(
    result: Result<T, axum::http::StatusCode>,
    error_statuses: Option<&[u16]>,
) -> Result<axum::Json<T>, axum::http::StatusCode> {
    result.map(axum::Json).map_err(|status| checked_error_status(status, 200, error_statuses))
}
`,
  statusResult: `
pub(super) fn status_result(
    result: Result<(), axum::http::StatusCode>,
    success_status: u16,
    error_statuses: Option<&[u16]>,
) -> axum::http::StatusCode {
    match result {
        Ok(()) => axum::http::StatusCode::from_u16(success_status).unwrap(),
        Err(status) => checked_error_status(status, success_status, error_statuses),
    }
}
`,
  header: `
fn request_header(headers: &axum::http::HeaderMap, name: &str) -> Result<Option<String>, axum::http::StatusCode> {
    use axum::http::StatusCode;

    let mut values = headers.get_all(name).iter();
    match (values.next(), values.next()) {
        (None, _) => Ok(None),
        (Some(value), None) => value.to_str().map(|text| Some(text.to_owned()))
            .map_err(|_| StatusCode::BAD_REQUEST),
        _ => Err(StatusCode::BAD_REQUEST),
    }
}
`,
  accept: `
/// All Accept header values sent with the request, in order.
pub struct Accept(pub Vec<axum::http::HeaderValue>);

impl<S: Send + Sync> axum::extract::FromRequestParts<S> for Accept {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        Ok(Self(parts.headers.get_all(axum::http::header::ACCEPT).iter().cloned().collect()))
    }
}
`,
  body: `
pub(super) fn body_media(headers: &axum::http::HeaderMap) -> Result<Option<super::Mime>, axum::http::StatusCode> {
    use axum::http::{StatusCode, header::CONTENT_TYPE};

    let mut values = headers.get_all(CONTENT_TYPE).iter();
    let Some(value) = values.next() else { return Ok(None) };
    let mime = value.to_str().ok().and_then(|value| value.parse::<super::Mime>().ok());
    match (mime, values.next()) {
        (Some(mime), None) => Ok(Some(mime)),
        _ => Err(StatusCode::UNSUPPORTED_MEDIA_TYPE),
    }
}
`,
  form: `
#[allow(dead_code)]
#[derive(Clone, Copy)]
enum FormValue {
    Text,
    Json,
}

#[allow(dead_code)]
enum FormField {
    One(FormValue),
    Array(FormValue),
}

fn read_form<T: serde::de::DeserializeOwned>(
    data: &[u8],
    fields: &[(&str, FormField)],
) -> Result<T, axum::http::StatusCode> {
    use axum::http::StatusCode;
    use serde_json::Value;

    // OpenAPI form properties are decoded by their media type after percent decoding.
    let mut object = serde_json::Map::new();
    for (name, text) in form_urlencoded::parse(data) {
        let Some((_, field)) = fields.iter().find(|(field, _)| *field == name) else { continue };
        let (kind, repeated) = match *field {
            FormField::One(kind) => (kind, false),
            FormField::Array(kind) => (kind, true),
        };
        let value = match kind {
            FormValue::Text => Value::String(text.into_owned()),
            FormValue::Json => serde_json::from_str(&text).map_err(|_| StatusCode::BAD_REQUEST)?,
        };
        if repeated {
            if let Value::Array(items) = object.entry(name.into_owned()).or_insert_with(|| Value::Array(Vec::new())) {
                items.push(value);
            }
        } else if object.insert(name.into_owned(), value).is_some() {
            return Err(StatusCode::BAD_REQUEST);
        }
    }
    serde_json::from_value(Value::Object(object)).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)
}
`,
  xmlRead: `
fn read_xml<T: serde::de::DeserializeOwned>(data: &[u8], root: &str) -> Result<T, axum::http::StatusCode> {
    use axum::http::StatusCode;
    use quick_xml::events::Event;

    let mut reader = quick_xml::Reader::from_reader(data);
    reader.config_mut().trim_text(true);
    reader.config_mut().expand_empty_elements = true;
    let mut seen_root = false;
    let mut depth = 0;
    loop {
        match reader.read_event() {
            Ok(Event::Start(node)) if depth == 0 && !seen_root && node.name().as_ref() == root.as_bytes() => {
                seen_root = true;
                depth = 1;
            }
            Ok(Event::Start(_)) if depth > 0 => depth += 1,
            Ok(Event::End(_)) if depth > 0 => depth -= 1,
            Ok(Event::Eof) if seen_root && depth == 0 => break,
            Ok(Event::Decl(_)) if !seen_root => {}
            Ok(Event::Comment(_) | Event::PI(_)) => {}
            Ok(Event::Text(text)) if depth > 0 || text.is_empty() => {}
            Ok(Event::CData(_) | Event::GeneralRef(_)) if depth > 0 => {}
            _ => return Err(StatusCode::BAD_REQUEST),
        }
    }
    quick_xml::de::from_reader(data).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)
}
`,
  xmlMedia: `const APPLICATION_XML: &str = ${quote(xml)};`,
  xmlWrite: `
fn xml_response(status: axum::http::StatusCode, root: &str, body: impl serde::Serialize) -> axum::response::Response {
    use axum::{http::{StatusCode, header}, response::IntoResponse};

    match quick_xml::se::to_string_with_root(root, &body) {
        Ok(xml) => (status, [(header::CONTENT_TYPE, APPLICATION_XML)], xml).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
`,
  xmlScalar: `
#[derive(serde::Serialize)]
struct XmlString {
    #[serde(rename = "$text")]
    text: String,
}
`,
  responseHeader: `
fn response_header(
    response: &mut axum::response::Response,
    name: &'static str,
    value: Option<String>,
) -> bool {
    use axum::http::HeaderValue;

    let Some(value) = value else { return false };
    let Ok(value) = HeaderValue::from_str(&value) else { return false };
    response.headers_mut().insert(name, value);
    true
}
`,
};

// Payload model generation.
const payloadDerives = "#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]";

const lengthBounds = [
  [getMinLength, "<"],
  [getMaxLength, ">"],
];
const integerBounds = [
  [getMinValueAsNumeric, "<"],
  [getMaxValueAsNumeric, ">"],
  [getMinValueExclusiveAsNumeric, "<="],
  [getMaxValueExclusiveAsNumeric, ">="],
];
const structuredBounds = [
  [getMinItems, "<"],
  [getMaxItems, ">"],
];
const unsupportedPayloadConstraints = [getFormat, getPattern, getMinItems, getMaxItems];
const payloadConstraints = [
  ...unsupportedPayloadConstraints,
  ...[...lengthBounds, ...integerBounds].map(([read]) => read),
];

/**
 * Tests whether any of the given constraint decorators is set on a target.
 */
function hasPayloadConstraints(program, target, constraints = payloadConstraints) {
  return constraints.some((constraint) => constraint(program, target) !== undefined);
}

/**
 * Tests whether a union of numeric literals already fits the target's numeric bounds, so no
 * runtime check is needed.
 */
function numericLiteralsSatisfyBounds(program, type) {
  if (
    type.kind !== "Union" ||
    hasPayloadConstraints(program, type, [...lengthBounds.map(([read]) => read), ...unsupportedPayloadConstraints])
  )
    return false;
  const members = [...type.variants.values()].map(({ type }) => type).filter((member) => !isNullType(member));
  return (
    members.length > 0 &&
    members.every(
      (member) =>
        member.kind === "Number" &&
        integerBounds.every(([read, op]) => {
          const limit = read(program, type);
          if (!limit) return true;
          const maximum = limit.asBigInt();
          const value = member.numericValue.asBigInt();
          if (maximum === null || value === null) return false;
          if (op === "<") return value >= maximum;
          if (op === ">") return value <= maximum;
          if (op === "<=") return value > maximum;
          return value < maximum;
        }),
    )
  );
}

const scalarTypes = {
  string: "String",
  url: "url::Url",
  boolean: "bool",
  integer: "i64",
  int8: "i8",
  int16: "i16",
  int32: "i32",
  int64: "i64",
  uint8: "u8",
  uint16: "u16",
  uint32: "u32",
  uint64: "u64",
  float32: "f32",
  float64: "f64",
  numeric: "serde_json::Number",
};

/**
 * Returns the distinct string values of a string enum, a union of string literals, or a single
 * literal.
 *
 * @returns {string[]|undefined} The values, or `undefined` if the type is not made of strings.
 */
function stringLiterals(type) {
  if (type.kind === "Enum") {
    const values = [...type.members.values()].map((member) => member.value ?? member.name);
    if (values.length && values.every((value) => typeof value === "string")) return [...new Set(values)];
    return;
  }
  const members = type.kind === "Union" ? [...type.variants.values()].map(({ type }) => type) : [type];
  if (members.length && members.every(({ kind }) => kind === "String")) {
    return [...new Set(members.map(({ value }) => value))];
  }
}

/**
 * Derives a Rust enum variant name from a literal value (`"gpt-4"` becomes `Gpt4`).
 */
function literalVariant(value) {
  const name = value
    .replace(/\+(?=\d)/g, "_plus_")
    .replace(/-(?=\d)/g, "_minus_")
    .split(/[^a-zA-Z0-9]+/)
    .filter(Boolean)
    .map((word) => word[0].toUpperCase() + word.slice(1))
    .join("");
  return /^\d/.test(name) ? `Value${name}` : name;
}

/**
 * Renders a Rust enum for a set of string literals, with `serde(rename)` on each variant.
 *
 * @returns {string[]|undefined} Lines of Rust, or `undefined` when the values do not make valid
 * unique variants.
 */
function renderLiteralEnum(name, values) {
  const variants = values.map(literalVariant);
  if (
    !values.every((value) => value.isWellFormed() && !/[\u0000-\u001f]/u.test(value)) ||
    variants.some((variant) => !/^[A-Z][a-zA-Z0-9]*$/.test(variant) || variant === "Self") ||
    new Set(variants).size !== values.length
  )
    return undefined;
  return [
    "",
    "#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]",
    `pub enum ${name} {`,
    ...values.flatMap((value, index) => [`    #[serde(rename = ${JSON.stringify(value)})]`, `    ${variants[index]},`]),
    "}",
  ];
}

/**
 * Maps a payload scalar to its Rust type, including `utcDateTime` and the `scalarTypes` table.
 *
 * @returns {string|undefined} The Rust type, or `undefined` for unknown or custom-encoded scalars.
 */
function typedScalar(program, type) {
  for (let scalar = type; scalar?.kind === "Scalar"; scalar = scalar.baseScalar) {
    if (getEncode(program, scalar)) return;
    if (program.checker.isStdType(scalar, "utcDateTime")) return dateTime;
    if (program.checker.isStdType(scalar) && Object.hasOwn(scalarTypes, scalar.name)) return scalarTypes[scalar.name];
  }
}

/**
 * Collects the runtime checks implied by a field's length, numeric and item-count bounds.
 * Throws an unsupported-binding error for bounds the Rust type cannot check.
 *
 * @returns {Array} Tuples of `[value expression, comparison, bound]` that reject a value.
 */
function payloadFieldBounds(program, field, scalar, array = scalar.startsWith("Vec<")) {
  const checks = [];
  for (const [read, comparison] of lengthBounds) {
    const bound = read(program, field);
    if (bound === undefined) continue;
    expect(
      ["String", "url::Url"].includes(scalar) && Number.isSafeInteger(bound) && bound >= 0,
      "Length constraints require a string with representable bounds.",
    );
    const value = scalar === "String" ? "value" : "value.as_str()";
    if (comparison !== "<" || bound !== 0) checks.push([`${value}.chars().count()`, comparison, bound]);
  }
  for (const [read, comparison] of structuredBounds) {
    const bound = read(program, field);
    if (bound === undefined) continue;
    expect(
      array && Number.isSafeInteger(bound) && bound >= 0,
      "Item count constraints require an array with representable bounds.",
    );
    if (comparison !== "<" || bound !== 0) checks.push(["value.len()", comparison, bound]);
  }
  for (const [read, comparison] of integerBounds) {
    const bound = read(program, field);
    if (bound === undefined) continue;
    if (/^f(32|64)$/.test(scalar) && Number.isFinite(bound.asNumber())) {
      checks.push(["*value", comparison, `${bound}_${scalar}`]);
      continue;
    }
    if (scalar === "serde_json::Number") {
      checks.push([
        'value.to_string().parse::<bigdecimal::BigDecimal>().map_err(|_| "invalid decimal")?',
        comparison,
        `${quote(bound.toString())}.parse::<bigdecimal::BigDecimal>().expect("valid TypeSpec bound")`,
      ]);
      continue;
    }
    const number = rustIntegerValue(bound, scalar);
    expect(number !== undefined, "Numeric constraints require bounds within the Rust integer range.");
    const [, sign, width] = /^([iu])(8|16|32|64)$/.exec(scalar);
    const limit = 1n << BigInt(Number(width) - Number(sign === "i"));
    if (
      (comparison === "<" && BigInt(number) === (sign === "i" ? -limit : 0n)) ||
      (comparison === ">" && BigInt(number) === limit - 1n)
    )
      continue;
    checks.push(["*value", comparison, number]);
  }
  return checks;
}

/**
 * Appends `_2`, `_3`, … to a name until it is not in `taken`.
 */
function uniqueName(name, taken) {
  let candidate = name;
  for (let count = 2; taken.has(candidate); count++) candidate = `${name}_${count}`;
  return candidate;
}

/**
 * Names the validation module for a constrained payload field after its constraints, for
 * example `optional_string_max_len_2000` or `i32_min_0_max_100`. Fields with identical
 * constraints share one module.
 *
 * @param {string} scalar The Rust type, without any `Option` wrapper.
 * @param {boolean} optional Whether the property is optional.
 * @param {boolean} nullable Whether the value may be `null`.
 * @param {Array} checks Bound checks as `[value expression, comparison, bound]` tuples.
 * @param {string[]} patterns Regex patterns the value must match.
 * @param {number} [maxWords] How many trailing words of the element or type name to keep.
 * @returns {string|undefined} A snake_case name, or `undefined` when a bound has no readable form.
 */
function payloadBoundsName(scalar, optional, nullable, checks, patterns, maxWords = 3) {
  const number = (text) => {
    const match = /^(-?)(\d+)(?:\.(\d+))?(?:_f(?:32|64))?$/.exec(text);
    if (match) return `${match[1] ? "neg" : ""}${match[2]}${match[3] ? `p${match[3]}` : ""}`;
  };
  const words = (type) =>
    snakeCase(type.replace(/^(?:\w+::)*/, "").replace(/<(.*)>/, "_of_$1"))
      .replace(/[^a-z0-9_]+/g, "_")
      .replace(/^_+|_+$/g, "")
      .split("_")
      .slice(-maxWords)
      .join("_");
  const subject = scalar.startsWith("Vec<")
    ? `${words(scalar.slice(4, -1))}_list`
    : scalar === "serde_json::Number"
      ? "number"
      : words(scalar);
  const parts = [optional ? "optional" : "", nullable ? "nullable" : "", subject];
  for (const [value, comparison, bound] of checks) {
    const decimal = /^"(-?\d+(?:\.\d+)?)"\.parse/.exec(bound);
    const text = number(decimal ? decimal[1] : String(bound));
    if (text === undefined) return;
    const length = /\.len\(\)$|\.count\(\)$/.test(value);
    const kind = length
      ? {
          "<": `min_${scalar.startsWith("Vec<") ? "items" : "len"}`,
          ">": `max_${scalar.startsWith("Vec<") ? "items" : "len"}`,
        }[comparison]
      : { "<": "min", ">": "max", "<=": "above", ">=": "below" }[comparison];
    if (!kind) return;
    parts.push(kind, text);
  }
  // A short hash tells different regexes apart and stays stable when other modules change.
  for (const pattern of patterns) parts.push("pattern", createHash("sha256").update(pattern).digest("hex").slice(0, 6));
  return parts.filter(Boolean).join("_");
}

/**
 * Words the error for a failed bound check, naming the limit that was broken, for example
 * `value must be at most 500 characters`.
 *
 * @param {string} value The Rust expression that is compared.
 * @param {string} comparison The comparison that rejects the value (`<`, `>`, `<=` or `>=`).
 * @param {string|number} bound The limit, as Rust source.
 * @param {string} scalar The Rust type being checked.
 * @returns {string}
 */
function boundMessage(value, comparison, bound, scalar) {
  const decimal = /^"(-?[\d.]+)"\.parse/.exec(bound);
  const limit = decimal ? decimal[1] : String(bound).replace(/_f(?:32|64)$/, "");
  if (/\.len\(\)$|\.count\(\)$/.test(value)) {
    const unit = scalar.startsWith("Vec<") ? "item" : "character";
    return `value must have ${comparison === "<" ? "at least" : "at most"} ${limit} ${unit}${limit === "1" ? "" : "s"}`;
  }
  const relation = { "<": "at least", ">": "at most", "<=": "greater than", ">=": "less than" }[comparison];
  return `value must be ${relation} ${limit}`;
}

/**
 * Renders a validation module for one constrained field, with `serialize` and `deserialize`
 * functions used through `#[serde(with = ...)]`, so bounds and regex patterns apply in both
 * directions.
 *
 * @returns {string[]} Lines of Rust.
 */
function renderPayloadBounds(name, type, scalar, optional, nullable, checks, patterns) {
  const localType = (type) =>
    type.replace(/(?<!:)\b[A-Z][A-Za-z0-9_]*\b(?!:)/g, (ident) =>
      ["String", "Option", "Vec", "Box"].includes(ident) ? ident : `super::${ident}`,
    );
  type = localType(type);
  const fieldType = optional ? `Option<${type}>` : type;
  const validation = (borrow, layers, errorType) => {
    const validate = (value) => `validate(${value}).map_err(serde::${errorType}::Error::custom)?;`;
    if (!layers) return [`        ${validate(`${borrow}value`)}`];
    const pattern = "Some(".repeat(layers) + "value" + ")".repeat(layers);
    return [`        if let ${pattern} = ${borrow}value {`, `            ${validate("value")}`, "        }"];
  };
  const reference =
    scalar === "String" ? "str" : scalar.startsWith("Vec<") ? `[${localType(scalar.slice(4, -1))}]` : localType(scalar);
  return [
    "",
    `mod ${name} {`,
    `    fn validate(value: &${reference}) -> Result<(), &'static str> {`,
    ...checks.flatMap((bound) => [
      `        if ${renderBoundCheck(...bound)} {`,
      `            return Err(${quote(boundMessage(...bound, scalar))});`,
      "        }",
    ]),
    ...patterns.flatMap((pattern, index) => [
      `        static PATTERN_${index}: std::sync::OnceLock<Result<regex::Regex, regex::Error>> = std::sync::OnceLock::new();`,
      `        let pattern = PATTERN_${index}.get_or_init(|| regex::Regex::new(${quote(pattern)})).as_ref().map_err(|_| "invalid schema pattern")?;`,
      `        if !pattern.is_match(${scalar === "String" ? "value" : "value.as_str()"}) { return Err(${quote(`value does not match the pattern ${pattern}`)}); }`,
    ]),
    "        Ok(())",
    "    }",
    "",
    "    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(",
    "        deserializer: D,",
    `    ) -> Result<${fieldType}, D::Error> {`,
    `        let value: ${type} = serde::Deserialize::deserialize(deserializer)?;`,
    ...validation("&", Number(nullable), "de"),
    `        Ok(${optional ? "Some(value)" : "value"})`,
    "    }",
    "",
    "    pub(super) fn serialize<S: serde::Serializer>(",
    `        value: &${fieldType}, serializer: S,`,
    "    ) -> Result<S::Ok, S::Error> {",
    ...validation("", Number(optional) + Number(nullable), "ser"),
    "        serde::Serialize::serialize(value, serializer)",
    "    }",
    "}",
  ];
}

/**
 * Renders a failing-bound condition, using `.is_empty()` for a minimum length of one.
 */
function renderBoundCheck(value, comparison, bound) {
  if (comparison === "<" && bound === 1 && value.endsWith(".len()")) {
    return value.slice(0, -".len()".length) + ".is_empty()";
  }
  return `${value} ${comparison} ${bound}`;
}

/**
 * Creates an estimator of Rust type sizes. Its `boxVariants` method boxes the largest fields of
 * a union with oversized variants, which keeps the output free of Clippy's
 * `large_enum_variant` warning.
 *
 * @returns {object} Recorders for structs, unions, literal enums and aliases, plus `boxVariants`.
 */
function createPayloadLayout() {
  // Estimate layout on 64-bit targets, with headroom below Clippy's 200-byte threshold.
  const variantSizeDifference = 192;
  const named = new Map();
  const aliases = new Map();
  const scalar = new Map(
    Object.entries({
      "()": [0, 1],
      bool: [1, 1, true],
      i8: [1, 1],
      u8: [1, 1],
      i16: [2, 2],
      u16: [2, 2],
      i32: [4, 4],
      u32: [4, 4],
      f32: [4, 4],
      i64: [8, 8],
      u64: [8, 8],
      f64: [8, 8],
      String: [24, 8, true],
      Vec: [24, 8, true],
      Box: [8, 8, true],
      Base64Bytes: [24, 8, true],
      "std::collections::BTreeMap": [24, 8, true],
      "axum::body::Bytes": [32, 8, true],
      "axum::http::HeaderValue": [40, 8, true],
      [statusType]: [2, 2, true],
      [dateTime]: [16, 8],
      Rfc3339DateTime: [16, 8],
      IsoDate: [4, 2],
      ServerSentEvents: [16, 8, true],
      "serde_json::Number": [24, 8, true],
      "serde_json::Value": [32, 8, true],
      "url::Url": [88, 8, true],
    }),
  );
  const alignTo = (size, align) => Math.ceil(size / align) * align;

  /**
   * Estimates the size, alignment and niche of a Rust type, for deciding which fields to box.
   * @returns {Array} `[size, align, niche]`.
   */
  function measure(type) {
    if (aliases.has(type)) return measure(aliases.get(type));
    if (type.startsWith("Option<")) {
      const [size, align, niche] = measure(type.slice(7, -1));
      return [niche ? size : size + align, align];
    }
    return named.get(type) ?? scalar.get(type.split("<", 1)[0]) ?? [0, 1];
  }

  /**
   * Estimates the layout of a struct or variant from its field types.
   * @returns {Array} `[size, align, niche]`.
   */
  function measureFields(types) {
    const fields = types.map(measure);
    const align = Math.max(1, ...fields.map(([, align]) => align));
    const size = fields.reduce((total, [size]) => total + size, 0);
    return [alignTo(size, align), align, fields.some(([, , niche]) => niche)];
  }

  /**
   * Boxes the largest field of the largest variant until no variant is much larger than the next,
   * which avoids Clippy's `large_enum_variant`.
   * @param {string[][]} variants Field types of each variant.
   * @returns {string[][]} The field types, with oversized ones wrapped in `Box`.
   */
  function boxVariants(variants) {
    const fields = variants.map((types) => types.map((type) => ({ type, size: measure(type)[0] })));
    const variantsBySize = fields.map((fields) => ({
      fields,
      size: fields.reduce((total, { size }) => total + size, 0),
    }));
    while (variantsBySize.length > 1) {
      variantsBySize.sort((a, b) => b.size - a.size);
      const [largest, next] = variantsBySize;
      if (largest.size - next.size <= variantSizeDifference) break;
      const field = largest.fields.reduce((a, b) => (a.size < b.size ? b : a));
      if (field.size <= 8) break;
      largest.size -= field.size - 8;
      field.type = `Box<${field.type}>`;
      field.size = 8;
    }
    return fields.map((fields) => fields.map(({ type }) => type));
  }

  return {
    boxVariants,
    alias: (name, type) => aliases.set(name, type),
    struct: (name, fields) => named.set(name, measureFields(fields)),
    literals: (name, count) => {
      const size = count <= 256 ? 1 : 2;
      named.set(name, [size, size, count < 256]);
    },
    union: (name, variants) => {
      const layouts = variants.map(measureFields);
      const align = Math.max(1, ...layouts.map(([, align]) => align));
      const size = Math.max(0, ...layouts.map(([size]) => size));
      named.set(name, [alignTo(size + Number(variants.length > 1), align), align, variants.length < 256]);
    },
  };
}

/**
 * Renders every payload model as Rust: structs, enums, `@oneOf` unions, maps, defaults and
 * the validation helpers.
 *
 * @param {object} program The compiled TypeSpec program.
 * @param {Map} payloadModels Models to render.
 * @param {boolean} denyUnknownFields Add `#[serde(deny_unknown_fields)]` to structs without an
 * indexer. A struct with an indexer already accepts additional properties.
 * @returns {string[]} Lines of Rust.
 */
function renderPayloadModels(
  program,
  payloadModels,
  reservedTypeNames,
  rustIdentifier,
  reportUnsupported,
  wireTypes,
  layout,
  denyUnknownFields,
) {
  const payloadNames = new Map([...payloadModels].map(([name, type]) => [type, name]));
  const declarations = new Map();
  const modelTypes = new Map();
  const rendering = new Map();
  const validations = new Map();
  const defaults = [];
  const unionMembers = new Map();
  const literalTypes = new Map();
  let hasOptionalFields = false;
  let hasOptionalUnixTimestamp = false;
  let hasOptionalNullableUnixTimestamp = false;
  const literals = [];

  /**
   * Reports an unsupported construct and returns `undefined`, so callers can skip the item.
   */
  function unsupported(target, reason) {
    reportUnsupported(target, reason);
    return undefined;
  }

  /**
   * Maps a type to its Rust field type, declaring any model, union or enum it needs. The renderer
   * for everything a payload field can hold.
   * @param {object} target The model or property the type belongs to, for diagnostics and defaults.
   * @param {string} nameHint Name for an anonymous type.
   * @param {boolean} [indirect] Whether the position is already behind a pointer, so recursion needs no `Box`.
   * @returns {string|undefined} The Rust type, or `undefined` after reporting a diagnostic.
   */
  function renderType(type, target, nameHint, indirect = false) {
    const part = getHttpPart(program, type);
    if (part) return renderType(part.type, target, nameHint, indirect);
    const scalar = typedScalar(program, type);
    if (scalar) {
      if (scalar === dateTime && target.kind !== "ModelProperty") {
        wireTypes.add("Rfc3339DateTime");
        return "Rfc3339DateTime";
      }
      return scalar;
    }
    if (program.checker.isStdType(type, "plainDate")) {
      wireTypes.add("IsoDate");
      return "IsoDate";
    }
    if (isBinaryScalar(program, type)) {
      wireTypes.add("Base64Bytes");
      return "Base64Bytes";
    }
    if (isNullType(type)) return "()";
    if (type.kind === "Intrinsic" && type.name === "unknown") return "serde_json::Value";
    const nullable = nullableMember(program, type, target);
    if (nullable) {
      const inner = renderType(nullable, nullable, nameHint, indirect);
      return inner && `Option<${inner}>`;
    }
    if (["Union", "Enum", "String", "Number", "Boolean"].includes(type.kind)) {
      const hint = type.kind === "Union" && !type.name ? nameHint + "Union" : nameHint;
      return renderUnion(type, target, hint, indirect);
    }
    if (type.kind === "Model") {
      if (program.checker.isStdType(type, "Array") || program.checker.isStdType(type, "Record")) {
        return renderCollection(type, target, nameHint);
      }
      return renderModel(type, nameHint, indirect);
    }
    return unsupported(target, `Unsupported payload type ${type.kind}${type.name ? ` "${type.name}"` : ""}.`);
  }

  /**
   * Declares a Rust enum for a union: string literal enums, numeric and boolean literal enums, and
   * untagged unions. Exclusive `@oneOf` unions get a deserializer that dispatches on the
   * discriminator when there is one.
   * @returns {string|undefined} The Rust type, or `undefined` after reporting a diagnostic.
   */
  function renderUnion(type, target, nameHint, indirect) {
    const localOneOf = getOneOf(program, target) && !getOneOf(program, type) && target !== type;
    const key = localOneOf || ["String", "Number", "Boolean"].includes(type.kind) ? nameHint : type;
    const existing = declarations.get(key)?.name;
    if (existing) return existing;
    const active = rendering.get(key);
    if (active) return indirect ? active : `Box<${active}>`;
    const name = localOneOf ? nameHint : (payloadNames.get(type) ?? (type.name ? rustModelName(type.name) : nameHint));
    if (!name || reservedTypeNames.has(name) || (modelTypes.has(name) && modelTypes.get(name) !== key)) {
      return unsupported(target, `Cannot allocate a distinct Rust type name for "${name ?? nameHint}".`);
    }
    modelTypes.set(name, key);
    const strings = stringLiterals(type);
    if (strings) {
      const declaration = renderLiteralEnum(name, strings);
      if (!declaration) return unsupported(target, `String values cannot be represented by Rust enum "${name}".`);
      literalTypes.set(name, strings);
      layout.literals(name, strings.length);
      declarations.set(key, { name, declaration });
      return name;
    }
    const numberTypes = type.kind === "Union" ? [...type.variants.values()].map(({ type }) => type) : [type];
    if (numberTypes.length && numberTypes.every(({ kind }) => kind === "Number")) {
      const numbers = numberTypes.map(({ numericValue }) => rustIntegerValue(numericValue, "i64"));
      if (numbers.includes(undefined)) return unsupported(target, "Expected integer literals in the Rust i64 range.");
      const values = [...new Set(numbers)];
      if (getOneOf(program, type) && values.length !== numbers.length) {
        return unsupported(target, "Duplicate numeric literals in exclusive union.");
      }
      layout.literals(name, values.length);
      declarations.set(key, { name, declaration: renderNumericEnum(name, values) });
      return name;
    }
    if (type.kind === "Boolean") {
      layout.literals(name, 1);
      declarations.set(key, { name, declaration: renderNumericEnum(name, [String(type.value)], "bool") });
      return name;
    }
    if (type.kind !== "Union" || getDiscriminator(program, type)) {
      return unsupported(target, `Unsupported payload union or enum "${name}".`);
    }

    rendering.set(key, name);
    const variants = [...type.variants.values()];
    const names = new Set();
    const unboxed = variants.map(({ type: member, name: variant }) => {
      const base = typeof variant === "string" ? literalVariant(variant) : member.name && rustModelName(member.name);
      const fallback = isNullType(member) ? "Null" : `Variant${names.size + 1}`;
      let label = base && base !== "Self" ? base : fallback;
      if (names.has(label)) label += names.size + 1;
      names.add(label);
      return [label, renderType(member, member, name + label)];
    });
    rendering.delete(key);
    if (unboxed.some(([, type]) => !type)) return undefined;
    const boxed = layout.boxVariants(unboxed.map(([, type]) => [type]));
    const members = unboxed.map(([variant], index) => [variant, boxed[index][0]]);
    layout.union(name, boxed);
    const exclusive = localOneOf || getOneOf(program, type);
    const declaration = [
      ...rustDocs(program, type, ""),
      exclusive ? "#[derive(Clone, Debug, serde::Serialize)]" : payloadDerives,
      "#[serde(untagged)]",
      `pub enum ${name} {`,
      ...members.map(([variant, type]) => `    ${variant}(${type}),`),
      "}",
      ...(exclusive ? renderExclusiveDeserializer(name, members, discriminatorTags(type, target, variants)) : []),
    ];
    declarations.set(key, { name, declaration });
    unionMembers.set(
      name,
      unboxed.map(([variant, rust], index) => [variant, rust, variants[index].type, boxed[index][0] !== rust]),
    );
    return name;
  }

  // Resolves the imported discriminator property and each variant's literal tag. Returns
  // undefined unless every variant is a model with a required, disjoint string-literal tag.
  /**
   * Reads imported discriminator metadata and checks that every variant has a required, distinct
   * string-literal tag field.
   * @returns {object|undefined} The tag property and the tags of each variant, or `undefined` to try each variant.
   */
  function discriminatorTags(type, target, variants) {
    let property;
    for (const entity of new Set([target, type])) {
      const extensions = getExtensions(program, entity);
      for (const key of ["x-openapi-discriminator", "x-github-discriminator"]) {
        property ??= extensions.get(key)?.propertyName;
      }
    }
    if (typeof property !== "string" || !property) return;
    const seen = new Set();
    const tags = [];
    for (const { type: member } of variants) {
      const field = member.kind === "Model" ? member.properties.get(property) : undefined;
      const values = field && !field.optional ? stringLiterals(field.type) : undefined;
      if (!values?.length || values.some((value) => seen.has(value) || !/^[\x20-\x7e]+$/.test(value))) return;
      for (const value of values) seen.add(value);
      tags.push(values);
    }
    return { property, tags };
  }

  /**
   * Renders a property's default value as a Rust expression, looking through nullable and literal
   * types.
   * @returns {string|undefined} The Rust expression, or `undefined` if it cannot be represented.
   */
  function modelDefault(value, rust, source, literals = literalTypes.get(rust)) {
    const direct = rustDefault(value, rust, literals);
    if (direct !== undefined) return direct;
    if (source.kind === "Boolean" && value.valueKind === "BooleanValue" && value.value === source.value) {
      return `${rust}::${literalVariant(String(value.value))}`;
    }
    if (rust.startsWith("Option<")) {
      const inner = modelDefault(value, rust.slice(7, -1), nullableMember(program, source) ?? source, literals);
      if (inner !== undefined) return `Some(${inner})`;
    }
    if (value.valueKind === "ArrayValue" && rust.startsWith("Vec<")) {
      const members = value.values.map((member) =>
        modelDefault(member, rust.slice(4, -1), source.indexer?.value ?? source),
      );
      if (members.every((member) => member !== undefined)) return `vec![${members.join(", ")}]`;
    }
    if (value.valueKind === "ObjectValue") {
      const defaultJson = JSON.stringify(serializeValueAsJson(program, value, source));
      return `serde_json::from_str(${quote(defaultJson)}).expect("TypeSpec object default")`;
    }
    for (const [variant, member, source, boxed] of unionMembers.get(rust) ?? []) {
      if (isNullType(source) && value.valueKind === "NullValue") return `${rust}::${variant}(())`;
      const expression = modelDefault(value, member, source);
      if (expression !== undefined) return `${rust}::${variant}(${boxed ? `Box::new(${expression})` : expression})`;
    }
  }

  /**
   * Renders an array as `Vec<T>` or a string-keyed map as `BTreeMap<String, T>`.
   * @returns {string|undefined}
   */
  function renderCollection(model, target, nameHint) {
    const item = renderType(model.indexer.value, target, `${nameHint}Item`, true);
    if (!item) return undefined;
    return isArrayModelType(model) ? `Vec<${item}>` : `std::collections::BTreeMap<String, ${item}>`;
  }

  /**
   * Declares a Rust struct for a model: its fields, serde attributes, defaults and validation, and
   * `deny_unknown_fields` when enabled. Models that refer to themselves are boxed.
   * @returns {string|undefined} The Rust type name, or `undefined` after reporting a diagnostic.
   */
  function renderModel(model, nameHint, indirect = false) {
    const name = payloadNames.get(model) ?? (model.name ? rustModelName(model.name) : nameHint);
    if (!name || name === "Self" || ["String", "Option", "Result", "Vec"].includes(name)) {
      return unsupported(model, "Expected a named JSON payload model with a usable Rust type name.");
    }
    if (rendering.has(model)) {
      const active = rendering.get(model);
      if (!model.indexer) return indirect ? active : `Box<${active}>`;
      return unsupported(model, `Recursive payload model "${name}" is unsupported by model generation.`);
    }
    const existing = declarations.get(model);
    if (existing) return existing.name;
    if (reservedTypeNames.has(name)) {
      return unsupported(model, `Payload model "${name}" conflicts with another type in the generated API module.`);
    }
    if (modelTypes.has(name) && modelTypes.get(name) !== model) {
      return unsupported(model, `Distinct JSON payload models resolve to the same Rust name "${name}".`);
    }
    if (model.baseModel || getDiscriminator(program, model)) {
      return unsupported(model, `Payload model "${name}" uses inheritance or a discriminator.`);
    }

    modelTypes.set(name, model);
    rendering.set(model, name);
    let declaration;
    if (model.indexer && !model.properties.size) {
      if (isArrayModelType(model) || isRecordModelType(model)) {
        const collection = renderCollection(model, model, name);
        if (collection) {
          layout.alias(name, collection);
          declaration = [...rustDocs(program, model, ""), `pub type ${name} = ${collection};`];
        }
      } else {
        unsupported(model, `Payload model "${name}" combines named fields with an indexer.`);
      }
    } else {
      const fieldNames = new Set();
      const fields = [];
      const fieldTypes = [];
      for (const property of model.properties.values()) {
        const normalized = rustIdentifier(property.name.replace(/[^a-zA-Z0-9_]+/g, "_").replace(/^_+/, ""));
        let field = /^[a-z]/.test(normalized) ? normalized : `field_${normalized}`;
        while (fieldNames.has(field)) field += "_";
        const wireName = resolveEncodedName(program, property, "application/json");
        if (
          !/^[a-z][a-z0-9_]*$/.test(field) ||
          fieldNames.has(field) ||
          !wireName.isWellFormed() ||
          /[\u0000-\u001f]/u.test(wireName)
        ) {
          unsupported(property, "Expected a distinct JSON property that can be represented in Rust.");
          continue;
        }
        const encoding = getEncode(program, property);
        const nullableType = nullableMember(program, property.type, property);
        const unixTimestamp =
          encoding?.encoding === "unixTimestamp" &&
          program.checker.isStdType(encoding.type, "integer") &&
          typedScalar(program, nullableType ?? property.type) === dateTime;
        if (encoding && !unixTimestamp) {
          unsupported(property, "Payload property encodings are unsupported by model generation.");
          continue;
        }
        const values = stringLiterals(property.type);
        let type = unixTimestamp ? (nullableType ? `Option<${dateTime}>` : dateTime) : undefined;
        if (values) {
          type = name + operationTypeStem(field);
          const declaration = renderLiteralEnum(type, values);
          if (!declaration || reservedTypeNames.has(type) || modelTypes.has(type)) {
            unsupported(property, `String literals cannot be represented by a distinct Rust enum "${type}".`);
            continue;
          }
          reservedTypeNames.add(type);
          literalTypes.set(type, values);
          layout.literals(type, values.length);
          literals.push(...declaration);
        }
        type ||= renderType(property.type, property, name + operationTypeStem(field));
        if (!type) continue;

        const nullable = type.startsWith("Option<");
        const scalar = nullable ? type.slice("Option<".length, -1) : type;
        let checks;
        let patterns;
        try {
          const targets = [property];
          for (let value = property.type; value; value = value.kind === "Scalar" ? value.baseScalar : undefined) {
            targets.push(value);
          }
          checks = targets.flatMap((target) =>
            payloadFieldBounds(program, target, scalar, isArrayModelType(nullableType ?? property.type)),
          );
          patterns = [
            ...new Set(targets.map((target) => getPattern(program, target)).filter((pattern) => pattern !== undefined)),
          ].map((pattern) => {
            expect(["String", "url::Url"].includes(scalar), "Pattern constraints require a string or URL.");
            const translated = portablePattern(pattern);
            expect(translated, `Unsupported payload regex pattern "${pattern}".`);
            return translated;
          });
        } catch (error) {
          if (!(error instanceof UnsupportedBinding)) throw error;
          unsupported(property, error.message);
          continue;
        }

        fieldNames.add(field);
        fields.push(...rustDocs(program, property, "    "));
        const format = getFormat(program, property) ?? getFormat(program, property.type);
        if (format) fields.push(`    /// Wire format: \`${format.replace(/[\r\n]/g, " ")}\`.`);
        if (wireName !== field) fields.push(`    #[serde(rename = ${JSON.stringify(wireName)})]`);
        let defaultAttribute = property.optional ? "default" : "";
        if (property.defaultValue !== undefined) {
          const value = modelDefault(property.defaultValue, type, property.type, values);
          if (value === undefined) {
            unsupported(property, `Unsupported default for payload property "${property.name}".`);
            continue;
          }
          const fn = `payload_default_${defaults.length + 1}`;
          const returnType = property.optional ? `Option<${type}>` : type;
          const expression = property.optional ? `Some(${value})` : value;
          defaults.push(`fn ${fn}() -> ${returnType} { ${expression} }`);
          defaultAttribute = `default = "${fn}"`;
        }
        if (unixTimestamp) {
          const second = "jiff::fmt::serde::timestamp::second";
          if (property.optional && nullable) {
            hasOptionalNullableUnixTimestamp = true;
            fields.push(
              `    #[serde(${defaultAttribute}, with = "optional_nullable_unix_timestamp", skip_serializing_if = "Option::is_none")]`,
            );
          } else if (property.optional) {
            hasOptionalUnixTimestamp = true;
            fields.push(
              `    #[serde(${defaultAttribute}, deserialize_with = "deserialize_optional_unix_timestamp", serialize_with = "${second}::optional::serialize", skip_serializing_if = "Option::is_none")]`,
            );
          } else {
            fields.push(`    #[serde(with = "${second}::${nullable ? "optional" : "required"}")]`);
          }
        } else if (checks.length || patterns.length) {
          const key = JSON.stringify([type, property.optional, checks, patterns]);
          if (!validations.has(key)) {
            const taken = new Set([...validations.values()].map(({ name }) => name));
            // Prefer a short name. When another type already took it, keep more of the type name, then
            // add a hash of the full type, and only then a numeric suffix.
            const candidates = [3, 6].map((words) =>
              payloadBoundsName(scalar, property.optional, nullable, checks, patterns, words),
            );
            const name =
              candidates.find((candidate) => candidate && !taken.has(candidate)) ??
              uniqueName(
                candidates.at(-1)
                  ? `${candidates.at(-1)}_${createHash("sha256").update(scalar).digest("hex").slice(0, 6)}`
                  : `payload_bounds_${validations.size + 1}`,
                taken,
              );
            validations.set(key, {
              name,
              lines: renderPayloadBounds(name, type, scalar, property.optional, nullable, checks, patterns),
            });
          }
          const { name } = validations.get(key);
          const skip = property.optional ? ', skip_serializing_if = "Option::is_none"' : "";
          fields.push(`    #[serde(with = "${name}"${defaultAttribute ? `, ${defaultAttribute}` : ""}${skip})]`);
        } else if (type === dateTime && property.optional) {
          fields.push(`    #[serde(${defaultAttribute}, skip_serializing_if = "Option::is_none")]`);
        } else if (property.optional) {
          hasOptionalFields = true;
          fields.push(
            `    #[serde(${defaultAttribute}, deserialize_with = "deserialize_optional", skip_serializing_if = "Option::is_none")]`,
          );
        } else if (type.startsWith("Option<")) {
          fields.push('    #[serde(deserialize_with = "serde::Deserialize::deserialize")]');
        }
        if (!property.optional && defaultAttribute && !checks.length && !patterns.length) {
          fields.push(`    #[serde(${defaultAttribute})]`);
        }
        const fieldType = property.optional ? `Option<${type}>` : type;
        fieldTypes.push(fieldType);
        fields.push(`    pub ${field}: ${fieldType},`);
      }
      if (model.indexer) {
        if (!isRecordModelType(model)) {
          unsupported(model, `Payload model "${name}" uses an unsupported indexer.`);
        } else {
          const item = renderType(model.indexer.value, model, name + "AdditionalValue", true);
          let field = "additional_properties";
          while (fieldNames.has(field)) field += "_";
          if (item) {
            const fieldType = `std::collections::BTreeMap<String, ${item}>`;
            fieldTypes.push(fieldType);
            fields.push("    #[serde(flatten)]", `    pub ${field}: ${fieldType},`);
          }
        }
      }
      layout.struct(name, fieldTypes);
      // Serde cannot deny unknown fields beside a flattened map, and an indexer already accepts them.
      const strict = denyUnknownFields && !model.indexer ? ["#[serde(deny_unknown_fields)]"] : [];
      declaration = [
        ...rustDocs(program, model, ""),
        payloadDerives,
        ...strict,
        `pub struct ${name} {`,
        ...fields,
        "}",
      ];
    }

    rendering.delete(model);
    if (!declaration) return undefined;
    declarations.set(model, { name, declaration });
    return name;
  }

  for (const [name, model] of payloadModels) {
    if (model.kind === "Model") renderModel(model, name);
    else renderUnion(model, model, name);
  }
  if (!declarations.size) return [];

  const contents = [...declarations.values()].flatMap(({ declaration }) => ["", ...declaration]);
  if (hasOptionalFields) {
    contents.push(
      "",
      "fn deserialize_optional<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>",
      "where",
      "    D: serde::Deserializer<'de>,",
      "    T: serde::Deserialize<'de>,",
      "{",
      "    T::deserialize(deserializer).map(Some)",
      "}",
    );
  }
  if (hasOptionalUnixTimestamp) contents.push("", ...helpers.optionalUnixTimestamp.trim().split("\n"));
  if (hasOptionalNullableUnixTimestamp) contents.push("", ...helpers.optionalNullableUnixTimestamp.trim().split("\n"));
  return [
    ...contents,
    ...[...validations.values()].flatMap(({ lines }) => lines),
    ...literals,
    ...defaults.flatMap((line) => ["", line]),
  ];
}

/**
 * Renders an enum of integer literals that is (de)serialized through its integer value.
 *
 * @returns {string[]} Lines of Rust.
 */
function renderNumericEnum(name, values, type = "i64") {
  const members = values.map((value) => [literalVariant(value), value]);
  return [
    "#[derive(Clone, Copy, Debug, serde::Deserialize, serde::Serialize)]",
    `#[serde(try_from = "${type}", into = "${type}")]`,
    `pub enum ${name} { ${members.map(([variant]) => variant).join(", ")} }`,
    `impl TryFrom<${type}> for ${name} {`,
    "    type Error = &'static str;",
    `    fn try_from(value: ${type}) -> Result<Self, Self::Error> {`,
    "        match value {",
    ...members.map(([variant, value]) => `            ${value} => Ok(Self::${variant}),`),
    '            _ => Err("invalid numeric enum value"),',
    "        }",
    "    }",
    "}",
    `impl From<${name}> for ${type} {`,
    `    fn from(value: ${name}) -> Self {`,
    "        match value {",
    ...members.map(([variant, value]) => `            ${name}::${variant} => ${value},`),
    "        }",
    "    }",
    "}",
  ];
}

/**
 * Chooses the deserializer for an exclusive `@oneOf` union: dispatch on the discriminator tag
 * when there is one, and otherwise try every variant.
 *
 * @returns {string[]} Lines of Rust.
 */
function renderExclusiveDeserializer(name, members, discriminator) {
  return discriminator
    ? renderDiscriminatedDeserializer(name, members, discriminator)
    : renderOneOfDeserializer(name, members);
}

/**
 * Renders a deserializer that dispatches on a string discriminator instead of trying every
 * variant, so errors name the bad tag and the chosen variant reports its own validation failure.
 *
 * @returns {string[]} Lines of Rust.
 */
function renderDiscriminatedDeserializer(name, members, { property, tags }) {
  return [
    "",
    `impl<'de> serde::Deserialize<'de> for ${name} {`,
    "    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {",
    "        let input = serde_json::Value::deserialize(deserializer)?;",
    `        match input.get(${quote(property)}).and_then(serde_json::Value::as_str) {`,
    ...members.flatMap(([variant, type], index) => [
      `            Some(${tags[index].map(quote).join(" | ")}) => {`,
      `                <${type} as serde::Deserialize>::deserialize(&input).map(Self::${variant}).map_err(serde::de::Error::custom)`,
      "            }",
    ]),
    `            Some(other) => Err(serde::de::Error::custom(format!("unknown value {other:?} for discriminator ${property}"))),`,
    `            None => Err(serde::de::Error::custom(${quote(`missing string discriminator ${property}`)})),`,
    "        }",
    "    }",
    "}",
  ];
}

/**
 * Renders a deserializer that tries every variant and requires exactly one match, rejecting
 * values that match none or several.
 *
 * @returns {string[]} Lines of Rust.
 */
function renderOneOfDeserializer(name, members) {
  return [
    "",
    `impl<'de> serde::Deserialize<'de> for ${name} {`,
    "    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {",
    "        let input = serde_json::Value::deserialize(deserializer)?;",
    "        let mut matched = None;",
    ...members.flatMap(([variant, type]) => [
      `        if let Ok(value) = <${type} as serde::Deserialize>::deserialize(&input) {`,
      '            if matched.is_some() { return Err(serde::de::Error::custom("value matches multiple oneOf variants")); }',
      `            matched = Some(Self::${variant}(value));`,
      "        }",
    ]),
    '        matched.ok_or_else(|| serde::de::Error::custom("value matches no oneOf variant"))',
    "    }",
    "}",
  ];
}
