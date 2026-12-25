// Build hoshi2star-cli with its page: the only command to type (plan WB, WB-2).
//
//   pnpm cli:build              debug build, quicker to compile
//   pnpm cli:build --release    optimised build, as cli.yml does
//
// Everything runs at the lowest priority and Cargo with two jobs, so that the
// computer stays usable. CARGO_BUILD_JOBS changes the number of jobs.
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

/** Whether `command` exists here: neither on Windows, `ionice` only on Linux. */
function exists(command, args) {
  return spawnSync(command, args, { stdio: "ignore" }).status === 0;
}

const quietly = [];
if (exists("nice", ["-n", "19", "true"])) quietly.push("nice", "-n", "19");
if (exists("ionice", ["-c", "3", "true"])) quietly.push("ionice", "-c", "3");

function run(step, command, args) {
  console.log(`\n→ ${step}`);
  const [program, ...rest] = [...quietly, command, ...args];
  const { status, error } = spawnSync(program, rest, {
    cwd: root,
    stdio: "inherit",
    env: { CARGO_BUILD_JOBS: "2", ...process.env },
  });
  if (error) console.error(`${command}: ${error.message}`);
  if (status !== 0) process.exit(status || 1);
}

// Vite is started by Node itself: no `.cmd` file to look for on Windows.
const require = createRequire(import.meta.url);
const vite = path.join(
  path.dirname(require.resolve("vite/package.json")),
  "bin/vite.js",
);
run("Page (dist-web/)", process.execPath, [
  vite,
  "build",
  "--config",
  "vite.web.config.ts",
]);

const options = process.argv.slice(2).filter((option) => option !== "--");
run("hoshi2star-cli", "cargo", [
  "build",
  "--locked",
  "--features",
  "cli",
  "--bin",
  "hoshi2star-cli",
  "--manifest-path",
  "src-tauri/Cargo.toml",
  ...options,
]);

const profile = options.includes("--release") ? "release" : "debug";
const suffix = process.platform === "win32" ? ".exe" : "";
console.log(`\n✓ src-tauri/target/${profile}/hoshi2star-cli${suffix}`);
