import { type Settings, SPICE_LEVELS, type Spice, THEMES, type Theme } from "./messages.ts";

export function isTheme(value: unknown): value is Theme {
  return THEMES.includes(value as Theme);
}

export function isSpice(value: unknown): value is Spice {
  return SPICE_LEVELS.includes(value as Spice);
}

/** Accepts colours such as #ff7a3d, and empty text for "no colour". */
export function isAccentColor(value: unknown): value is string {
  return typeof value === "string" && /^(#[0-9a-f]{6})?$/i.test(value);
}

/** Settings are edited by hand, so wrong values fall back to the default. */
export function readSettings(theme: unknown, accentColor: unknown, spice: unknown): Settings {
  return {
    theme: isTheme(theme) ? theme : "auto",
    accentColor: isAccentColor(accentColor) ? accentColor : "",
    spice: isSpice(spice) ? spice : "medium",
  };
}

/** Returns the text colour that is easier to read on a #rrggbb colour. */
export function textColorOn(background: string): "#000000" | "#ffffff" {
  const [red = 0, green = 0, blue = 0] = [1, 3, 5].map((start) => {
    const value = Number.parseInt(background.slice(start, start + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  const luminance = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
  // Above this, black has more contrast than white (WCAG 2).
  return luminance > 0.179 ? "#000000" : "#ffffff";
}
