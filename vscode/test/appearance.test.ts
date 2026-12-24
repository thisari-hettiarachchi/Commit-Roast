import assert from "node:assert/strict";
import { test } from "node:test";
import { isAccentColor, readAppearance, textColorOn } from "../src/appearance.ts";

test("keeps settings that are correct", () => {
  assert.deepEqual(readAppearance("ocean", "#FF7a3d"), {
    theme: "ocean",
    accentColor: "#FF7a3d",
  });
});

test("replaces settings that are wrong", () => {
  const defaults = { theme: "auto", accentColor: "" };
  assert.deepEqual(readAppearance("neon", "red"), defaults);
  assert.deepEqual(readAppearance(undefined, 7), defaults);
});

test("accepts only full hex colours", () => {
  assert.ok(isAccentColor(""));
  assert.ok(!isAccentColor("#fff"));
  assert.ok(!isAccentColor("#ff7a3d; color: red"));
  assert.ok(!isAccentColor("#ff7a3d\n"));
});

test("picks readable text for any button colour", () => {
  assert.equal(textColorOn("#ffffff"), "#000000");
  assert.equal(textColorOn("#ffd400"), "#000000");
  assert.equal(textColorOn("#000000"), "#ffffff");
  assert.equal(textColorOn("#0000ff"), "#ffffff");
});
