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

/** What the extension was doing when something went wrong. */
export type Task = "files" | "generate" | "commit" | "other";

/** The JSON that `commit-roast --json "<message>"` prints. */
export interface Verdict {
  /** Null if Git wrote the message, such as for a merge. */
  score: number | null;
  roast: string;
  problems: string[];
  suggestion: string | null;
}

export const THEMES = ["auto", "ember", "ocean", "forest", "candy"] as const;
export type Theme = (typeof THEMES)[number];

export const SPICE_LEVELS = ["mild", "medium", "savage"] as const;
export type Spice = (typeof SPICE_LEVELS)[number];

export interface Settings {
  theme: Theme;
  /** Empty if the theme decides. */
  accentColor: string;
  spice: Spice;
}

export type ToPanel =
  | { type: "settings"; settings: Settings }
  /**
   * `files` is null if there is no repository. `repository` is its name if there
   * are several, so it is clear where a commit goes.
   */
  | { type: "files"; files: ChangedFile[] | null; repository: string | null }
  | { type: "generated"; message: string | null }
  /** `message` is the text that was judged, to recognise an old answer. */
  | { type: "verdict"; message: string; verdict: Verdict }
  | { type: "used" }
  | { type: "committing" }
  | { type: "committed" }
  | { type: "error"; during: Task; text: string };

export type FromPanel =
  | { type: "ready" }
  | { type: "generate" }
  | { type: "judge"; message: string }
  | { type: "use"; message: string }
  | { type: "commit"; message: string }
  | { type: "openSourceControl" }
  | { type: "setTheme"; theme: Theme }
  | { type: "setAccentColor"; color: string }
  | { type: "setSpice"; spice: Spice };
