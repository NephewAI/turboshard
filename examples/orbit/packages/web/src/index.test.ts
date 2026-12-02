import assert from "node:assert/strict";
import { test } from "node:test";
import { renderLaunchPage } from "./index.js";

test("the page names the launch and its countdown", () => {
  const html = renderLaunchPage("Orbit v2", 3);
  assert.match(html, /<h1>Orbit v2<\/h1>/);
  assert.match(html, /Launching in 3 days/);
});
