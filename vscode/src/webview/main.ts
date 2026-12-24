// Runs inside the panel. It only draws, and asks the extension to do the work.

import { textColorOn } from "../appearance.ts";
import {
  type Appearance,
  type ChangedFile,
  type FromPanel,
  THEMES,
  type Theme,
  type ToPanel,
} from "../messages.ts";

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

function showFiles(files: ChangedFile[] | null): void {
  const hasFiles = files !== null && files.length > 0;
  fileCount.textContent = hasFiles ? String(files.length) : "";
  fileList.hidden = !hasFiles;
  empty.hidden = hasFiles;
  generate.disabled = !hasFiles;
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
    saveMessage();
    showNotice("");
  },
});

const notice = element("p", { className: "notice", hidden: true });
notice.setAttribute("role", "status");

function saveMessage(): void {
  vscode.setState({ message: message.value });
}

function setBusy(busy: boolean): void {
  generate.classList.toggle("busy", busy);
  generate.setAttribute("aria-busy", String(busy));
}

function showNotice(text: string): void {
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
  saveMessage();
  message.focus();
}

// Appearance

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

function showAppearance({ theme, accentColor }: Appearance): void {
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

document.getElementById("panel")?.append(
  element(
    "section",
    {},
    element("h2", {}, "Staged files", fileCount),
    fileList,
    empty,
  ),
  element(
    "section",
    {},
    generate,
    element("label", { htmlFor: "message", textContent: "Message" }),
    message,
    notice,
  ),
  element(
    "details",
    {},
    element("summary", { textContent: "Appearance" }),
    themes,
    element(
      "div",
      { className: "accent" },
      element("label", { htmlFor: "accent", textContent: "Accent colour" }),
      accent,
      resetAccent,
    ),
  ),
);

window.addEventListener("message", (event: MessageEvent<ToPanel>) => {
  switch (event.data.type) {
    case "appearance":
      showAppearance(event.data.appearance);
      break;
    case "files":
      showNotice("");
      showFiles(event.data.files);
      break;
    case "generated":
      showGenerated(event.data.message);
      break;
    case "error":
      setBusy(false);
      showNotice(`Something went wrong: ${event.data.text}`);
      break;
  }
});

showFiles([]);
vscode.postMessage({ type: "ready" });
