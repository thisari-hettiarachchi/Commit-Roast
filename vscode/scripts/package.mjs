// Writes a .vsix file. Give the platform as an option: --target win32-x64

import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const extension = dirname(dirname(fileURLToPath(import.meta.url)));

// The Marketplace shows these, but there is only one copy in the repository.
for (const name of ["LICENSE", "CHANGELOG.md"]) {
  copyFileSync(join(dirname(extension), name), join(extension, name));
}

const options = process.argv.slice(2);
if (!options.includes("--target")) {
  options.push("--target", `${process.platform}-${process.arch}`);
}
const vsce = createRequire(import.meta.url).resolve("@vscode/vsce/vsce");
execFileSync(process.execPath, [vsce, "package", "--no-dependencies", ...options], {
  cwd: extension,
  stdio: "inherit",
});
