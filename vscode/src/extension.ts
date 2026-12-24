import * as vscode from "vscode";
import { Engine } from "./engine.ts";
import type { GitExtension } from "./git.ts";
import { Panel } from "./panel.ts";

export async function activate(context: vscode.ExtensionContext): Promise<void> {
  const extension = vscode.extensions.getExtension<GitExtension>("vscode.git");
  const git = await extension?.activate();
  if (!git?.enabled) {
    // Without this, the view would look like it is loading forever.
    void vscode.window.showWarningMessage(
      'Commit Roast needs Git. Turn on the "git.enabled" setting, then reload the window.',
    );
    return;
  }

  const engine = new Engine(context.extensionPath);
  const panel = new Panel(context.extensionUri, engine, git.getAPI(1));
  context.subscriptions.push(
    panel,
    vscode.window.registerWebviewViewProvider(Panel.id, panel),
    vscode.commands.registerCommand("commitRoast.generate", () => panel.showAndGenerate()),
  );
}
