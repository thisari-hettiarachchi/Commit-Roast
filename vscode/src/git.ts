// The small part of the API of the built-in Git extension that is used here.
// See https://github.com/microsoft/vscode/blob/main/extensions/git/src/api/git.d.ts

import type { Event, Uri } from "vscode";

export interface Repository {
  readonly rootUri: Uri;
  readonly inputBox: { value: string };
  readonly state: { readonly onDidChange: Event<void> };
  readonly ui: { readonly selected: boolean; readonly onDidChange: Event<void> };
  /** Commits the staged files, and runs the hooks of the repository. */
  commit(message: string): Promise<void>;
}

export interface GitApi {
  readonly git: { readonly path: string };
  readonly repositories: Repository[];
  readonly onDidOpenRepository: Event<Repository>;
  readonly onDidCloseRepository: Event<Repository>;
}

export interface GitExtension {
  readonly enabled: boolean;
  getAPI(version: 1): GitApi;
}
