import { writeFileSync } from "node:fs";
import { renderLaunchPage } from "./index.js";

writeFileSync(new URL("./index.html", import.meta.url), renderLaunchPage("Orbit v2", 3));
