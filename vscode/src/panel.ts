import { randomBytes } from "node:crypto";
import * as vscode from "vscode";
import { isAccentColor, isTheme, readAppearance } from "./appearance.ts";
import type { Engine } from "./engine.ts";
import type { GitApi, Repository } from "./git.ts";
import type { FromPanel, ToPanel } from "./messages.ts";

const REFRESH_DELAY = 200;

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
          this.sendAppearance();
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
        this.sendAppearance();
        if (this.generateWhenReady) {
          this.generateWhenReady = false;
          await this.generate();
        } else {
          await this.refresh();
        }
        break;
      case "generate":
        await this.generate();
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
    }
  }

  private async saveSetting(name: string, value: string): Promise<void> {
    try {
      await vscode.workspace
        .getConfiguration("commitRoast")
        .update(name, value, vscode.ConfigurationTarget.Global);
    } catch (error) {
      this.sendAppearance();
      this.send({ type: "error", text: textOf(error) });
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
    if (!this.isReady) {
      return;
    }
    const request = ++this.latestRequest;
    const { repositories } = this.git;
    const repository = repositories.find((each) => each.ui.selected) ?? repositories[0];
    if (!repository) {
      this.send({ type: "files", files: null });
      return;
    }

    try {
      const result = await this.engine.generate(repository.rootUri.fsPath, this.git.git.path);
      if (request === this.latestRequest) {
        this.send({ type: "files", files: result.files });
      }
      // An answer to a click is always shown, even if the files changed since.
      if (withMessage) {
        this.send({ type: "generated", message: result.message });
      }
    } catch (error) {
      this.send({ type: "error", text: textOf(error) });
    }
  }

  private sendAppearance(): void {
    const settings = vscode.workspace.getConfiguration("commitRoast");
    this.send({
      type: "appearance",
      appearance: readAppearance(settings.get("theme"), settings.get("accentColor")),
    });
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

function textOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
