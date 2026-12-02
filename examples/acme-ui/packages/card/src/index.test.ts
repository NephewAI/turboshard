import assert from "node:assert/strict";
import { test } from "node:test";
import { renderCard } from "./index.js";

test("a card holds its title and its action button", () => {
  const html = renderCard("Plan", "Ten seats", "Upgrade");
  assert.match(html, /<h2>Plan<\/h2>/);
  assert.match(html, /<button [^>]*>Upgrade<\/button>/);
});
