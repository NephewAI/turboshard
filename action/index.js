// Installs the turboshard build, then starts it with the job's environment.
const { spawnSync } = require("node:child_process");
const path = require("node:path");

const install = spawnSync("bash", [path.join(__dirname, "install.sh")], {
  encoding: "utf8",
  stdio: ["inherit", "pipe", "inherit"],
});
if (install.status !== 0) {
  process.stdout.write(install.stdout);
  process.exit(install.status ?? 1);
}
const lines = install.stdout.trimEnd().split("\n");
const bin = lines.pop();
if (lines.length) console.log(lines.join("\n"));
process.exit(spawnSync(bin, { stdio: "inherit" }).status ?? 1);
