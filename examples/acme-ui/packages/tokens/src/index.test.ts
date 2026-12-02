import assert from "node:assert/strict";
import { test } from "node:test";
import { colors, spacing } from "./index.js";

test("spacing counts in 4px steps", () => {
  assert.equal(spacing(3), "12px");
});

test("every color is a hex code", () => {
  Object.values(colors).forEach((hex) => assert.match(hex, /^#[0-9a-f]{6}$/));
});
