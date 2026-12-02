import assert from "node:assert/strict";
import { test } from "node:test";
import { describeCountdown, toSlug } from "./index.js";

test("a slug drops punctuation and edge hyphens", () => {
  assert.equal(toSlug("  Orbit: v2 Launch! "), "orbit-v2-launch");
});

test("the countdown pluralizes its days", () => {
  assert.equal(describeCountdown(0), "Launching today");
  assert.equal(describeCountdown(1), "Launching in 1 day");
  assert.equal(describeCountdown(9), "Launching in 9 days");
});
