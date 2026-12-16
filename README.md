# TypeSpec Axum emitter

[axum-emitter.mjs](axum-emitter.mjs) generates Rust server bindings from a TypeSpec
HTTP service. It emits an Axum router, a trait with a required handler for each
operation, and the Rust models used by the API. Your app implements the trait
and owns its state, business logic, and server startup.

## Generate bindings

Install the npm dependencies and have `rustfmt` on your PATH. Save this example
as `main.tsp` in the repository root, or substitute your own TypeSpec entry point.

```typespec
import "@typespec/http";
using Http;

@service
namespace Hello;

model Greeting {
  message: string;
}

@get
@route("/hello")
op greet(): Greeting;
```

```sh
npm ci
npx tsp compile main.tsp \
  --emit "$PWD/axum-emitter.mjs" \
  --option "axum.emitter-output-dir=$PWD/src"
```

This writes `src/hello_api.rs`. Declare it with `mod hello_api;` in
`src/main.rs` or `src/lib.rs`. Implement `HelloApi` and build the router with
`hello_api::router::<YourApi>().with_state(state)`.
The generated router is an ordinary Axum `Router`, so you can nest it or add
middleware with Axum's APIs. The generated payload models live in the `types`
module.

Pass `--option axum.stub=true` to emit a stub implementation with
`unimplemented!()` handlers and a router test for Cargo.

Pass `--option axum.service=Name` when the program has several services, for
example when your contract imports another API's TypeSpec to reuse its models.
The emitter generates only the named service's operations and the models they use.

Payload models reject request fields the contract does not declare: they get
`#[serde(deny_unknown_fields)]`. Models with an indexer (`...Record<T>`) keep
accepting extra properties. Pass `--option axum.deny-unknown-fields=false` to
accept and ignore unknown fields instead.

## Feature support

The table describes what the Axum emitter accepts from TypeSpec. Unsupported
contracts fail generation with an `axum/unsupported` diagnostic. OpenAPI import
has its own limitations. [Importer notes](#typespec-importer)

| Area | Supported | Unsupported examples |
| --- | --- | --- |
| HTTP methods | `GET`, `HEAD`, `POST`, `PUT`, `PATCH`, `DELETE` | Explicit `OPTIONS` and `TRACE` operations, `HEAD` with a body |
| Routes | Static paths, full-segment captures, a single optional trailing capture, and shared routes selected by content type or a literal query value | Partial-segment captures, reserved URI expansions, and overloaded operations |
| Query parameters | Scalars, string enums, repeated array keys, and optional bracketed objects such as `metadata[key]=value` | Non-exploded arrays, required query objects, and custom parameter encodings |
| Headers | String request headers, including literal values and comma-separated lists | Numeric request headers and custom request header encodings |
| Bodies | JSON, XML models, URL-encoded request forms, and supported text and binary media types | URL-encoded responses, XML attributes, XML namespaces, and unwrapped XML lists |
| Multipart | Required request bodies with named parts, including files and repeated parts | Optional multipart bodies, per-part headers, and multipart responses |
| Responses | Explicit status codes from `200` to `599`, default responses, and typed server-sent events | Informational responses, status ranges such as `2XX`, and server-sent event request bodies |
| Payload models | Plain JSON models, arrays, string-keyed maps, literal enums, and `@oneOf` unions. Imported discriminator metadata selects the variant by tag when every variant has a required, distinct string-literal tag field | Model inheritance, native `@discriminator` models and unions, and arbitrary property encodings |
| Model field validation | Numeric `@minValue` and `@maxValue`, including their exclusive forms. String `@minLength` and `@maxLength`, array `@minItems` and `@maxItems`, and supported `@pattern` regexes | Cross-field rules, custom `@format` validators, and regex backreferences |
| Parameter validation | Inclusive min/max on integer query parameters. Numeric bounds, string lengths, and supported regexes on path parameters | Exclusive query bounds and query string length or pattern validation |
| Multipart validation | Required parts and numeric or string length bounds declared on scalar part types | Part pattern and item-count constraints, and variant-specific required fields |
| Authentication | Anonymous operations, HTTP Basic and Bearer, header and query-string API keys, and single-flow OAuth 2.0 | HTTP Digest, cookie API keys, multi-flow OAuth 2.0, OpenID Connect, mutual TLS, and optional authentication on an operation |

Generated model field checks run on both Serde deserialization and
serialization. [PokéAPI validation tests](examples/pokeapi/src/main.rs)

Query-string API keys appear in URLs, so access logs, proxies, and browser
history can capture them. Prefer header API keys, and redact the query string
in any logging middleware you add.

The generated router passes extracted credentials to your authorizer before
decoding the request body. Protected handlers receive the verified context
through Axum's `Extension`.

## Rust dependencies

Add these crates to your Cargo manifest when the generated module uses them.

- **`jiff`** with `serde` backs TypeSpec `plainDate` with `jiff::civil::Date`
  and `utcDateTime` with `jiff::Timestamp`. This preserves the distinction
  between a calendar date and an instant. Timestamps use RFC 3339 strings in
  UTC or integer seconds for fields with the `unixTimestamp` encoding.
- **`quick-xml`** with `serialize` decodes and encodes typed Serde models for
  `application/xml` requests and responses. The generated request extractor
  checks the XML document root against the declared model.
- **`url`** with `serde` maps the TypeSpec `url` scalar to `url::Url`.
  The generated models parse and validate URLs on input and serialize
  them as strings.

Bindings that use `serde_json::Number` rely on Serde JSON's
`arbitrary_precision` feature to preserve decimal precision. Generated pattern
and decimal bounds checks use `regex` and `bigdecimal` where applicable.
Multipart request bodies use Axum's `multipart` feature. Bindings use
`futures-util` for typed server-sent event streams, `base64` for HTTP Basic and
JSON byte fields, and `form_urlencoded` for query-string API keys.

## Examples

### Petstore

Petstore implements all 19 operations in the adapted contract. The app uses
in-memory storage and demo credentials. Rust tests cover pet and image lifecycle,
authorization before body decoding, and form submissions. The example uses JSON,
URL-encoded forms, and binary uploads. XML was left out of the example contract.
[TypeSpec contract](examples/petstore/typespec/petstore.tsp) · [App and tests](examples/petstore/src/main.rs) · [Upstream Petstore contract](https://github.com/swagger-api/swagger-petstore/blob/5cb909fc7780bc708151bce0014939acba8b212a/src/main/resources/openapi.yaml)

Regenerate the bindings from the repository root.

```sh
npx tsp compile examples/petstore/typespec/petstore.tsp \
  --config examples/petstore/tspconfig.yaml
```

Run the standalone Rust project.

```sh
cd examples/petstore
cargo run --locked
```

```sh
curl -H 'api_key: demo-key' http://127.0.0.1:3002/api/v3/store/inventory
```

### PokéAPI

All 102 operations in the pinned OpenAPI 3.1 description import and compile.
The crate builds the router with stub handlers and tests integer bounds,
string lengths, and URL validation. The app has no HTTP listener or Pokémon
data backend. The pinned source includes the upstream integer-bound fix, so
keep it as a regression check on refresh.
[TypeSpec contract](examples/pokeapi/typespec/pokeapi.tsp) · [App and tests](examples/pokeapi/src/main.rs) · [Pinned OpenAPI](https://github.com/PokeAPI/pokeapi/blob/280fe87bf834e40dfc9bd72c7620d416c5bcbff5/openapi.yml) · [Integer bounds issue #1623, resolved](https://github.com/PokeAPI/pokeapi/issues/1623)

### GitHub REST

The repaired import covers all 1,281 operations in the pinned `api.github.com`
description. The server provides a sample response for `GET /zen` and uses
stubs for the remaining handlers. Import repairs handle nullable objects and
overlapping model fields. Some schema-level `readOnly` annotations, array-item
defaults, and a discriminator are retained as `x-github-*` metadata. The
retained discriminator names a sibling field, so its union keeps the
try-each-variant deserializer. The pinned description contains no
machine-readable security schemes, so the generated router has no GitHub auth
checks.
[TypeSpec contract](examples/github/typespec/github.tsp) · [App](examples/github/src/main.rs) · [Pinned OpenAPI](https://github.com/github/rest-api-description/blob/d560905bbf50d79e40d6a006ce2e5834cfd86a31/descriptions/api.github.com/api.github.com.json) · [Missing security schemes issue #237, closed](https://github.com/github/rest-api-description/issues/237)

### OpenAI

The repaired import covers all 388 HTTP operations and their request media
types and bearer requirements. Ten operations have two request formats, giving
398 trait methods. The bindings exercise multipart extraction, typed SSE, and
dispatch for `?beta=true`. The example serves `GET /models` with a demo bearer
token and stubs the remaining handlers. Strict Clippy flagged large generated
enums and indentation in imported docs.
[TypeSpec contract](examples/openai/typespec/openai.tsp) · [App](examples/openai/src/main.rs) · [Pinned OpenAPI](https://github.com/openai/openai-openapi/blob/4f17927eb7dc9208b17cfeacf0a125a649850ebc/openapi.json)

In the generated bindings, 124 discriminated unions dispatch on their tag.
Unknown or missing tags produce a clear error, and the chosen variant reports
its own validation failures. The remaining exclusive unions, which lack a
usable tag field, still try each variant and require exactly one match.

The 31 outbound webhook definitions, selected discriminator mappings, and
some schema defaults are retained as `x-openapi-*` metadata. The multipart
voice-creation request uses a shared field model. Its variant-specific
constraints need separate validation. Full schema parity with the pinned
OpenAPI remains unverified.

Watch the OpenAI spec issues for query strings embedded in path keys and
missing explicit discriminator mappings on Realtime request unions.
[Beta path keys #562](https://github.com/openai/openai-openapi/issues/562) · [Realtime discriminator mappings #566](https://github.com/openai/openai-openapi/issues/566)

### TypeSpec importer

When updating `@typespec/openapi3`, recheck the repaired imports for security
declarations, nullable and composed schemas, defaults, and webhooks. The
converter already splits incompatible request media types into `@sharedRoute`
operations. The local Axum emitter dispatches those handlers by `Content-Type`.
[Converter issues](https://github.com/microsoft/typespec/issues?q=is%3Aissue+is%3Aopen+label%3Aopenapi3%3Aconverter) · [Merged shared-route change #8830](https://github.com/microsoft/typespec/pull/8830) · [Converter release notes](https://github.com/microsoft/typespec/blob/main/packages/openapi3/CHANGELOG.md)

## Tests

Run the route and Rust compile checks for all four example contracts from the
repository root.

```sh
npm run test:openapi -- \
  examples/petstore/typespec/petstore.tsp \
  examples/pokeapi/typespec/pokeapi.tsp \
  examples/github/typespec/github.tsp \
  examples/openai/typespec/openai.tsp
```

- `npm test` checks generator diagnostics and compares the output for each
  `test/golden/*.tsp` fixture with its checked-in `.rs` file. Run
  `UPDATE_GOLDEN=1 npm test` to accept intended changes.
- `npm run test:golden` compiles every golden fixture with warnings denied and
  runs its generated router test. A fixture with a hand-written
  `test/golden/<name>.runtime.rs` also runs those tests, which send real requests through the
  router and check status codes and error messages.
- `npm run regen` regenerates every example. CI fails if the checked-in
  bindings differ from the emitter's output.
- `npm run test:openapi -- spec1.yaml spec2.json spec3.tsp` checks every method
  and path against the generated router and builds the Rust in temporary Cargo
  projects. OpenAPI inputs are imported first. Supply a bundled document when
  the source has external references.
- `npm run test:upstream -- /path/to/typespec/packages/http-specs/specs` runs the
  emitter across a local TypeSpec HTTP fixture checkout and compiles the
  generated Rust. Add `--require-all` to fail if any fixture is unsupported.
- Run `cargo test --locked` in `examples/petstore` to exercise the example's
  router and check changes to its in-memory state.
