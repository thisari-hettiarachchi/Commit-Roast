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
| `commit-roast last` | Roasts the latest commit. Never rewrites history. |
| `commit-roast install` | Adds a `commit-msg` Git hook to the current repository |
| `commit-roast uninstall` | Removes that hook |

The hook only prints a roast. It never blocks a commit. If the repository
already has a `commit-msg` hook, `install` stops and leaves it alone.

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

The rules cannot know why a change was made, so the suggestion is a starting
point to edit.

## Spice level

`--spice mild`, `--spice medium` (default) or `--spice savage`. The
`COMMIT_ROAST_SPICE` environment variable sets the default.

Roasts target the message, never the person or any group.

## Structure

- `src/lib.rs` and its modules: rules, roasts and suggestions. No Git or
  terminal access, so they can be unit tested quickly.
- `src/main.rs`: arguments and output.
- `src/git.rs`: runs the installed `git` for staged files, the last commit and
  the hook path.

The only dependency is `clap`, for arguments.

## Approaches considered

- **Rust CLI with a Git hook (chosen):** one small program that works in any
  editor or terminal. It has no buttons.
- **VS Code extension with a Rust core:** has buttons, but still needs
  JavaScript, WebAssembly tooling and a Marketplace release.
- **LLM suggestions:** smarter, but need an API key and send code changes out.

## Not in v0.1.0

Blocking commits, AI suggestions, telemetry and rewriting existing commits.
