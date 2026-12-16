import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { compile, NodeHost } from "@typespec/compiler";
import { getAllHttpServices } from "@typespec/http";
import { convertOpenAPI3Document } from "@typespec/openapi3";
import { parse } from "yaml";

const root = fileURLToPath(new URL("../", import.meta.url));
const cache = join(root, "node_modules/.cache/axum-emitter");
const emitter = join(root, "axum-emitter.mjs");
const verbs = new Set(["get", "put", "post", "delete", "options", "head", "patch", "trace"]);
const dependencies = {
  axum: '"0.8.9"',
  base64: '"0.23"',
  bigdecimal: '"0.4"',
  form_urlencoded: '"1.2.3"',
  "futures-util": '"0.3"',
  jiff: '{ version = "1.1.1", default-features = false, features = ["serde", "std"] }',
  mime: '"0.3.18"',
  "quick-xml": '{ version = "0.39", features = ["serialize"] }',
  regex: '"1"',
  serde: '{ version = "1.0.230", features = ["derive"] }',
  serde_html_form: '"0.4.2"',
  serde_json: '{ version = "1.0.157", features = ["arbitrary_precision"] }',
  url: '{ version = "2.5.9", features = ["serde"] }',
};

const inputs = process.argv.slice(2);
if (!inputs.length) throw new Error("Usage: npm run test:openapi -- spec1.yaml spec2.json spec3.tsp ...");
await mkdir(cache, { recursive: true });

function routeKey(method, path) {
  return `${method} ${path.replace(/\{[^{}]+\}/g, "{}")}`;
}

function openApiRoutes(document) {
  if (!/^3\./.test(document?.openapi)) throw new Error("Expected an OpenAPI 3 document.");
  if (Object.keys(document.webhooks ?? {}).length) throw new Error("Webhooks cannot be audited as Axum routes.");
  const routes = new Set();
  for (const [path, item] of Object.entries(document.paths ?? {})) {
    if (item.$ref) throw new Error(`Bundle the Path Item reference at ${path} before checking route coverage.`);
    for (const method of Object.keys(item).filter((method) => verbs.has(method))) {
      const key = routeKey(method, path);
      if (routes.has(key)) throw new Error(`Duplicate HTTP route shape: ${key}`);
      routes.add(key);
    }
  }
  if (!routes.size) throw new Error("Expected at least one HTTP operation.");
  return routes;
}

function typeSpecRoutes(program) {
  const [services] = getAllHttpServices(program);
  return new Set(
    services.flatMap(({ operations }) =>
      operations.flatMap(({ verb, path, uriTemplate }) => {
        const candidate = uriTemplate.replace(/\{\?[^{}]+\}$/, "");
        const trailing = /\{\/([^{}]+)\}$/.exec(candidate);
        if (!trailing) return [routeKey(verb, path)];
        const base = candidate.slice(0, trailing.index);
        return [routeKey(verb, base || "/"), routeKey(verb, `${base}/{${trailing[1]}}`)];
      }),
    ),
  );
}

function rustRoutes(rust) {
  const router = rust.split("\n}\n", 1)[0].replace(/^\s*\/\/.*$/gm, "");
  const routes = [...router.matchAll(/\.route\(\s*"([^"]+)"\s*,/g)];
  const methods = new Set();
  for (const [index, route] of routes.entries()) {
    const block = router.slice(route.index, routes[index + 1]?.index);
    const handlers = [...block.matchAll(/\.(get|put|post|delete|options|head|patch|trace)\(/g)];
    for (const [index, handler] of handlers.entries()) {
      const [, verb] = handler;
      const code = block.slice(handler.index, handlers[index + 1]?.index);
      const selectors = [...code.matchAll(/name\s*==\s*"([^"]+)"\s*&&\s*value\s*==\s*"([^"]+)"/g)];
      for (const [, name, value] of selectors) methods.add(routeKey(verb, `${route[1]}?${name}=${value}`));
      if (!selectors.length || !code.includes("StatusCode::NOT_FOUND")) methods.add(routeKey(verb, route[1]));
    }
  }
  return methods;
}

let passed = 0;
for (const input of inputs) {
  const project = await mkdtemp(join(cache, "openapi-"));
  let stage = "OpenAPI import";
  try {
    let expected;
    let spec = resolve(input);
    if (extname(input) !== ".tsp") {
      const source = await readFile(input, "utf8");
      const document = source.trimStart().startsWith("{") ? JSON.parse(source) : parse(source);
      expected = openApiRoutes(document);
      const typeSpec = await convertOpenAPI3Document(document, { namespace: "OpenApi", disableExternalRefs: true });
      spec = join(project, "main.tsp");
      await writeFile(spec, typeSpec);
    }
    console.log(`\n${input}${expected ? ` (${expected.size} operations)` : ""}`);
    stage = "TypeSpec compilation";
    const program = await compile(NodeHost, spec, {
      emit: [emitter],
      outputDir: project,
      options: { axum: { stub: true } },
    });
    const errors = program.diagnostics.filter(({ severity }) => severity === "error");
    if (errors.length) {
      if (errors.every(({ code }) => code.startsWith("axum/"))) stage = "Axum emission";
      const sample = [...new Set(errors.map(({ code, message }) => `${code}: ${message}`))].slice(0, 8);
      throw new Error(`${errors.length} diagnostics\n  ${sample.join("\n  ")}`);
    }
    stage = "Route coverage";
    expected ??= typeSpecRoutes(program);
    const generated = join(project, "axum");
    const files = await readdir(generated);
    const [api] = files.filter((name) => name.endsWith("_api.rs"));
    if (!api) throw new Error("Missing generated API module.");
    const rust = await readFile(join(generated, api), "utf8");
    const actual = rustRoutes(rust);
    const missing = [...expected].filter((route) => !actual.has(route));
    const extra = [...actual].filter((route) => !expected.has(route));
    if (missing.length || extra.length)
      throw new Error(`Missing ${missing.join(", ") || "none"}. Extra ${extra.join(", ") || "none"}.`);

    stage = "Rust compile and router test";
    await mkdir(join(project, "src"));
    await writeFile(join(project, "src/main.rs"), "pub mod generated;\n\nfn main() {}\n");
    // A hand-written `<name>.runtime.rs` beside a TypeSpec input adds runtime tests to the module.
    const runtimePath = input.endsWith(".tsp") ? input.replace(/\.tsp$/, ".runtime.rs") : undefined;
    const runtime = runtimePath && (await readFile(runtimePath, "utf8").catch(() => undefined));
    await writeFile(join(project, "src/generated.rs"), runtime ? `${rust}\n${runtime}` : rust);
    await writeFile(
      join(project, "Cargo.toml"),
      [
        "[package]",
        'name = "openapi-compile-test"',
        'version = "0.0.0"',
        'edition = "2024"',
        "[dependencies]",
        ...Object.entries(dependencies)
          .filter(([name]) => rust.includes(`${name.replaceAll("-", "_")}::`) || (runtime && name === "serde_json"))
          .map(([name, version]) =>
            name === "axum" && rust.includes("axum::extract::Multipart")
              ? `axum = { version = ${version}, features = ["multipart"] }`
              : `${name} = ${version}`,
          ),
        ...(runtime
          ? [
              "[dev-dependencies]",
              'tokio = { version = "1", features = ["macros", "rt"] }',
              'tower = { version = "0.5", features = ["util"] }',
            ]
          : []),
        "",
      ].join("\n"),
    );
    const result = spawnSync("cargo", ["test", "--quiet"], {
      cwd: project,
      env: { ...process.env, CARGO_TARGET_DIR: join(cache, "cargo") },
      stdio: "inherit",
    });
    if (result.error) throw result.error;
    if (result.status !== 0) throw new Error(`Cargo exited with status ${result.status}.`);
    passed++;
    console.log(`Passed all ${actual.size} operations.`);
  } catch (error) {
    console.error(`Failed ${input} during ${stage}. ${error.message}`);
  } finally {
    await rm(project, { recursive: true, force: true });
  }
}
console.log(`\n${passed}/${inputs.length} complete specs passed.`);
if (passed !== inputs.length) process.exitCode = 1;
