const { appendFileSync, chmodSync, mkdirSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");

if (process.env.STATE_started) {
  const onPath = (process.env.PATH || "").includes("contract-js");
  console.log(
    `CONTRACT post.js state=${process.env.STATE_started} ` +
      `env=${process.env.CONTRACT_JS_ENV} path=${onPath}`,
  );
} else {
  const who = process.env.INPUT_WHO;
  const dir = join(process.env.RUNNER_TEMP, "contract-js", "bin");
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "contract-js"), "#!/bin/sh\necho js-tool\n");
  chmodSync(join(dir, "contract-js"), 0o755);
  appendFileSync(process.env.GITHUB_OUTPUT, `result=${who}-js\n`);
  appendFileSync(process.env.GITHUB_ENV, `CONTRACT_JS_ENV=${who}\n`);
  appendFileSync(process.env.GITHUB_PATH, `${dir}\n`);
  appendFileSync(process.env.GITHUB_STATE, `started=${who}\n`);
  console.log(`CONTRACT main.js who=${who}`);
  console.log(`CONTRACT action.js id=${process.env.GITHUB_ACTION}`);
}
