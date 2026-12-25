# Changelog

## Unreleased

- Uses new code comments to say what changed and why, instead of only naming functions
- Uses the name and first comment of a database migration to say what changed
- Finds the scope when most files share a folder name, such as `payments`
- Uses the type `fix` when an edit adds error handling or takes a permission away
- Recognises test files such as `test-login.mjs`
- Changes the license from MIT to the GNU General Public License v3.0

## 0.1.1

- New flame icon for the extension and the activity bar
- Describes all features on the extension page
- Updates the build tools

## 0.1.0

First release.

- Roasts and scores commit messages with eight rules, in three spice levels
- Writes a message from the staged files, with a list of what changed
- Takes the type from the branch, or lets you choose it
- Adds a reason to the message in the terminal, with `--why`
- Warns about keys, passwords and `.env` files before a commit
- Suggests separate commits for unrelated files
- VS Code panel with themes, and buttons to use or commit the message
- Git hook that roasts every new commit without blocking it
