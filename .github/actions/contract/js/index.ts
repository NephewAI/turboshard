import { appendFileSync, chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

function requireEnv(name: string): string {
  const value = process.env[name];
  if (value === undefined) throw new Error(`${name} is not set`);
  return value;
}

function reportPost(started: string): void {
  const onPath = (process.env["PATH"] ?? "").includes("contract-js");
  console.log(
    `CONTRACT post.js state=${started} ` + `env=${process.env["CONTRACT_JS_ENV"]} path=${onPath}`,
  );
}

function writeEffects(who: string): void {
  const dir = join(requireEnv("RUNNER_TEMP"), "contract-js", "bin");
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "contract-js"), "#!/bin/sh\necho js-tool\n");
  chmodSync(join(dir, "contract-js"), 0o755);

  appendFileSync(requireEnv("GITHUB_OUTPUT"), `result=${who}-js\n`);
  appendFileSync(requireEnv("GITHUB_ENV"), `CONTRACT_JS_ENV=${who}\n`);
  appendFileSync(requireEnv("GITHUB_PATH"), `${dir}\n`);
  appendFileSync(requireEnv("GITHUB_STATE"), `started=${who}\n`);

  console.log(`CONTRACT main.js who=${who}`);
  console.log(`CONTRACT action.js id=${process.env["GITHUB_ACTION"]}`);
}

const started = process.env["STATE_started"];
if (started) reportPost(started);
else writeEffects(requireEnv("INPUT_WHO"));
