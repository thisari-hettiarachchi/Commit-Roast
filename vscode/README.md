# Commit Roast

Writes commit messages from your staged files, and roasts the bad ones.

Everything is rule-based and runs offline. No API key, no telemetry.

![The Commit Roast panel](https://raw.githubusercontent.com/thisari-hettiarachchi/Commit-Roast/main/docs/panel.png)

## Use it

1. Stage your files in Source Control.
2. Click the flame in the activity bar.
3. Press **Generate message**, and edit the text if you like.
4. Press **Use** to copy it to Source Control, or **Commit** to commit the staged files. Nothing is pushed.

## Features

- Takes the type from your branch, such as `fix/login-crash`, or from **Type**
- Adds your reason to the message if you write one in **Why**
- Lists what changed in each file: functions, settings, document sections and more
- Roasts messages that have a problem, while you type
- Warns before you commit a key, a password or a `.env` file
- Suggests separate commits for unrelated files. Pick one to commit only its files, and the rest stay staged.

## Settings

| Setting                   | What it does                                  |
| ------------------------- | --------------------------------------------- |
| `commitRoast.theme`       | `auto`, `ember`, `ocean`, `forest` or `candy` |
| `commitRoast.accentColor` | A colour for the buttons, such as `#ff7a3d`   |
| `commitRoast.spiceLevel`  | `mild`, `medium` or `savage`                  |

You can change all of them in the panel, under **Settings**.

## Good to know

- Git must be installed, and the folder must be trusted.
- The rules see what changed, not why. Give a reason in **Why**, and read the message before you commit it.
- The secret check knows common formats only. No warning does not mean there is no secret.

Found a problem? [Open an issue](https://github.com/thisari-hettiarachchi/Commit-Roast/issues).
