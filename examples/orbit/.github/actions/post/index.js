// The main run notes the command; the post run runs it.
const { execFileSync } = require("node:child_process");
const { appendFileSync } = require("node:fs");

if (process.env.STATE_registered) {
  execFileSync("bash", ["-c", process.env.INPUT_RUN], { stdio: "inherit" });
} else {
  appendFileSync(process.env.GITHUB_STATE, "registered=true\n");
}
