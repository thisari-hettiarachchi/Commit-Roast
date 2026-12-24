// Runs the Rust program that is packed inside the extension.

import { execFile } from "node:child_process";
import { delimiter, dirname, join } from "node:path";
import type { Generated, Hints, Spice, Verdict } from "./messages.ts";

export class Engine {
  private readonly program: string;

  constructor(extensionFolder: string) {
    const name = process.platform === "win32" ? "commit-roast.exe" : "commit-roast";
    this.program = join(extensionFolder, "bin", name);
  }

  /** Lists the staged files and writes a message for them. */
  async generate(
    repository: string,
    gitPath?: string,
    hints: Hints = { type: null, why: "" },
  ): Promise<Generated> {
    const args = ["generate", "--json"];
    if (hints.type) {
      args.push(`--type=${hints.type}`);
    }
    const why = hints.why.replaceAll("\0", "").trim();
    if (why) {
      args.push(`--why=${why}`);
    }
    const output = await this.run(args, repository, gitPath);
    return JSON.parse(output) as Generated;
  }

  /** Scores and roasts a message. Only its first line with text counts. */
  async judge(
    repository: string,
    message: string,
    spice: Spice,
    gitPath?: string,
  ): Promise<Verdict> {
    // The first line is enough, and Windows limits how long arguments can be.
    const subject = message.trim().split(/\r?\n/, 1)[0]?.replaceAll("\0", "") ?? "";
    const args = ["--json", "--spice", spice, "--", subject];
    return JSON.parse(await this.run(args, repository, gitPath)) as Verdict;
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
