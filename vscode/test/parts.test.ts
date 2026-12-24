import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, test } from "node:test";
import { commitOnly } from "../src/parts.ts";

let folder = "";

beforeEach(() => {
  folder = mkdtempSync(join(tmpdir(), "commit roast parts "));
  git("init", "--quiet");
  git("config", "user.name", "Test");
  git("config", "user.email", "test@example.com");
  git("config", "commit.gpgsign", "false");
  git("config", "core.autocrlf", "false");
  git("config", "core.hooksPath", join(folder, ".git", "hooks"));
});

afterEach(() => {
  rmSync(folder, { recursive: true, force: true });
});

function git(...args: string[]): string {
  return execFileSync("git", args, { cwd: folder, encoding: "utf8" });
}

function write(path: string, text: string): void {
  writeFileSync(join(folder, path), text);
}

function commitAll(): void {
  git("commit", "--quiet", "-m", "all");
}

const commitPart = (...paths: string[]) => commitOnly("git", folder, paths, "docs: part\n\n- One");

const committed = () => git("show", "--name-status", "--no-renames", "--format=", "HEAD");
const staged = () => git("diff", "--cached", "--no-renames", "--name-status");

test("commits a part and keeps the rest staged", async () => {
  for (const name of ["edited", "deleted", "old", "half"]) {
    write(name, `${name}\n`);
  }
  git("add", ".");
  commitAll();

  write("edited", "new\n");
  rmSync(join(folder, "deleted"));
  renameSync(join(folder, "old"), join(folder, "නව file"));
  write("half", "staged\n");
  write("docs.md", "docs\n");
  git("add", "-A");
  // Changed again after it was staged.
  write("half", "staged\nnot staged\n");

  const before = git("ls-files", "--stage");
  await commitPart("docs.md");
  assert.equal(committed(), "A\tdocs.md\n");
  assert.equal(git("log", "-1", "--format=%B").trim(), "docs: part\n\n- One");
  assert.equal(git("ls-files", "--stage"), before);
  assert.equal(git("show", ":half"), "staged\n");
  assert.equal(git("diff", "--name-only"), "half\n");

  await commitPart("old", "නව file");
  assert.equal(staged(), "D\tdeleted\nM\tedited\nM\thalf\n");
  assert.equal(git("ls-files", "--stage"), before);
});

test("works for the first commit of a repository", async () => {
  write("a", "a");
  write("b", "b");
  git("add", ".");
  await commitPart("a");
  assert.equal(committed(), "A\ta\n");
  assert.equal(staged(), "A\tb\n");
});

test("keeps what a hook changes in the committed files", async () => {
  write("a", "a");
  write("b", "b");
  git("add", ".");
  mkdirSync(join(folder, ".git", "hooks"), { recursive: true });
  writeFileSync(
    join(folder, ".git", "hooks", "pre-commit"),
    "#!/bin/sh\nprintf formatted > a\ngit add a\n",
    { mode: 0o755 },
  );
  await commitPart("a");
  assert.equal(git("show", "HEAD:a"), "formatted");
  assert.equal(staged(), "A\tb\n");
});

test("keeps everything staged if a hook stops the commit", async () => {
  write("a", "a");
  write("b", "b");
  git("add", ".");
  mkdirSync(join(folder, ".git", "hooks"), { recursive: true });
  writeFileSync(join(folder, ".git", "hooks", "pre-commit"), "#!/bin/sh\necho no >&2\nexit 1\n", {
    mode: 0o755,
  });
  await assert.rejects(commitPart("a"), { message: "no" });
  assert.equal(staged(), "A\ta\nA\tb\n");
  assert.deepEqual(
    readdirSync(join(folder, ".git")).filter((name) => name.includes("commit-roast")),
    [],
  );
});

test("does not take part of a merge", async () => {
  write("a", "a");
  git("add", ".");
  commitAll();
  git("switch", "--quiet", "-c", "other");
  write("b", "b");
  write("c", "c");
  git("add", ".");
  commitAll();
  git("switch", "--quiet", "-");
  git("merge", "--quiet", "--no-ff", "--no-commit", "other");
  await assert.rejects(commitPart("b"), /Finish the merge/);
  assert.equal(staged(), "A\tb\nA\tc\n");
});

test("does nothing if the files are not staged any more", async () => {
  write("a", "a");
  git("add", ".");
  for (const paths of [["a", "gone"], []]) {
    await assert.rejects(commitPart(...paths), /staged files changed/);
  }
  assert.equal(staged(), "A\ta\n");
});
