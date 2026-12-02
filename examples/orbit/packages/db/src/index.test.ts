import assert from "node:assert/strict";
import { after, test } from "node:test";
import pg from "pg";
import { listLaunches, saveLaunch } from "./index.js";

// The connection comes from PGHOST, PGUSER and PGDATABASE, which the postgres setup exports.
const pool = new pg.Pool();
after(() => pool.end());

test("a saved launch is listed once under its slug", async () => {
  await pool.query("drop table if exists launches");
  await saveLaunch(pool, "Orbit v2");
  await saveLaunch(pool, "Orbit v2");
  assert.deepEqual(await listLaunches(pool), ["orbit-v2"]);
});
