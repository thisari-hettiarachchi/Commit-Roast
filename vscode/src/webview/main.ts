// Runs inside the panel. It only draws, and asks the extension to do the work.

import {
  type ChangedFile,
  describeSecret,
  type FromPanel,
  type Settings,
  type Secret,
  SPICE_LEVELS,
  type Spice,
  THEMES,
  type Theme,
  type ToPanel,
  type Verdict,
} from "../messages.ts";
import { textColorOn } from "../settings.ts";

interface SavedState {
  message: string;
}

declare function acquireVsCodeApi(): {
  postMessage(message: FromPanel): void;
  getState(): SavedState | undefined;
  setState(state: SavedState): void;
};

const THEME_NAMES: Record<Theme, string> = {
  auto: "Auto",
  ember: "Ember",
  ocean: "Ocean",
  forest: "Forest",
  candy: "Candy",
};

const SPICE_NAMES: Record<Spice, string> = {
  mild: "Mild",
  medium: "Medium",
  savage: "Savage",
};

/** How long to wait after a key press before asking for a score. */
const JUDGE_DELAY = 250;

const CHANGE_LETTERS = { added: "A", modified: "M", deleted: "D", renamed: "R" } as const;

const vscode = acquireVsCodeApi();

/** Creates an element. Text is never read as HTML, so file names are safe. */
function element<Tag extends keyof HTMLElementTagNameMap>(
  tag: Tag,
  properties: Partial<HTMLElementTagNameMap[Tag]> = {},
  ...children: (Node | string)[]
): HTMLElementTagNameMap[Tag] {
  const node = Object.assign(document.createElement(tag), properties);
  node.append(...children);
  return node;
}

// Files

let hasFiles = false;
const repositoryName = element("span", { className: "count" });
const fileCount = element("span", { className: "count" });
const fileList = element("ul", { className: "files" });
const emptyText = element("p");
const openSourceControl = element("button", {
  type: "button",
  className: "secondary",
  textContent: "Open Source Control",
  onclick: () => vscode.postMessage({ type: "openSourceControl" }),
});
const empty = element("div", { className: "empty" }, emptyText, openSourceControl);

const secretList = element("ul");
const secretWarning = element(
  "div",
  { className: "warning", hidden: true },
  element("strong", { textContent: "Possible secrets" }),
  secretList,
  element("p", { textContent: "Unstage these, or move the secret out of the code." }),
);
secretWarning.setAttribute("role", "status");

function showSecrets(secrets: Secret[]): void {
  secretWarning.hidden = secrets.length === 0;
  secretList.replaceChildren(
    ...secrets.map((secret) => element("li", { textContent: describeSecret(secret) })),
  );
}

function showFiles(files: ChangedFile[] | null, repository: string | null): void {
  const count = files?.length ?? 0;
  hasFiles = count > 0;
  fileCount.textContent = hasFiles ? String(count) : "";
  fileList.hidden = !hasFiles;
  empty.hidden = hasFiles;
  repositoryName.textContent = repository === null ? "" : `in ${repository}`;
  updateButtons();
  openSourceControl.hidden = files === null;
  emptyText.textContent =
    files === null
      ? "Open a folder that has a Git repository to get started."
      : "Nothing is staged yet. Press + next to a file in Source Control to stage it.";
  fileList.replaceChildren(...(files ?? []).map(fileRow));
}

function fileRow({ path, change }: ChangedFile): HTMLLIElement {
  const end = path.lastIndexOf("/") + 1;
  const letter = element("span", {
    className: `change ${change}`,
    textContent: CHANGE_LETTERS[change],
    title: change,
  });
  letter.setAttribute("aria-label", change);
  return element(
    "li",
    { title: path },
    letter,
    element("span", { className: "name", textContent: path.slice(end) }),
    element("span", { className: "folder", textContent: path.slice(0, Math.max(end - 1, 0)) }),
  );
}

// Message

const generate = element("button", {
  type: "button",
  className: "primary",
  textContent: "Generate message",
  disabled: true,
  onclick: () => {
    setBusy(true);
    vscode.postMessage({ type: "generate" });
  },
});

const message = element("textarea", {
  id: "message",
  rows: 3,
  placeholder: "Your message appears here. You can edit it.",
  value: vscode.getState()?.message ?? "",
  oninput: () => {
    messageChanged();
    showNotice("");
  },
});

const notice = element("p", { className: "notice", hidden: true });
notice.setAttribute("role", "status");

const use = element("button", {
  type: "button",
  className: "secondary",
  textContent: "Use",
  title: "Copy the message to Source Control",
  onclick: () => vscode.postMessage({ type: "use", message: message.value.trim() }),
});

const commit = element("button", {
  type: "button",
  className: "secondary",
  textContent: "Commit",
  title: "Commit the staged files with this message",
  onclick: () => {
    setCommitting(true);
    showNotice("");
    vscode.postMessage({ type: "commit", message: message.value.trim() });
  },
});

let isCommitting = false;

/** Nothing can change while Git works, so a commit cannot start twice. */
function setCommitting(committing: boolean): void {
  isCommitting = committing;
  commit.textContent = committing ? "Committing..." : "Commit";
  message.readOnly = committing;
  updateButtons();
}

function updateButtons(): void {
  const isEmpty = message.value.trim() === "";
  generate.disabled = !hasFiles || isCommitting;
  use.disabled = isEmpty || isCommitting;
  commit.disabled = isEmpty || !hasFiles || isCommitting;
}

function messageChanged(): void {
  vscode.setState({ message: message.value });
  updateButtons();
  judgeSoon();
}

// Score and roast

const score = element("strong");
const roast = element("p");
roast.setAttribute("role", "status");
const problems = element("ul");
const suggestion = element("code");
const useSuggestion = element("button", {
  type: "button",
  className: "link",
  textContent: "Use this first line",
  onclick: () => {
    // Keeps the list below the first line.
    message.value = message.value.replace(/^\s*.*/, () => suggestion.textContent ?? "");
    messageChanged();
    message.focus();
  },
});
const better = element("div", { className: "better" }, suggestion, useSuggestion);
const verdict = element(
  "div",
  { className: "verdict", hidden: true },
  score,
  roast,
  problems,
  better,
);

let judgeTimer: number | undefined;
/** What the roast on screen is about, so it does not change with every key. */
let roastedFor = "";

function judgeSoon(): void {
  clearTimeout(judgeTimer);
  judgeTimer = undefined;
  if (message.value.trim() === "") {
    verdict.hidden = true;
    roastedFor = "";
    return;
  }
  judgeTimer = setTimeout(() => {
    judgeTimer = undefined;
    vscode.postMessage({ type: "judge", message: message.value });
  }, JUDGE_DELAY);
}

function showVerdict(judged: string, result: Verdict): void {
  // A newer question is on its way, so this answer is already old.
  if (judged !== message.value || judgeTimer !== undefined) {
    return;
  }
  // A good message needs no comment.
  if (result.problems.length === 0) {
    verdict.hidden = true;
    roastedFor = "";
    return;
  }
  const about = JSON.stringify([result.score, result.problems]);
  if (about !== roastedFor) {
    roast.textContent = result.roast;
    roastedFor = about;
  }
  score.textContent = result.score === null ? "" : `${result.score}/10`;
  score.hidden = result.score === null;
  problems.replaceChildren(
    ...result.problems.map((problem) => element("li", { textContent: problem })),
  );
  suggestion.textContent = result.suggestion;
  better.hidden = result.suggestion === null;
  verdict.hidden = false;
}

function setBusy(busy: boolean): void {
  generate.classList.toggle("busy", busy);
  generate.setAttribute("aria-busy", String(busy));
}

/** True if the notice is about the file list, so a fresh list clears it. */
let isFilesNotice = false;

function showNotice(text: string): void {
  isFilesNotice = false;
  notice.textContent = text;
  notice.hidden = text === "";
}

function showGenerated(text: string | null): void {
  setBusy(false);
  if (text === null) {
    showNotice("No good message for these files. Write a few words yourself.");
    return;
  }
  showNotice("");
  message.value = text;
  roastedFor = "";
  messageChanged();
  message.focus();
}

// Settings

const themeInputs = THEMES.map((theme) =>
  element("input", {
    type: "radio",
    name: "theme",
    value: theme,
    onchange: () => vscode.postMessage({ type: "setTheme", theme }),
  }),
);

const themes = element(
  "fieldset",
  { className: "themes" },
  element("legend", { textContent: "Theme" }),
  ...themeInputs.map((input) => {
    const theme = input.value as Theme;
    const swatch = element("span", { className: "swatch" });
    swatch.dataset.theme = theme;
    return element("label", {}, input, swatch, THEME_NAMES[theme]);
  }),
);

const accent = element("input", {
  type: "color",
  id: "accent",
  // "change" fires once the colour is chosen, and "input" while it moves.
  oninput: () => applyAccent(accent.value),
  onchange: () => vscode.postMessage({ type: "setAccentColor", color: accent.value }),
});

const resetAccent = element("button", {
  type: "button",
  className: "link",
  textContent: "Reset",
  onclick: () => vscode.postMessage({ type: "setAccentColor", color: "" }),
});

const spice = element(
  "select",
  {
    id: "spice",
    onchange: () => vscode.postMessage({ type: "setSpice", spice: spice.value as Spice }),
  },
  ...SPICE_LEVELS.map((value) => element("option", { value, textContent: SPICE_NAMES[value] })),
);

function applyAccent(color: string): void {
  const { style } = document.body;
  if (color === "") {
    style.removeProperty("--custom-accent");
    style.removeProperty("--custom-on-accent");
  } else {
    style.setProperty("--custom-accent", color);
    style.setProperty("--custom-on-accent", textColorOn(color));
  }
}

let spiceOnScreen: Spice | undefined;

function showSettings({ theme, accentColor, spice: level }: Settings): void {
  spice.value = level;
  if (level !== spiceOnScreen) {
    spiceOnScreen = level;
    // A new level needs a new roast.
    roastedFor = "";
    judgeSoon();
  }
  document.body.dataset.theme = theme;
  for (const input of themeInputs) {
    input.checked = input.value === theme;
  }
  applyAccent(accentColor);
  resetAccent.hidden = accentColor === "";
  accent.value = accentColor || currentAccent();
}

/** Reads the colour that is on screen, as the #rrggbb that the input needs. */
function currentAccent(): string {
  const parts = getComputedStyle(generate).backgroundColor.match(/\d+(\.\d+)?/g) ?? [];
  const hex = parts
    .slice(0, 3)
    .map((part) => Math.round(Number(part)).toString(16).padStart(2, "0"))
    .join("");
  return hex.length === 6 ? `#${hex}` : "#000000";
}

// Page

document
  .getElementById("panel")
  ?.append(
    element(
      "section",
      {},
      element("h2", {}, "Staged files", fileCount, repositoryName),
      fileList,
      empty,
      secretWarning,
    ),
    element(
      "section",
      {},
      generate,
      element("label", { htmlFor: "message", textContent: "Message" }),
      message,
      element("div", { className: "actions" }, use, commit),
      notice,
      verdict,
    ),
    element(
      "details",
      {},
      element("summary", { textContent: "Settings" }),
      themes,
      element(
        "div",
        { className: "setting" },
        element("label", { htmlFor: "accent", textContent: "Accent colour" }),
        accent,
        resetAccent,
      ),
      element(
        "div",
        { className: "setting" },
        element("label", { htmlFor: "spice", textContent: "Spice level" }),
        spice,
      ),
    ),
  );

window.addEventListener("message", (event: MessageEvent<ToPanel>) => {
  switch (event.data.type) {
    case "settings":
      showSettings(event.data.settings);
      break;
    case "files":
      showFiles(event.data.files, event.data.repository);
      showSecrets(event.data.secrets);
      if (isFilesNotice) {
        showNotice("");
      }
      judgeSoon();
      break;
    case "generated":
      showGenerated(event.data.message);
      break;
    case "verdict":
      showVerdict(event.data.message, event.data.verdict);
      break;
    case "used":
      showNotice("Copied to Source Control.");
      break;
    case "committing":
      setCommitting(true);
      break;
    case "committed":
      setCommitting(false);
      message.value = "";
      messageChanged();
      showNotice("Committed.");
      break;
    case "notCommitted":
      setCommitting(false);
      break;
    case "error":
      if (event.data.during === "generate") {
        setBusy(false);
      } else if (event.data.during === "commit") {
        setCommitting(false);
      }
      showNotice(`Something went wrong: ${event.data.text}`);
      isFilesNotice = event.data.during === "files";
      break;
  }
});

showFiles([], null);
vscode.postMessage({ type: "ready" });
