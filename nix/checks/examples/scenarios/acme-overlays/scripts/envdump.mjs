// Prints the task's view of the variables that the overlays and env set.
import { basename } from "node:path";

const [task] = process.argv.slice(2);
const read = (name) => process.env[name] ?? "unset";
console.log(
  `envdump ${basename(process.cwd())} ${task}`,
  `LEVEL=${read("LEVEL")}`,
  `MODE=${read("MODE")}`,
  `POOL=${read("POOL")}`,
);
