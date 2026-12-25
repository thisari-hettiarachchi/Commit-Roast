# Commit Roast design

## Goal

Make people laugh at a lazy commit message, then help them write a better one.

## What the user sees

```text
> commit-roast "fix stuff"
Score: 2/10
"fix stuff". You left the detective work to future you.
- Too vague: say what you changed
- No type: start with feat:, fix:, docs: or similar
Try: fix(auth): update login
```

| Command | What it does |
| --- | --- |
| `commit-roast "<message>"` | Roasts the message |
| `commit-roast last` | Roasts the latest commit that is not a merge. Never rewrites history. |
| `commit-roast generate` | Prints a message for the staged files, and nothing else |
| `commit-roast install` | Adds a `commit-msg` Git hook to the current repository |
| `commit-roast uninstall` | Removes that hook |

The hook only prints a roast. It never blocks a commit. `install` and `uninstall`
leave a `commit-msg` hook alone if commit-roast did not write it, or if someone
edited it. `install` also stops if `core.hooksPath` is set, because that folder can
be shared between repositories.

Messages that Git writes, such as merges, reverts and fixups, are not roasted.

## Rules

| Rule | Example that fails |
| --- | --- |
| Empty message | (nothing) |
| Vague message | `update`, `fix stuff`, `wip` |
| Too short | `css` |
| Subject over 72 characters | a paragraph on one line |
| No Conventional Commits type | `added login page` |
| Not imperative | `feat: added login page` |
| Ends with a period | `feat: add login page.` |
| Shouting | `FIX THE BUG` |

A clean message gets a compliment instead.

## Suggestions

If the message says something, the suggestion keeps its words and fixes the type,
verb, case and ending: `Added login page.` becomes `feat: add login page`.

If it says nothing, the suggestion describes the staged files. For example,
`fix stuff` with a change to `src/auth/login.rs` becomes
`fix(auth): update login`. Without staged files there is only a tip to stage
them.

Code counts more than the tests, docs and settings around it, new files count more
than edited ones, and the file with the most changed lines is named first.

If the change adds, removes or renames a function, class or similar, the
suggestion uses its name: `feat(auth): add validate_password`.

`commit-roast generate` and the panel also list what changed in each file, below the
subject: functions, document sections, styles, and the names of settings and
packages. Values of settings are never shown, because they can be secret. Files
with nothing to name are listed by name only.

New comments in edited code often say why, so they replace the names of their file in
that list. A comment such as `Skip users without a name` can also be the subject, if
no code was added, removed or renamed. Only plain sentences are used: no code, no
`name: value`, and nothing that looks like a secret. Comments in tests, new files and
documentation comments are left out.

A new migration such as `0004_login_attempts.sql` gives the subject its name, if the
other files use the same words. Its first comment comes first in the list. The
folder of a migration is never the scope while there is other code.

Without such comments the files show what changed, not why, so the rest comes from
the user. The type is
the first of these that is known:

1. The type that the user chose (`--type`, or **Type** in the panel)
2. The kind of files, if they are all docs, tests, CI or build files
3. `fix`, if the reason has a word such as "crashed" or "wrong"
4. The branch, such as `fix/login-crash`
5. A guess from the change: new code is `feat`, removed code is `refactor`, and an
   edit that raises more errors, explains a failure or sets a limit is `fix`

The reason (`--why`, only in the terminal) stands below the subject. If the files are
split, the type and the reason belong to the code.

## Secrets

Added lines and file names are checked for keys and passwords: files such as
`.env`, private keys, tokens of known services, passwords in addresses, and fixed
values of names such as `API_KEY`. The place and kind are shown, never the secret.

- `commit-roast generate` warns on the error output, so the message stays clean.
- The Git hook warns below the roast, and never blocks.
- The panel shows a warning, and **Commit** asks first.

This knows common formats only, so no warning does not mean there is no secret.

## Splitting

If the staged files look like separate tasks, `commit-roast generate` and the panel
suggest a commit for each. Docs, CI and unrelated areas of the code are separate.
Tests, build files and the docs inside a folder follow the code they belong to.

Code is split only if nothing connects it: another area, other names, and no
changed line that mentions the other file. A wrong split could leave a commit that
does not build, so in doubt the files stay together.

In the panel, **Commit** can take one part. Git makes that commit from a copy of the
index, so the other files stay staged all the time, even if VS Code closes halfway.

## Spice level

`--spice mild`, `--spice medium` (default) or `--spice savage`. The
`COMMIT_ROAST_SPICE` environment variable sets the default.
`commit-roast install --spice savage` writes the level into the hook of that
repository, so it applies to every new commit there.

Roasts target the message, never the person or any group.

## Structure

- `src/lib.rs` and its modules: rules, roasts and suggestions. No Git or
  terminal access, so they can be unit tested quickly.
- `src/main.rs`: arguments and output.
- `src/git.rs`: runs the installed `git` for staged files, the last commit and
  the hooks folder.
- `src/hook.rs`: adds and removes the hook.

Dependencies: `clap` for arguments, `serde` and `serde_json` for `--json`.

## VS Code extension

Lives in `vscode/`. The interface is TypeScript. It runs the Rust program, which
is packed inside the extension, with `--json`. There is one package per platform.

- An icon in the activity bar opens a panel with the staged files.
- **Generate message** writes a message into a box that can be edited. The score
  and roast below it follow the text, and are hidden if nothing is wrong.
- **Use** copies the message to the Source Control box. **Commit** commits the
  staged files. Nothing is committed or pushed without a click.
- A theme picker in the panel changes its colours. The default follows the
  VS Code theme. The others are Ember, Ocean, Forest and Candy, each with a light
  and a dark version, and there is a custom accent colour. The choice is saved in
  the `commitRoast.theme` and `commitRoast.accentColor` settings.
- The spice level is chosen in the panel too, and saved in
  `commitRoast.spiceLevel`.
- High contrast themes in VS Code always win, so the panel stays readable.

## Approaches considered

- **Rust program, with a VS Code extension that runs it (chosen):** one engine for
  the terminal, the Git hook and the panel. Needs one package per platform.
- **Rust compiled to WebAssembly:** one package for every platform, but needs
  more tools, and the Git code would have to be written again.
- **Rules written again in TypeScript:** simple to package, but two copies of the
  rules would drift apart.
- **LLM suggestions:** smarter, but need an API key and send code changes out.

## Not in v0.1.0

Blocking commits, AI suggestions, telemetry and rewriting existing commits.
