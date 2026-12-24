# Commit Roast

[![CI](https://github.com/thisari-hettiarachchi/Commit-Roast/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/thisari-hettiarachchi/Commit-Roast/actions/workflows/ci.yml)

Roasts your bad Git commit messages, then writes a better one from your staged files. As a VS Code extension or in the terminal.

Everything is rule-based and runs offline. No API key, no telemetry.

![The Commit Roast panel in VS Code](docs/panel.png)

## VS Code extension

Click the flame in the activity bar, stage your files and press **Generate message**.

- Takes the type from your branch, such as `fix/login-crash`, and adds your reason if you give one
- Lists what changed in each file: functions, settings, document sections and more
- Roasts messages that have a problem, while you type
- Warns before you commit a key, a password or a `.env` file
- Suggests separate commits for unrelated files, and can commit them one by one
- Five themes, a custom accent colour and three spice levels

To install it, download the `.vsix` file for your system from [Releases](https://github.com/thisari-hettiarachchi/Commit-Roast/releases). In VS Code, open the Extensions view, choose **Install from VSIX** in the `...` menu and pick the file.

| System                   | File ends with      |
| ------------------------ | ------------------- |
| Windows                  | `win32-x64.vsix`    |
| macOS with Apple silicon | `darwin-arm64.vsix` |
| macOS with Intel         | `darwin-x64.vsix`   |
| Linux                    | `linux-x64.vsix`    |

## Terminal

Download the program from [Releases](https://github.com/thisari-hettiarachchi/Commit-Roast/releases) and put it in a folder on your `PATH`. On Windows, rename the file to `commit-roast.exe`. It is a terminal program, so a double-click only flashes a window. Git must be installed.

```text
> commit-roast "fix stuff"
Score: 2/10
"fix stuff". You left the detective work to future you.
- Too vague: say what you changed
- No type: start with feat:, fix:, docs: or similar
Try: fix(auth): update login
```

| Command                    | What it does                                                     |
| -------------------------- | ---------------------------------------------------------------- |
| `commit-roast "<message>"` | Roasts a message                                                 |
| `commit-roast last`        | Roasts your last commit                                          |
| `commit-roast generate`    | Prints a message for the staged files                            |
| `commit-roast install`     | Roasts every new commit in this repository, and never blocks one |
| `commit-roast uninstall`   | Stops that                                                       |

`generate` also takes `--type fix` and `--why "Login crashed without a password"`.

Add `--spice mild`, `--spice medium` or `--spice savage` to choose how harsh it is, and `--json` to use the output in another program.

The downloads are not signed, so Windows and macOS may warn when you open them. You can compare a file with `SHA256SUMS.txt` in the release, or build it yourself.

## Limits

- The rules see what changed, not why. Give a reason with **Why** or `--why`, and read the message before you commit it.
- The secret check knows common formats only. No warning does not mean there is no secret.

## Build from source

You need [Rust](https://rustup.rs) 1.85 or newer.

```sh
cargo install --path .
```

For the extension you also need [Node.js](https://nodejs.org) 24. This writes a `.vsix` file for your system:

```sh
cd vscode
npm ci
npm run package
```

See [docs/design.md](docs/design.md) for how it works.

## License

[MIT](LICENSE)
