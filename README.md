<div align="center">

<img width="112" alt="icon png" src="https://github.com/user-attachments/assets/0bc74317-8866-4a9a-905c-afda4dd928ac" />

# Commit Roast

**Roasts your bad Git commit messages, then writes a better one.**

[![Total Downloads](https://img.shields.io/github/downloads/thisari-hettiarachchi/Commit-Roast/total?label=Downloads&color=ff7a3d&cacheSeconds=3600)](https://github.com/thisari-hettiarachchi/Commit-Roast/releases)
[![Latest Release](https://img.shields.io/github/v/release/thisari-hettiarachchi/Commit-Roast?label=Release&color=ff7a3d&cacheSeconds=3600)](https://github.com/thisari-hettiarachchi/Commit-Roast/releases/latest)
[![CI](https://github.com/thisari-hettiarachchi/Commit-Roast/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/thisari-hettiarachchi/Commit-Roast/actions/workflows/ci.yml)
[![Rust 1.85+](https://img.shields.io/badge/Rust-1.85%2B-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![TypeScript](https://img.shields.io/badge/Extension-TypeScript-3178c6?logo=typescript&logoColor=white)](vscode)
[![Windows, macOS and Linux](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-444444)](https://github.com/thisari-hettiarachchi/Commit-Roast/releases/latest)
[![License: GPL v3](https://img.shields.io/badge/License-GPL%20v3-2ea44f)](LICENSE)

[![Install the VS Code extension](https://img.shields.io/badge/Install-VS%20Code%20Extension-ff7a3d?style=for-the-badge)](https://marketplace.visualstudio.com/items?itemName=thisari-hettiarachchi.commit-roast)
[![Download the terminal app](https://img.shields.io/badge/Download-Terminal%20App-444444?style=for-the-badge)](https://github.com/thisari-hettiarachchi/Commit-Roast/releases/latest)

<img width="1672" height="941" alt="Commit Roast_ Neon Git Extension Promo" src="https://github.com/user-attachments/assets/37662189-5b00-4c14-bd8b-8a171440954b" />


</div>

Commit Roast reads your staged files and writes a commit message that says what changed in each one. Write a lazy message like `fix stuff` yourself, and it tells you what it thinks. 🔥

It works as a VS Code extension or in the terminal. Everything is rule-based and runs offline.

## ✨ Features

- 📝 **Message Generator** – Lists what changed in each file: functions, settings, document sections and more.
- 🔥 **Roasts and Scores** – Roasts messages that have a problem while you type, and stays quiet when they are good.
- 🏷️ **Smart Type** – Takes the type from your branch, such as `fix/login-crash`, or lets you choose it.
- 🔐 **Secret Warning** – Warns before you commit a key, a password or a `.env` file.
- ✂️ **Split Suggestion** – Suggests separate commits for unrelated files, and can commit them one by one.
- 🎨 **Themes** – Auto, Ember, Ocean, Forest and Candy, with your own accent colour.
- 🌶️ **Spice Levels** – Mild, medium or savage.
- 🪝 **Git Hook** – Roasts every new commit in a repository, and never blocks one.

## 🚀 Getting Started

You need [Git](https://git-scm.com), and VS Code 1.100 or newer for the extension.

### 🧩 VS Code Extension

Install [Commit Roast from the VS Code Marketplace](https://marketplace.visualstudio.com/items?itemName=thisari-hettiarachchi.commit-roast), or search for `Commit Roast` in the Extensions view. You can also install it from a terminal:

```sh
code --install-extension thisari-hettiarachchi.commit-roast
```

**Use it**

1. Open a Git repository and click the flame in the activity bar.
2. Stage your files and press **Generate message**.
3. Read the message, then press **Use** to copy it to Source Control, or **Commit**.

#### Install without the Marketplace

**1. Download the file for your system**

| System                      | File                                                                                                                                                |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| 🪟 Windows                  | [Download `win32-x64.vsix`](https://github.com/thisari-hettiarachchi/Commit-Roast/releases/download/v0.1.1/commit-roast-0.1.1-win32-x64.vsix)       |
| 🍎 macOS with Apple silicon | [Download `darwin-arm64.vsix`](https://github.com/thisari-hettiarachchi/Commit-Roast/releases/download/v0.1.1/commit-roast-0.1.1-darwin-arm64.vsix) |
| 🍎 macOS with Intel         | [Download `darwin-x64.vsix`](https://github.com/thisari-hettiarachchi/Commit-Roast/releases/download/v0.1.1/commit-roast-0.1.1-darwin-x64.vsix)     |
| 🐧 Linux                    | [Download `linux-x64.vsix`](https://github.com/thisari-hettiarachchi/Commit-Roast/releases/download/v0.1.1/commit-roast-0.1.1-linux-x64.vsix)       |

These links are for version 0.1.1. Newer versions are in [Releases](https://github.com/thisari-hettiarachchi/Commit-Roast/releases/latest).

**2. Install it in VS Code**

1. Open the Extensions view with `Ctrl+Shift+X`, or `Cmd+Shift+X` on macOS.
2. Click the `...` menu at the top of the view and choose **Install from VSIX...**.
3. Pick the file you downloaded. Reload VS Code if it asks.

Or install it from a terminal, in the folder with the file. Use the name of your file:

```sh
code --install-extension commit-roast-0.1.1-win32-x64.vsix
```

To update, download the newer file and install it the same way.

### 💻 Terminal

Download the program from [Releases](https://github.com/thisari-hettiarachchi/Commit-Roast/releases/latest) and put it in a folder on your `PATH`. On Windows, rename the file to `commit-roast.exe`. It is a terminal program, so a double-click only flashes a window.

```text
> commit-roast "fix stuff"
Score: 2/10
"fix stuff". You left the detective work to future you.
- Too vague: say what you changed
- No type: start with feat:, fix:, docs: or similar
Try: fix(auth): update login
```

| Command                    | Description                                  |
| -------------------------- | -------------------------------------------- |
| `commit-roast "<message>"` | Roast a message                              |
| `commit-roast last`        | Roast your last commit                       |
| `commit-roast generate`    | Print a message for the staged files         |
| `commit-roast install`     | Roast every new commit in this repository    |
| `commit-roast uninstall`   | Stop roasting new commits in this repository |

| Option                         | Description                                  |
| ------------------------------ | -------------------------------------------- |
| `--spice mild\|medium\|savage` | Choose how harsh it is                       |
| `--json`                       | Print JSON for other programs                |
| `generate --type fix`          | Choose the type of the message               |
| `generate --why "<reason>"`    | Add the reason for the change to the message |

> [!NOTE]
> The downloads are not signed, so Windows and macOS may warn when you open them. You can compare a file with `SHA256SUMS.txt` in the release, or build it yourself.

## 🛠️ Built With

- **Rust** – The program that reads the changes, writes the messages and roasts them.
- **TypeScript** – The VS Code extension and its panel.
- **GitHub Actions** – Tests every change, and builds the releases.

## 📦 Build from Source

You need [Rust](https://rustup.rs) 1.85 or newer, and [Node.js](https://nodejs.org) 24 for the extension.

```sh
git clone https://github.com/thisari-hettiarachchi/Commit-Roast.git
cd Commit-Roast
cargo install --path .
```

This writes a `.vsix` file for your system:

```sh
cd vscode
npm ci
npm run package
```

## 🧑‍💻 Development Commands

Run the `npm` commands in the `vscode` folder, after `npm ci`.

| Command             | Description                             |
| ------------------- | --------------------------------------- |
| `cargo test`        | Test the Rust program                   |
| `cargo clippy`      | Check the Rust code for common mistakes |
| `npm run dev`       | Build the program and the extension     |
| `npm test`          | Test the extension, after `npm run dev` |
| `npm run typecheck` | Check the TypeScript types              |
| `npm run package`   | Build the `.vsix` file                  |

To try the extension, open the repository in VS Code and press `F5`.

## 📁 Project Structure

```text
Commit-Roast/
│
├── src/                    # Rust program: rules, roasts, messages and secret check
├── tests/                  # Rust tests
│
├── vscode/                 # VS Code extension
│   ├── src/                # Extension code, and the panel in webview/
│   ├── media/              # Icons and panel styles
│   ├── scripts/            # Build and packaging scripts
│   └── test/               # Extension tests
│
├── docs/                   # Design notes and images
├── .github/workflows/      # Tests and releases
│
├── CHANGELOG.md
└── README.md
```

See [docs/design.md](docs/design.md) for how it works.

## 🔒 Privacy

- No account or API key is needed.
- Your code and messages never leave your computer.
- There is no telemetry.

## ⚠️ Good to Know

- The rules see what changed, not why. Read the message before you commit it.
- The secret check knows common formats only. No warning does not mean there is no secret.

## 🗺️ Future Improvements

Some ideas for later:

- 🎫 Ticket numbers from the branch name.
- 👥 A rules file that a team can share.
- 📊 Statistics about your commit history.
- 🌍 Roasts in more languages.

## 📄 License

Copyright (C) 2026 Thisari Hettiarachchi

Commit Roast is free software under the [GNU General Public License v3.0](LICENSE). You can use, change and share it. If you share a changed version, you must share its source code under the same license. It comes with no warranty.

The files published as version 0.1.1 are still under the MIT License.

<div align="center">

⭐ If Commit Roast made you laugh, or your history cleaner, consider giving it a star!

**Commit better. Or get roasted.** 🔥

</div>
