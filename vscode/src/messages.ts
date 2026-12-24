// What the extension and the panel send to each other.

export interface ChangedFile {
  path: string;
  change: "added" | "modified" | "deleted" | "renamed";
}

/** A place that seems to hold a key or password. It never has the secret itself. */
export interface Secret {
  path: string;
  /** Null if the whole file is the problem. */
  line: number | null;
  kind: string;
}

/** The types that the program knows, with the most common ones first. */
export const COMMIT_TYPES = [
  "feat",
  "fix",
  "refactor",
  "docs",
  "test",
  "chore",
  "perf",
  "style",
  "build",
  "ci",
  "revert",
] as const;
export type CommitType = (typeof COMMIT_TYPES)[number];

/** What the files cannot say about a change. */
export interface Hints {
  /** Null to let the program guess. */
  type: CommitType | null;
  /** Empty if the user gave no reason. */
  why: string;
}

/** One of the commits that the staged files could be split into. */
export interface Part {
  message: string;
  files: string[];
  /** The files, and where moved files were before. */
  paths: string[];
}

/** The JSON that `commit-roast generate --json` prints. */
export interface Generated {
  message: string | null;
  files: ChangedFile[];
  secrets: Secret[];
  /** Empty if one commit is fine. */
  parts: Part[];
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

/** Says where a secret is, such as "src/api.ts:12: GitHub token". */
export function describeSecret({ path, line, kind }: Secret): string {
  return line === null ? `${path}: ${kind}` : `${path}:${line}: ${kind}`;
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
  | {
      type: "files";
      files: ChangedFile[] | null;
      secrets: Secret[];
      parts: Part[];
      repository: string | null;
    }
  | { type: "generated"; message: string | null }
  /** `message` is the text that was judged, to recognise an old answer. */
  | { type: "verdict"; message: string; verdict: Verdict }
  | { type: "used" }
  | { type: "committing" }
  | { type: "committed" }
  /** The user chose not to commit after a warning. */
  | { type: "notCommitted" }
  | { type: "error"; during: Task; text: string };

export type FromPanel =
  | { type: "ready"; hints: Hints }
  | { type: "generate"; hints: Hints }
  /** Updates the messages of the suggested commits. */
  | { type: "hints"; hints: Hints }
  | { type: "judge"; message: string }
  | { type: "use"; message: string }
  /** `paths` is null to commit every staged file. */
  | { type: "commit"; message: string; paths: string[] | null }
  | { type: "openSourceControl" }
  | { type: "setTheme"; theme: Theme }
  | { type: "setAccentColor"; color: string }
  | { type: "setSpice"; spice: Spice };
