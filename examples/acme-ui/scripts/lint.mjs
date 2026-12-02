// Checks each directory's TypeScript for tabs, trailing spaces and console.log.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const problems = process.argv.slice(2).flatMap((directory) =>
  readdirSync(directory, { recursive: true })
    .filter((name) => name.endsWith(".ts") || name.endsWith(".mjs"))
    .flatMap((name) => {
      const file = join(directory, name);
      return readFileSync(file, "utf8")
        .split("\n")
        .flatMap((line, index) =>
          [
            [/\t/, "tab"],
            [/ +$/, "trailing space"],
            [/console\.log/, "console.log"],
          ]
            .filter(([pattern]) => pattern.test(line))
            .map(([, what]) => `${file}:${index + 1}: ${what}`),
        );
    }),
);

problems.forEach((problem) => console.error(problem));
process.exit(problems.length === 0 ? 0 : 1);
