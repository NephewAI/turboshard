import { execFileSync } from "node:child_process";

const tool = (name) => execFileSync(name, { encoding: "utf8" }).trim();

console.log(
  `CONTRACT task.env.composite=${process.env.CONTRACT_COMPOSITE_ENV}`,
);
console.log(`CONTRACT task.env.js=${process.env.CONTRACT_JS_ENV}`);
console.log(`CONTRACT task.path.composite=${tool("contract-composite")}`);
console.log(`CONTRACT task.path.js=${tool("contract-js")}`);
