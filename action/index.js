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
// The binary runs expressions through this Node and the helper beside us.
const env = {
  ...process.env,
  TURBOSHARD_NODE: process.execPath,
  TURBOSHARD_ACTION_DIR: __dirname,
};
process.exit(spawnSync(bin, { env, stdio: "inherit" }).status ?? 1);
