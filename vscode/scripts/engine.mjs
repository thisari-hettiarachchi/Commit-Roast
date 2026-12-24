// Builds the Rust program and copies it into the extension.

import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const extension = dirname(dirname(fileURLToPath(import.meta.url)));
const repository = dirname(extension);
const program = process.platform === "win32" ? "commit-roast.exe" : "commit-roast";

execFileSync("cargo", ["build", "--release", "--locked"], {
  cwd: repository,
  stdio: "inherit",
});
mkdirSync(join(extension, "bin"), { recursive: true });
copyFileSync(
  // Cargo adds a folder if it builds for a chosen system.
  join(repository, "target", process.env.CARGO_BUILD_TARGET ?? "", "release", program),
  join(extension, "bin", program),
);
