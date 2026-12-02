import assert from "node:assert/strict";
import { test } from "node:test";
import { renderButton } from "./index.js";

test("a button carries its label and variant color", () => {
  assert.equal(
    renderButton("Save", "danger"),
    '<button style="background:#dc2626;padding:8px">Save</button>',
  );
});
