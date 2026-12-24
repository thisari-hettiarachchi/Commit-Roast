// Commits some of the staged files, and keeps the others staged.
//
// Git makes the commit from a copy of the index in which the other files are not
// staged. The real index keeps them all the time, so nothing is lost if this stops
// halfway, and files that are staged in part stay that way.

import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { copyFile, rm } from "node:fs/promises";
import { resolve as resolvePath } from "node:path";

/** A staged file, with the mode and hash that the last commit has for it. */
interface Entry {
  path: string;
  mode: string;
  hash: string;
}

/** The mode that Git shows for a file that does not exist. */
const MISSING = "000000";

/** Commits only `paths`. A moved file needs its old and its new path. */
export async function commitOnly(
  git: string,
  repository: string,
  paths: string[],
  message: string,
): Promise<void> {
  const names = ["index", "MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD"];
  const [entries, places] = await Promise.all([
    stagedEntries(git, repository),
    run(git, repository, ["rev-parse", ...names.flatMap((name) => ["--git-path", name])]),
  ]);
  const [index = "", ...unfinished] = places
    .trimEnd()
    .split(/\r?\n/)
    .map((place) => resolvePath(repository, place));
  if (unfinished.some((file) => existsSync(file))) {
    throw new Error("Finish the merge, cherry-pick or revert first. It needs every staged file.");
  }

  const staged = new Set(entries.map((entry) => entry.path));
  if (paths.length === 0 || paths.some((path) => !staged.has(path))) {
    throw new Error("The staged files changed. Choose a commit again.");
  }

  const wanted = new Set(paths);
  const others = entries.filter((entry) => !wanted.has(entry.path));
  const copy = `${index}.commit-roast-${process.pid}`;
  const env = { ...process.env, GIT_INDEX_FILE: copy };
  try {
    await copyFile(index, copy);
    const update = ["update-index", "-z", "--index-info"];
    await run(git, repository, update, toIndexInfo(others), env);
    await run(git, repository, ["commit", "--quiet", "--file=-"], message, env);
  } finally {
    await rm(copy, { force: true });
  }

  // A hook can change the files while it commits, so the index takes them over.
  const reset = ["reset", "--quiet", "--pathspec-from-file=-", "--pathspec-file-nul"];
  await run(git, repository, reset, paths.map((path) => `${path}\0`).join(""), {
    ...process.env,
    GIT_LITERAL_PATHSPECS: "1",
  });
}

async function stagedEntries(git: string, repository: string): Promise<Entry[]> {
  const args = ["diff", "--cached", "--raw", "--no-renames", "--no-abbrev", "-z"];
  const fields = (await run(git, repository, args)).split("\0");
  const entries: Entry[] = [];
  // Each file is ":<mode> <mode> <hash> <hash> <status>", then its path.
  for (let i = 0; i + 1 < fields.length; i += 2) {
    const [mode = "", , hash = ""] = (fields[i] ?? "").slice(1).split(" ");
    entries.push({ path: fields[i + 1] ?? "", mode, hash });
  }
  return entries;
}

function toIndexInfo(entries: Entry[]): string {
  // Removals come first, because a file can take the place of a folder.
  const isMissing = (entry: Entry) => entry.mode === MISSING;
  const sorted = [...entries.filter(isMissing), ...entries.filter((entry) => !isMissing(entry))];
  return sorted
    .map((entry) => `${isMissing(entry) ? "0" : entry.mode} ${entry.hash}\t${entry.path}\0`)
    .join("");
}

function run(
  git: string,
  cwd: string,
  args: string[],
  input = "",
  env: NodeJS.ProcessEnv = process.env,
): Promise<string> {
  return new Promise((resolve, reject) => {
    const child = spawn(git, args, { cwd, env, windowsHide: true });
    const output: Buffer[] = [];
    const errors: Buffer[] = [];
    child.stdout.on("data", (data: Buffer) => output.push(data));
    child.stderr.on("data", (data: Buffer) => errors.push(data));
    child.on("error", reject);
    // Git can stop before it has read everything. Its exit code says why.
    child.stdin.on("error", () => {});
    child.on("close", (code) => {
      const text = Buffer.concat(output).toString("utf8");
      if (code === 0) {
        resolve(text);
      } else {
        const reason = Buffer.concat(errors).toString("utf8").trim() || text.trim();
        reject(new Error(reason || `git ${args[0]} failed`));
      }
    });
    child.stdin.end(input);
  });
}
