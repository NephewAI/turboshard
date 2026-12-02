import { execFileSync } from "node:child_process";
import { appendFileSync } from "node:fs";

function runRegistered(command: string): void {
  execFileSync("bash", ["-c", command], { stdio: "inherit" });
}

function registerPost(): void {
  appendFileSync(process.env["GITHUB_STATE"] ?? "", "registered=true\n");
}

if (process.env["STATE_registered"]) runRegistered(process.env["INPUT_RUN"] ?? "");
else registerPost();
