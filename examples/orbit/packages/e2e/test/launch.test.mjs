import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { after, before, test } from "node:test";
import { chromium } from "playwright";

const page = readFileSync(new URL("../../web/dist/index.html", import.meta.url));
const server = createServer((_request, response) => response.end(page));
let browser;

before(async () => {
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  browser = await chromium.launch();
});

after(async () => {
  await browser?.close();
  server.close();
});

test("the launch page renders its countdown in a real browser", async () => {
  const tab = await browser.newPage();
  await tab.goto(`http://127.0.0.1:${server.address().port}`);
  assert.equal(await tab.locator("h1").textContent(), "Orbit v2");
  assert.equal(await tab.locator("p").textContent(), "Launching in 3 days");
});
