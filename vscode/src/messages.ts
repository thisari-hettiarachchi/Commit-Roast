// What the extension and the panel send to each other.

export interface ChangedFile {
  path: string;
  change: "added" | "modified" | "deleted" | "renamed";
}

/** The JSON that `commit-roast generate --json` prints. */
export interface Generated {
  message: string | null;
  files: ChangedFile[];
}

export const THEMES = ["auto", "ember", "ocean", "forest", "candy"] as const;
export type Theme = (typeof THEMES)[number];

export interface Appearance {
  theme: Theme;
  /** Empty if the theme decides. */
  accentColor: string;
}

export type ToPanel =
  | { type: "appearance"; appearance: Appearance }
  /** `files` is null if there is no repository. */
  | { type: "files"; files: ChangedFile[] | null }
  | { type: "generated"; message: string | null }
  | { type: "error"; text: string };

export type FromPanel =
  | { type: "ready" }
  | { type: "generate" }
  | { type: "openSourceControl" }
  | { type: "setTheme"; theme: Theme }
  | { type: "setAccentColor"; color: string };
