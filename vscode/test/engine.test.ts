// Runs the real program. Build it first with `npm run engine`.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { Engine } from "../src/engine.ts";
import { COMMIT_TYPES, describeSecret } from "../src/messages.ts";

const extension = dirname(dirname(fileURLToPath(import.meta.url)));
const engine = new Engine(extension);
let folder = "";

before(() => {
  folder = mkdtempSync(join(tmpdir(), "commit roast "));
});

after(() => {
  rmSync(folder, { recursive: true, force: true });
});

function repository(name: string): string {
  const path = join(folder, name);
  mkdirSync(path);
  execFileSync("git", ["init", "--quiet"], { cwd: path });
  return path;
}

test("generates a message for the staged files", async () => {
  const path = repository("staged");
  mkdirSync(join(path, "src", "auth"), { recursive: true });
  writeFileSync(join(path, "src", "auth", "පිවිසුම.ts"), "");
  execFileSync("git", ["add", "."], { cwd: path });

  assert.deepEqual(await engine.generate(path), {
    message: "feat(auth): add පිවිසුම",
    files: [{ path: "src/auth/පිවිසුම.ts", change: "added" }],
    secrets: [],
    parts: [],
  });
});

test("has no message if nothing is staged", async () => {
  assert.deepEqual(await engine.generate(repository("empty")), {
    message: null,
    files: [],
    secrets: [],
    parts: [],
  });
});

test("explains what went wrong without the program name", async () => {
  const path = join(folder, "no-repository");
  mkdirSync(path);

  await assert.rejects(engine.generate(path), {
    message: "this folder is not inside a Git repository",
  });
});

test("fails clearly if the program is missing", async () => {
  await assert.rejects(new Engine(folder).generate(folder), /ENOENT/);
});

test("judges the first line of a message", async () => {
  const verdict = await engine.judge(folder, "\n  fix stuff\n\n- Add a good list", "savage");

  assert.equal(verdict.score, 2);
  assert.equal(verdict.problems.length, 2);
  assert.equal(verdict.suggestion, null);
  assert.ok(verdict.roast.length > 0);
});

test("judges text that looks like an option or a command", async () => {
  for (const message of ["--help", "last", 'say "hi" & exit %PATH%']) {
    assert.equal(typeof (await engine.judge(folder, message, "mild")).score, "number");
  }
});

test("suggests a better first line", async () => {
  const verdict = await engine.judge(folder, "Added login page.", "medium");
  assert.equal(verdict.suggestion, "feat: add login page");
});

test("finds secrets without repeating them", async () => {
  const path = repository("secrets");
  // Put together here, because GitHub rejects a push with text like this.
  const token = `ghp_${"a1B2c3".repeat(6)}`;
  writeFileSync(join(path, "api.ts"), `\nconst token = "${token}";\n`);
  writeFileSync(join(path, ".env"), "A=1\n");
  execFileSync("git", ["add", "."], { cwd: path });

  const { secrets } = await engine.generate(path);
  assert.deepEqual(secrets.map(describeSecret), [
    ".env: settings file with secrets",
    "api.ts:2: GitHub token",
  ]);
  assert.ok(!JSON.stringify(secrets).includes(token));
});

test("uses the type and the reason of the user", async () => {
  const path = repository("hints");
  writeFileSync(join(path, "login.ts"), "");
  execFileSync("git", ["add", "."], { cwd: path });

  const { message } = await engine.generate(path, undefined, {
    type: "fix",
    why: '--json "quotes" & %PATH% ලොගින්',
  });
  assert.equal(message, 'fix: add login\n\n--json "quotes" & %PATH% ලොගින්');
});

test("offers only types that the program knows", async () => {
  const path = join(folder, "hints");
  for (const type of COMMIT_TYPES) {
    const { message } = await engine.generate(path, undefined, { type, why: "" });
    assert.equal(message, `${type}: add login`);
  }
});
