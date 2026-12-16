import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { access, mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const output = join(root, "node_modules/.cache/axum-emitter");
const cli = join(root, "node_modules/@typespec/compiler/cmd/tsp.js");
const emitter = join(root, "axum-emitter.mjs");

async function createTestProject(context) {
  await mkdir(output, { recursive: true });
  const project = await mkdtemp(join(output, "emitter-test-"));
  context.after(() => rm(project, { recursive: true, force: true }));
  await writeFile(join(project, "tspconfig.yaml"), "{}\n");
  return project;
}

function compile(spec, project) {
  const result = spawnSync(
    process.execPath,
    [cli, "compile", spec, "--config", join(project, "tspconfig.yaml"), "--emit", emitter, "--output-dir", project],
    { encoding: "utf8" },
  );
  if (result.error) throw result.error;
  return { status: result.status, log: result.stdout + result.stderr };
}

test("generates typed requests and responses without emitter options", async (context) => {
  const project = await createTestProject(context);
  const spec = join(project, "main.tsp");
  await writeFile(
    spec,
    `
    import "@typespec/http";
    using Http;
    /** Produces greetings and tracks pending jobs. */
    @service namespace Greetings;
    model Recipient {
      /** Displayed in the greeting. */
      @summary("Recipient name.")
      name: string;
    }
    model Greeting { recipient: Recipient; }
    model Reply { message: string; }
    @post @route("/greet")
    op greet(@body greeting: Greeting): Reply;
    @get @route("/poll")
    op poll(
      /** Identifies the polling request. */
      @header("x-request-id") requestId?: string,
    ): Reply | {
      @statusCode status: 202;
      /** Identifies the pending job. */
      @header("x-job-id") jobId: string;
    };
  `,
  );

  const { status, log } = compile(spec, project);
  assert.equal(status, 0, log);
  const rust = await readFile(join(project, "axum/greetings_api.rs"), "utf8");
  assert.match(rust, /\/\/! Produces greetings and tracks pending jobs\.\n\nuse axum::extract::State;/);
  assert.match(rust, /greeting: types::Greet,/);
  assert.match(rust, /pub struct Greet\(pub Greeting\)/);
  assert.match(rust, /pub struct Greeting\s*\{\s*pub recipient: Recipient,/);
  assert.match(rust, /\/\/\/ Recipient name\.\s*\/\/\/\s*\/\/\/ Displayed in the greeting\.\s*pub name: String,/);
  assert.match(rust, /pub struct Reply\s*\{\s*pub message: String,/);
  assert.match(rust, /Future<Output = Result<types::Reply, StatusCode>>/);
  assert.match(
    rust,
    /pub struct PollHeaders\s*\{\s*\/\/\/ Identifies the polling request\.\s*pub x_request_id: Option<String>,/,
  );
  assert.match(rust, /pub enum PollResponse\s*\{\s*Status200Json\s*\{\s*body: Reply,?\s*\},/);
  assert.match(rust, /Status202\s*\{\s*\/\/\/ Identifies the pending job\.\s*x_job_id: String,/);
});

test("a request extractor keeps a distinct name from its payload model", async (context) => {
  const project = await createTestProject(context);
  const spec = join(project, "main.tsp");
  await writeFile(
    spec,
    `
    import "@typespec/http";
    using Http;
    @service namespace ConflictingBody;
    model Submit { text: string; }
    @post @route("/submit")
    op submit(@body body: Submit): NoContentResponse;
  `,
  );
  const { status, log } = compile(spec, project);
  assert.equal(status, 0, log);
  const rust = await readFile(join(project, "axum/conflicting_body_api.rs"), "utf8");
  assert.match(rust, /body: types::SubmitRequestBody,/);
  assert.match(rust, /pub struct SubmitRequestBody\(pub Submit\)/);
  assert.match(rust, /pub struct Submit\s*\{\s*pub text: String,/);
});

test("generates Bearer authentication and a named Axum path for multiple captures", async (context) => {
  const project = await createTestProject(context);
  const spec = join(project, "main.tsp");
  await writeFile(
    spec,
    `
    import "@typespec/http";
    using Http;
    @service @useAuth(BearerAuth) namespace Files;
    @get @route("/projects/{projectId}/files/{file_id}")
    op getFile(@path file_id: int32, @path projectId: string): OkResponse;
  `,
  );

  const { status, log } = compile(spec, project);
  assert.equal(status, 0, log);
  const rust = await readFile(join(project, "axum/files_api.rs"), "utf8");
  assert.match(rust, /source: types::CredentialSource::Bearer,/);
  assert.match(rust, /path: axum::extract::Path<types::GetFilePath>/);
  assert.match(rust, /pub file_id: i32,/);
  assert.match(rust, /#\[serde\(rename = "projectId"\)\]\s*pub project_id: String,/);
});

test("generates Basic authentication and query API keys", async (context) => {
  const project = await createTestProject(context);
  const spec = join(project, "main.tsp");
  await writeFile(
    spec,
    `
    import "@typespec/http";
    using Http;
    @service namespace Credentials;
    model QueryKey is ApiKeyAuth<ApiKeyLocation.query, "key">;
    @useAuth(BasicAuth | BearerAuth | QueryKey)
    @get @route("/private") op privateRoute(): OkResponse;
  `,
  );

  const { status, log } = compile(spec, project);
  assert.equal(status, 0, log);
  const rust = await readFile(join(project, "axum/credentials_api.rs"), "utf8");
  assert.match(rust, /source: types::CredentialSource::Basic,/);
  assert.match(rust, /source: types::CredentialSource::QueryApiKey\("key"\),/);
  assert.match(rust, /Basic\s*\{\s*username: String,\s*password: String,?\s*\}/);
  assert.match(rust, /Basic realm="API", charset="UTF-8"/);
});

test("reuses anonymous payload types and applies optional query defaults", async (context) => {
  const project = await createTestProject(context);
  const spec = join(project, "main.tsp");
  await writeFile(
    spec,
    `
    import "@typespec/http";
    using Http;
    @service namespace Shared;
    alias Payload = { value: string } | { count: int32 };
    /**
     * \`\`\`
     * echo example
     * \`\`\`
     */
    @get @route("/a")
    op first(@query limit?: int64 = 30, @query sort?: "+1" | "-1" = "+1"): Body<Payload>;
    @get @route("/b")
    op second(): Body<Payload>;
  `,
  );

  const { status, log } = compile(spec, project);
  assert.equal(status, 0, log);
  const rust = await readFile(join(project, "axum/shared_api.rs"), "utf8");
  assert.match(rust, /\/\/\/ ```text\s*\/\/\/ echo example\s*\/\/\/ ```/);
  assert.match(rust, /fn default_first_limit\(\) -> Option<i64>\s*\{\s*Some\(30\)/);
  assert.match(rust, /fn default_first_sort\(\) -> Option<FirstSort>\s*\{\s*Some\(FirstSort::Plus1\)/);
  assert.match(rust, /pub type FirstBody = (\w+);[\s\S]+pub type SecondBody = \1;/);
});

test("boxes large enum fields and preserves Markdown list continuations", async (context) => {
  const project = await createTestProject(context);
  const spec = join(project, "main.tsp");
  const fields = Array.from({ length: 12 }, (_, index) => `field${index}: string;`).join("\n");
  await writeFile(
    spec,
    `
    import "@typespec/http";
    import "@typespec/openapi3";
    using Http;
    using OpenAPI;
    @service namespace BoxedPayloads;
    model Wide { ${fields} }
    @oneOf union Choice { wide: Wide, text: string }
    /**
     * - First line
     * continues here.
     */
    @get @route("/choice") op choice(): { @header contentType: "application/json"; @body body: Choice; };
    @post @route("/wide") op createWide(): { @statusCode status: 201; @body body: Wide; } | NotFoundResponse;
  `,
  );

  const { status, log } = compile(spec, project);
  assert.equal(status, 0, log);
  const rust = await readFile(join(project, "axum/boxed_payloads_api.rs"), "utf8");
  assert.match(rust, /\/\/\/ - First line\s*\/\/\/   continues here\./);
  assert.match(rust, /pub enum Choice\s*\{\s*Wide\(Box<Wide>\),\s*Text\(String\),/);
  assert.match(rust, /<Box<Wide> as serde::Deserialize>::deserialize\(&input\)/);
  assert.match(rust, /pub enum CreateWideResponse\s*\{\s*Status201Json\s*\{\s*body: Box<Wide>,?\s*\},/);
});

for (const [name, operation, diagnostic] of [
  [
    "typed request header",
    '@route("/bad") @get op bad(@header token: int32): RecordValue;',
    'Unsupported request header "token"',
  ],
  [
    "digest authentication",
    `
    model DigestAuth { type: AuthType.http; scheme: "Digest"; }
    @useAuth(DigestAuth) @route("/private") @get op privateRoute(): RecordValue;
  `,
    "Unsupported authentication scheme",
  ],
  [
    "query array",
    '@route("/bad") @get op bad(@query values: int32[]): RecordValue;',
    'Unsupported query parameter "values"',
  ],
  ["response status", '@route("/bad") @get op bad(): { @statusCode status: 103; };', 'Unsupported status "103"'],
  [
    "HEAD with a response body",
    '@route("/bad") @head op bad(): RecordValue;',
    "HEAD responses with a body are unsupported.",
  ],
  [
    "colliding path parameters",
    '@route("/bad/{firstId}/{first_id}") op bad(@path firstId: string, @path first_id: string): NoContentResponse;',
    "Path parameter names collide in Rust.",
  ],
  [
    "reserved path expansion",
    '@route("/template/{+param}") op template(param: string): void;',
    'Unsupported serialization style for path parameter "param"',
  ],
  [
    "query literal with a reserved Rust variant",
    '@route("/constant") @post op constant(@query queryParam: "self"): void;',
    'Unsupported string literals for query parameter "queryParam"',
  ],
  [
    "colliding JSON model names",
    `
    namespace A { model Item { text: string; } }
    namespace B { model Item { number: int32; } }
    @get @route("/a") op a(): A.Item;
    @get @route("/b") op b(): B.Item;
  `,
    'Distinct payload models resolve to the same Rust name "Item".',
  ],
  [
    "model field encoding",
    `
    model Choice { @encode("base64") value: bytes; }
    @get @route("/choice") op choice(): Choice;
  `,
    "Payload property encodings are unsupported by model generation.",
  ],
]) {
  test(`rejects unsupported ${name} without emitting a partial module`, async (context) => {
    const project = await createTestProject(context);
    const spec = join(project, "main.tsp");
    await writeFile(
      spec,
      `
      import "@typespec/http";
      using Http;
      @service namespace TestService;
      model RecordValue { value: string; }
      @route("/ok") @get op good(): RecordValue;
      ${operation}
    `,
    );

    const { status, log } = compile(spec, project);
    assert.equal(status, 1, log);
    assert.ok(log.includes("axum/unsupported") && log.includes(diagnostic), log);
    await assert.rejects(access(join(project, "axum/test_service_api.rs")), { code: "ENOENT" });
  });
}

test("rejects unsupported codecs with the affected route", async (context) => {
  const project = await createTestProject(context);
  const spec = join(project, "main.tsp");
  await writeFile(
    spec,
    `
    import "@typespec/http";
    using Http;
    @service namespace TestService;
    @route("/ok") @get op good(): OkResponse;
    @route("/broken") @post op broken(
      @header contentType: "application/custom",
      @body payload: string,
    ): OkResponse;
  `,
  );
  const { status, log } = compile(spec, project);
  assert.equal(status, 1, log);
  assert.match(log, /POST \/broken: Unsupported request media type "application\/custom"/);
  await assert.rejects(access(join(project, "axum/test_service_api.rs")), { code: "ENOENT" });
});

test("service option selects one of several services", async (context) => {
  const project = await createTestProject(context);
  const spec = join(project, "main.tsp");
  await writeFile(
    spec,
    `
    import "@typespec/http";
    using Http;
    @service namespace Upstream {
      model Item { name: string; }
      @get @route("/items") op items(): Item[];
    }
    @service namespace Picked {
      @get @route("/first") op first(): Upstream.Item;
    }
  `,
  );
  const ambiguous = compile(spec, project);
  assert.equal(ambiguous.status, 1, ambiguous.log);
  assert.match(ambiguous.log, /Expected one named @service with HTTP operations/);

  await writeFile(join(project, "tspconfig.yaml"), "options:\n  axum:\n    service: Picked\n");
  const { status, log } = compile(spec, project);
  assert.equal(status, 0, log);
  const rust = await readFile(join(project, "axum/picked_api.rs"), "utf8");
  assert.match(rust, /"\/first"/);
  assert.doesNotMatch(rust, /"\/items"/);
  assert.match(rust, /pub struct Item\b/);

  await writeFile(join(project, "tspconfig.yaml"), "options:\n  axum:\n    service: Missing\n");
  const missing = compile(spec, project);
  assert.equal(missing.status, 1, missing.log);
  assert.match(missing.log, /Expected one @service named Missing with HTTP operations/);
});

test("payload models deny unknown fields by default unless disabled", async (context) => {
  const project = await createTestProject(context);
  const spec = join(project, "main.tsp");
  await writeFile(
    spec,
    `
    import "@typespec/http";
    using Http;
    @service namespace Strict;
    model Closed { name: string; nested?: Inner; }
    model Inner { size: int32; }
    model Open { name: string; ...Record<string>; }
    @post @route("/closed") op closed(@body body: Closed): Inner;
    @post @route("/open") op open(@body body: Open): Inner;
  `,
  );
  const { status, log } = compile(spec, project);
  assert.equal(status, 0, log);
  const rust = await readFile(join(project, "axum/strict_api.rs"), "utf8");
  for (const name of ["Closed", "Inner"]) {
    assert.match(rust, new RegExp(`#\\[serde\\(deny_unknown_fields\\)\\]\\s*pub struct ${name} \\{`));
  }
  assert.doesNotMatch(rust, /#\[serde\(deny_unknown_fields\)\]\s*pub struct Open \{/);

  await writeFile(join(project, "tspconfig.yaml"), "options:\n  axum:\n    deny-unknown-fields: false\n");
  const open = compile(spec, project);
  assert.equal(open.status, 0, open.log);
  assert.doesNotMatch(await readFile(join(project, "axum/strict_api.rs"), "utf8"), /deny_unknown_fields/);
});

test("stub implementation carries over operation docs and header notes", async (context) => {
  const project = await createTestProject(context);
  const spec = join(project, "main.tsp");
  await writeFile(
    spec,
    `
    import "@typespec/http";
    using Http;
    @service namespace Docs;
    model Item { name: string; }
    @doc("Fetches one item by its name.")
    @get @route("/items") op fetch(@header("x-trace") trace: string): Item;
  `,
  );
  await writeFile(join(project, "tspconfig.yaml"), "options:\n  axum:\n    stub: true\n");
  const { status, log } = compile(spec, project);
  assert.equal(status, 0, log);
  const rust = await readFile(join(project, "axum/docs_api.rs"), "utf8");
  const [, stub] = rust.split("mod compile_test");
  assert.match(
    stub,
    /\/\/\/ Fetches one item by its name\.\s*\/\/\/ Request header: `x-trace` \(required\)\.\s*async fn fetch\(/,
  );
  assert.match(rust.split("mod compile_test")[0], /\/\/\/ Fetches one item by its name\./);
});

// Golden output: every test/golden/*.tsp must emit exactly its checked-in .rs file.
// Run with UPDATE_GOLDEN=1 to rewrite the expected files.
const golden = join(root, "test/golden");
for (const file of (await readdir(golden)).filter((name) => name.endsWith(".tsp")).sort()) {
  test(`golden output for ${file}`, async (context) => {
    const project = await createTestProject(context);
    const spec = join(project, file);
    await writeFile(spec, await readFile(join(golden, file), "utf8"));
    const { status, log } = compile(spec, project);
    assert.equal(status, 0, log);
    const [generated] = (await readdir(join(project, "axum"))).filter((name) => name.endsWith(".rs"));
    const rust = await readFile(join(project, "axum", generated), "utf8");
    const expected = join(golden, file.replace(/\.tsp$/, ".rs"));
    if (process.env.UPDATE_GOLDEN) await writeFile(expected, rust);
    assert.equal(rust, await readFile(expected, "utf8"), "Run UPDATE_GOLDEN=1 npm test to accept the new output.");
  });
}
