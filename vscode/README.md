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

- 📝 **Message Generator** – Lists what changed in each file: functions, settings, document sections and more.
- 🔥 **Roasts and Scores** – Roasts messages that have a problem while you type, and stays quiet when they are good.
- 🏷️ **Smart Type** – Takes the type from your branch, such as `fix/login-crash`, or lets you choose it.
- 🔐 **Secret Warning** – Warns before you commit a key, a password or a `.env` file.
- ✂️ **Split Suggestion** – Suggests separate commits for unrelated files. Pick one to commit only its files, and the rest stay staged.
- 🎨 **Themes** – Auto, Ember, Ocean, Forest and Candy, with your own accent colour.
- 🌶️ **Spice Levels** – Mild, medium or savage.

## Settings

| Setting                   | What it does                                  |
| ------------------------- | --------------------------------------------- |
| `commitRoast.theme`       | `auto`, `ember`, `ocean`, `forest` or `candy` |
| `commitRoast.accentColor` | A colour for the buttons, such as `#ff7a3d`   |
| `commitRoast.spiceLevel`  | `mild`, `medium` or `savage`                  |

You can change all of them in the panel, under **Settings**.

## Good to know

- Git must be installed, and the folder must be trusted.
- The rules see what changed, not why. Read the message before you commit it.
- The secret check knows common formats only. No warning does not mean there is no secret.

Found a problem? [Open an issue](https://github.com/thisari-hettiarachchi/Commit-Roast/issues).

## License

[GNU General Public License v3.0](https://github.com/thisari-hettiarachchi/Commit-Roast/blob/main/LICENSE). Copyright (C) 2026 Thisari Hettiarachchi. The source code is on [GitHub](https://github.com/thisari-hettiarachchi/Commit-Roast).
