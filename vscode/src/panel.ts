import { randomBytes } from "node:crypto";
import { basename } from "node:path";
import * as vscode from "vscode";
import type { Engine } from "./engine.ts";
import type { GitApi, Repository } from "./git.ts";
import {
  describeSecret,
  type CommitType,
  type FromPanel,
  type Secret,
  type Settings,
  type Task,
  type ToPanel,
} from "./messages.ts";
import { commitOnly } from "./parts.ts";
import { isAccentColor, isSpice, isTheme, readSettings } from "./settings.ts";

const REFRESH_DELAY = 200;
/** Keeps the warning before a commit small enough to read. */
const MAX_SECRETS = 5;

/** The view behind the icon in the activity bar. */
export class Panel implements vscode.WebviewViewProvider, vscode.Disposable {
  static readonly id = "commitRoast.panel";

  private readonly extensionUri: vscode.Uri;
  private readonly engine: Engine;
  private readonly git: GitApi;
  private readonly subscriptions: vscode.Disposable[] = [];
  private readonly watched = new Map<Repository, vscode.Disposable>();
  private view: vscode.WebviewView | undefined;
  private isReady = false;
  private generateWhenReady = false;
  private refreshTimer: NodeJS.Timeout | undefined;
  /** Counts requests, so a slow old answer never replaces a newer one. */
  private latestRequest = 0;
  /** The repository on screen, so a commit never goes to another one. */
  private shown: Repository | undefined;
  private isCommitting = false;
  private commitType: CommitType | null = null;
  /** How the last commit ended, if the panel was hidden at that moment. */
  private missedResult: ToPanel | undefined;

  constructor(extensionUri: vscode.Uri, engine: Engine, git: GitApi) {
    this.extensionUri = extensionUri;
    this.engine = engine;
    this.git = git;

    for (const repository of git.repositories) {
      this.watch(repository);
    }
    this.subscriptions.push(
      git.onDidOpenRepository((repository) => {
        this.watch(repository);
        this.refreshSoon();
      }),
      git.onDidCloseRepository((repository) => {
        this.watched.get(repository)?.dispose();
        this.watched.delete(repository);
        this.refreshSoon();
      }),
      vscode.workspace.onDidChangeConfiguration((event) => {
        if (event.affectsConfiguration("commitRoast")) {
          this.sendSettings();
        }
      }),
    );
  }

  resolveWebviewView(view: vscode.WebviewView): void {
    this.view = view;
    this.isReady = false;
    view.webview.options = {
      enableScripts: true,
      localResourceRoots: [
        vscode.Uri.joinPath(this.extensionUri, "dist"),
        vscode.Uri.joinPath(this.extensionUri, "media"),
      ],
    };
    view.webview.onDidReceiveMessage((message: FromPanel) => this.receive(message));
    view.onDidChangeVisibility(() => {
      // A hidden view is unloaded, and sends "ready" when it is shown again.
      this.isReady = false;
    });
    view.onDidDispose(() => {
      this.view = undefined;
      this.isReady = false;
    });
    view.webview.html = this.html(view.webview);
  }

  /** Shows the panel and writes a message. */
  async showAndGenerate(): Promise<void> {
    if (this.isReady) {
      this.view?.show(true);
      await this.generate();
    } else {
      this.generateWhenReady = true;
      await vscode.commands.executeCommand(`${Panel.id}.focus`);
    }
  }

  dispose(): void {
    clearTimeout(this.refreshTimer);
    for (const item of [...this.subscriptions, ...this.watched.values()]) {
      item.dispose();
    }
  }

  private async receive(message: FromPanel): Promise<void> {
    switch (message.type) {
      case "ready":
        this.isReady = true;
        this.commitType = message.commitType;
        this.sendSettings();
        if (this.generateWhenReady) {
          this.generateWhenReady = false;
          await this.generate();
        } else {
          await this.refresh();
        }
        if (this.isCommitting) {
          this.send({ type: "committing" });
        } else if (this.missedResult) {
          this.send(this.missedResult);
          this.missedResult = undefined;
        }
        break;
      case "generate":
        this.commitType = message.commitType;
        await this.generate();
        break;
      case "setCommitType":
        this.commitType = message.commitType;
        this.refreshSoon();
        break;
      case "judge":
        await this.judge(message.message);
        break;
      case "use":
        await this.use(message.message);
        break;
      case "commit":
        await this.commit(message.message, message.paths);
        break;
      case "openSourceControl":
        await vscode.commands.executeCommand("workbench.view.scm");
        break;
      case "setTheme":
        if (isTheme(message.theme)) {
          await this.saveSetting("theme", message.theme);
        }
        break;
      case "setAccentColor":
        if (isAccentColor(message.color)) {
          await this.saveSetting("accentColor", message.color);
        }
        break;
      case "setSpice":
        if (isSpice(message.spice)) {
          await this.saveSetting("spiceLevel", message.spice);
        }
        break;
    }
  }

  private async saveSetting(name: string, value: string): Promise<void> {
    try {
      await vscode.workspace
        .getConfiguration("commitRoast")
        .update(name, value, vscode.ConfigurationTarget.Global);
    } catch (error) {
      this.sendSettings();
      this.sendError("other", error);
    }
  }

  private watch(repository: Repository): void {
    this.watched.set(
      repository,
      vscode.Disposable.from(
        repository.state.onDidChange(() => this.refreshSoon()),
        repository.ui.onDidChange(() => this.refreshSoon()),
      ),
    );
  }

  /** Git reports several changes in a row, so this waits for the last one. */
  private refreshSoon(): void {
    clearTimeout(this.refreshTimer);
    this.refreshTimer = setTimeout(() => void this.refresh(), REFRESH_DELAY);
  }

  private async refresh(): Promise<void> {
    await this.ask(false);
  }

  private async generate(): Promise<void> {
    await this.ask(true);
  }

  private async ask(withMessage: boolean): Promise<void> {
    // During a commit, files can be unstaged for a moment.
    if (!this.isReady || (this.isCommitting && !withMessage)) {
      return;
    }
    const request = ++this.latestRequest;
    const { repositories } = this.git;
    const repository = repositories.find((each) => each.ui.selected) ?? repositories[0];
    if (!repository) {
      this.shown = undefined;
      this.send({ type: "files", files: null, secrets: [], parts: [], repository: null });
      return;
    }

    try {
      const result = await this.engine.generate(
        repository.rootUri.fsPath,
        this.git.git.path,
        this.commitType,
      );
      if (request === this.latestRequest) {
        this.shown = repository;
        const name = repositories.length > 1 ? basename(repository.rootUri.fsPath) : null;
        const { files, secrets, parts } = result;
        this.send({ type: "files", files, secrets, parts, repository: name });
      }
      // An answer to a click is always shown, even if the files changed since.
      if (withMessage) {
        this.send({ type: "generated", message: result.message });
      }
    } catch (error) {
      this.sendError(withMessage ? "generate" : "files", error);
    }
  }

  private async judge(message: string): Promise<void> {
    if (!this.shown) {
      return;
    }
    try {
      const verdict = await this.engine.judge(
        this.shown.rootUri.fsPath,
        message,
        this.settings().spice,
        this.git.git.path,
      );
      this.send({ type: "verdict", message, verdict });
    } catch (error) {
      this.sendError("other", error);
    }
  }

  private async use(message: string): Promise<void> {
    if (this.shown) {
      this.shown.inputBox.value = message;
      this.send({ type: "used" });
      await vscode.commands.executeCommand("workbench.view.scm");
    }
  }

  private async commit(message: string, paths: string[] | null): Promise<void> {
    const repository = this.shown;
    if (!repository || message.trim() === "" || this.isCommitting) {
      return;
    }
    this.isCommitting = true;
    let result: ToPanel;
    try {
      // Looks again, because the files on screen can be a moment old.
      const { secrets: all } = await this.engine.generate(
        repository.rootUri.fsPath,
        this.git.git.path,
      );
      const secrets = all.filter(({ path }) => paths === null || paths.includes(path));
      if (secrets.length === 0 || (await confirmSecrets(secrets))) {
        if (paths === null) {
          await repository.commit(message);
        } else {
          await commitOnly(this.git.git.path, repository.rootUri.fsPath, paths, message);
        }
        // The same text in Source Control has done its job. Other text is kept.
        if (repository.inputBox.value === message) {
          repository.inputBox.value = "";
        }
        result = { type: "committed" };
      } else {
        result = { type: "notCommitted" };
      }
    } catch (error) {
      result = { type: "error", during: "commit", text: textOf(error) };
    }
    this.isCommitting = false;
    this.refreshSoon();
    if (this.isReady) {
      this.send(result);
    } else {
      this.missedResult = result;
    }
  }

  private sendError(during: Task, error: unknown): void {
    this.send({ type: "error", during, text: textOf(error) });
  }

  private sendSettings(): void {
    this.send({
      type: "settings",
      settings: this.settings(),
    });
  }

  private settings(): Settings {
    const settings = vscode.workspace.getConfiguration("commitRoast");
    return readSettings(
      settings.get("theme"),
      settings.get("accentColor"),
      settings.get("spiceLevel"),
    );
  }

  private send(message: ToPanel): void {
    if (this.isReady) {
      void this.view?.webview.postMessage(message);
    }
  }

  private html(webview: vscode.Webview): string {
    const file = (...path: string[]) =>
      webview.asWebviewUri(vscode.Uri.joinPath(this.extensionUri, ...path)).toString();
    const nonce = randomBytes(16).toString("base64");

    return `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src ${webview.cspSource}; script-src 'nonce-${nonce}'">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <link rel="stylesheet" href="${file("media", "panel.css")}">
  <title>Commit Roast</title>
</head>
<body>
  <main id="panel"></main>
  <script nonce="${nonce}" src="${file("dist", "webview.js")}"></script>
</body>
</html>`;
  }
}

/** Returns true if the user wants to commit anyway. */
async function confirmSecrets(secrets: Secret[]): Promise<boolean> {
  const places = secrets.slice(0, MAX_SECRETS).map(describeSecret);
  if (secrets.length > MAX_SECRETS) {
    places.push(`and ${secrets.length - MAX_SECRETS} more`);
  }
  const commitAnyway = "Commit anyway";
  const choice = await vscode.window.showWarningMessage(
    "These staged files may hold secrets. Commit them?",
    {
      modal: true,
      detail: `${places.join("\n")}\n\nOnce pushed, a secret stays in the history even if you delete it later.`,
    },
    commitAnyway,
  );
  return choice === commitAnyway;
}

/** Git says why it failed in `stderr`, and only "Failed to execute git" in `message`. */
function textOf(error: unknown): string {
  const { stderr } = (error ?? {}) as { stderr?: unknown };
  if (typeof stderr === "string" && stderr.trim() !== "") {
    return stderr.trim();
  }
  return error instanceof Error ? error.message : String(error);
}
