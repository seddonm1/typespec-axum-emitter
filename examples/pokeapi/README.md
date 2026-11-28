# PokéAPI compile example

This standalone Rust crate uses all 102 operations in the published PokéAPI
OpenAPI 3.1 contract. The TypeSpec is the complete converter output, and the
stub in `src/main.rs` implements every generated handler with `unimplemented!()`.
`cargo test --locked` compiles the handlers and builds the Axum router.

Regenerate the Rust from the repository root.

```sh
npm ci
npx tsp compile examples/pokeapi/typespec/pokeapi.tsp --config examples/pokeapi/tspconfig.yaml
```

To check the full import and route coverage again, download the pinned source
and run the OpenAPI test runner.

```sh
curl -fL https://raw.githubusercontent.com/PokeAPI/pokeapi/de6760be38b60a3024f1d9054330ff265f0dc619/openapi.yml -o /tmp/pokeapi-openapi.yml
npm run test:openapi -- /tmp/pokeapi-openapi.yml
```

Source and attribution are from the upstream project. [Pinned OpenAPI contract](https://github.com/PokeAPI/pokeapi/blob/de6760be38b60a3024f1d9054330ff265f0dc619/openapi.yml) · [License](LICENSE.md)
