import { spawnSync } from "node:child_process";
import { copyFile, cp, mkdir, mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { compile, NodeHost, resolveCompilerOptions } from "@typespec/compiler";

const root = fileURLToPath(new URL("../", import.meta.url));
const args = process.argv.slice(2);
const requireAll = args.includes("--require-all");
const directories = args.filter((arg) => arg !== "--require-all");
if (directories.length > 1 || directories.some((arg) => arg.startsWith("-"))) {
  throw new Error("Usage: npm run test:upstream -- [--require-all] [fixture-directory]");
}
const suite = resolve(directories[0] ?? join(root, "clone/typespec/packages/http-specs/specs"));
const workRoot = join(root, "node_modules/.cache/axum-emitter");
await mkdir(workRoot, { recursive: true });
const project = await mkdtemp(join(workRoot, "upstream-"));

try {
  const specs = join(project, "specs");
  await cp(suite, specs, { recursive: true });
  const entries = await readdir(specs, { recursive: true, withFileTypes: true });
  const fixtures = entries
    .filter((entry) => entry.isFile() && entry.name === "main.tsp")
    .map((entry) => join(entry.parentPath, entry.name))
    .sort();
  if (!fixtures.length) throw new Error(`No main.tsp fixtures found in ${suite}`);

  await mkdir(join(project, "tests"));
  const example = join(root, "examples/openai");
  await Promise.all(["Cargo.toml", "Cargo.lock"].map((name) => copyFile(join(example, name), join(project, name))));

  let generated = 0;
  let unsupported = 0;
  let failures = 0;
  for (const fixture of fixtures) {
    const name = relative(specs, fixture);
    const testName = `fixture_${String(generated + 1).padStart(3, "0")}`;
    const rustPath = `generated/${testName}/axum`;
    try {
      const [config, configDiagnostics] = await resolveCompilerOptions(NodeHost, {
        cwd: project,
        entrypoint: fixture,
      });
      const program = await compile(NodeHost, fixture, {
        ...config,
        emit: [join(root, "axum-emitter.mjs")],
        outputDir: join(project, "generated", testName),
        options: { axum: { stub: true } },
      });
      const errors = [...configDiagnostics, ...program.diagnostics].filter(
        (diagnostic) => diagnostic.severity === "error",
      );
      if (errors.length) {
        const rejected = errors.every((diagnostic) => diagnostic.code === "axum/unsupported");
        if (rejected) unsupported++;
        else failures++;
        console.log(`${rejected ? "Unsupported" : "TypeSpec failure"}  ${name}`);
        for (const message of new Set(errors.map(({ code, message }) => `${code}: ${message}`))) {
          console.log(`  ${message}`);
        }
        continue;
      }

      const files = await readdir(join(project, rustPath));
      const api = files.find((file) => file.endsWith("_api.rs"));
      if (!api) throw new Error("Missing generated API module.");
      await writeFile(
        join(project, "tests", `${testName}.rs`),
        ["#[allow(dead_code)]", `#[path = "../${rustPath}/${api}"]`, "mod generated;", ""].join("\n"),
      );
      generated++;
      console.log(`Generated  ${name} → ${testName}`);
    } catch (error) {
      failures++;
      console.error(`Fixture failure  ${name}: ${error.message}`);
    }
  }

  let rustPassed = false;
  if (generated) {
    const rust = spawnSync("cargo", ["test", "--locked", "--tests", "--no-fail-fast"], {
      cwd: project,
      env: { ...process.env, CARGO_TARGET_DIR: join(workRoot, "cargo") },
      stdio: "inherit",
    });
    if (rust.error) throw rust.error;
    rustPassed = rust.status === 0;
  }
  console.log(
    `\n${fixtures.length} fixtures: ${generated} generated, ${unsupported} unsupported, ${failures} fixture failures.`,
  );
  if (generated) console.log(`Rust compile and router tests: ${rustPassed ? "passed" : "failed"}.`);
  if (requireAll && unsupported) console.error("Full coverage check failed: unsupported fixtures remain.");
  if (!rustPassed || failures || (requireAll && unsupported)) process.exitCode = 1;
} finally {
  await rm(project, { recursive: true, force: true });
}
