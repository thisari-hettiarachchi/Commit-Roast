// Runs the Rust program that is packed inside the extension.

import { execFile } from "node:child_process";
import { delimiter, dirname, join } from "node:path";
import type { Generated } from "./messages.ts";

export class Engine {
  private readonly program: string;

  constructor(extensionFolder: string) {
    const name = process.platform === "win32" ? "commit-roast.exe" : "commit-roast";
    this.program = join(extensionFolder, "bin", name);
  }

  /** Lists the staged files and writes a message for them. */
  async generate(repository: string, gitPath?: string): Promise<Generated> {
    const output = await this.run(["generate", "--json"], repository, gitPath);
    return JSON.parse(output) as Generated;
  }

  private run(args: string[], cwd: string, gitPath?: string): Promise<string> {
    const env = { ...process.env };
    if (gitPath) {
      // VS Code can use a Git that is not on the path of the system. Windows
      // spells this variable "Path", so the existing spelling is kept.
      const key = Object.keys(env).find((name) => name.toUpperCase() === "PATH") ?? "PATH";
      env[key] = dirname(gitPath) + delimiter + (env[key] ?? "");
    }

    return new Promise((resolve, reject) => {
      const options = { cwd, env, timeout: 15_000, windowsHide: true };
      execFile(this.program, args, options, (error, stdout, stderr) => {
        if (error) {
          const reason = stderr.trim().replace(/^commit-roast: /, "");
          reject(new Error(reason || error.message));
        } else {
          resolve(stdout);
        }
      });
    });
  }
}
