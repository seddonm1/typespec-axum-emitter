// Regenerates the Rust bindings for every example from its TypeSpec contract.
import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const cli = join(root, "node_modules/@typespec/compiler/cmd/tsp.js");
const examples = join(root, "examples");
// Format with stable rustfmt, as CI does, whatever the default toolchain is.
const env = { ...process.env, RUSTUP_TOOLCHAIN: process.env.RUSTUP_TOOLCHAIN ?? "stable" };

for (const name of readdirSync(examples).sort()) {
  const dir = join(examples, name);
  const entry = join(dir, "typespec", `${name}.tsp`);
  console.log(`Regenerating ${name}`);
  const result = spawnSync(process.execPath, [cli, "compile", entry, "--config", join(dir, "tspconfig.yaml")], {
    cwd: root,
    env,
    stdio: "inherit",
  });
  if (result.status !== 0) process.exit(result.status ?? 1);
}
