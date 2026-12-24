# Commit Roast design

## Goal

Make people laugh at a lazy commit message, then help them write a better one.

## What the user sees

1. They type `fix stuff` in the Source Control message box.
2. They click the flame button in the Source Control title bar, or run
   **Commit Roast: Roast My Message**.
3. A notification shows the roast, a score out of 10 and a suggested message.
4. **Use suggestion** replaces the text in the box. **Roast again** shows
   another line. Nothing is ever committed for them.

**Commit Roast: Roast Last Commit** does the same for the latest commit, but
only shows the suggestion. It never rewrites history.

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

Suggestions come from the message and the paths of the changed files. For
example, `fix stuff` with `src/auth/login.ts` staged becomes
`fix(auth): update login`. The rules cannot know why a change was made, so the
suggestion is a starting point to edit.

## Settings

- `commitRoast.spiceLevel`: `mild`, `medium` (default) or `savage`

Roasts target the message, never the person or any group.

## Structure

- `src/core/`: rules, roasts and suggestions. Plain TypeScript with no `vscode`
  import, so it can be unit tested quickly.
- `src/extension.ts`: commands, notifications and access to the built-in Git
  extension.

Tools: TypeScript, esbuild, ESLint and Vitest.

## Approaches considered

- **Rules only (chosen):** offline, instant and private. Suggestions are simpler.
- **LLM:** better suggestions, but needs an API key and sends code changes out.
- **Git hook:** works in any editor, but is harder to install and has no buttons.

## Not in v0.1.0

Blocking commits, AI suggestions, telemetry and rewriting existing commits.
