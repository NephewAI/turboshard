// Evaluates GitHub expressions for turboshard, a JSON line in and one out.
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import readline from "node:readline";
import { Lexer, Parser, Evaluator, data } from "@actions/expressions";

const names = [
  "github",
  "env",
  "matrix",
  "job",
  "steps",
  "runner",
  "inputs",
  "strategy",
  "needs",
  "vars",
];
const statuses = ["success", "failure", "cancelled", "always"];
const plain = (value) =>
  JSON.parse(JSON.stringify(value, data.replacer) ?? "null");
const asString = (value) =>
  value.coerceString?.() ?? String(plain(value) ?? "");
const sha = (bytes) => crypto.createHash("sha256").update(bytes);

// A SHA-256 over the SHA-256 of each match in sorted order, as GitHub does.
const hashFiles =
  (workspace) =>
  (...patterns) => {
    const root = path.resolve(workspace);
    const outside = (file) => path.relative(root, file).startsWith("..");
    const found = new Set();
    patterns.map(asString).forEach((pattern) => {
      const negated = pattern.startsWith("!");
      fs.globSync(negated ? pattern.slice(1) : pattern, { cwd: root })
        .map((file) => path.resolve(root, file))
        .filter((file) => !outside(file) && fs.statSync(file).isFile())
        .forEach((file) => (negated ? found.delete(file) : found.add(file)));
    });
    const digests = [...found]
      .sort()
      .map((f) => sha(fs.readFileSync(f)).digest());
    const all = digests.length ? sha(Buffer.concat(digests)).digest("hex") : "";
    return new data.StringData(all);
  };

const functionsFor = ({ status, workspace }) =>
  new Map(
    [
      ...statuses.map((name) => [
        name,
        0,
        0,
        () => new data.BooleanData(name === "always" || name === status),
      ]),
      ["hashfiles", 1, Infinity, hashFiles(workspace)],
    ].map(([name, minArgs, maxArgs, call]) => [
      name,
      { name, minArgs, maxArgs, call },
    ]),
  );

const evaluate = (text, request) => {
  const functions = functionsFor(request);
  const tokens = new Lexer(text).lex().tokens;
  const expr = new Parser(tokens, names, [...functions.values()]).parse();
  const empty = {
    runner: {},
    steps: {},
    inputs: {},
    strategy: {},
    needs: {},
    vars: {},
  };
  const given = {
    ...empty,
    ...request.contexts,
    job: { status: request.status },
  };
  const contexts = JSON.parse(JSON.stringify(given), data.reviver);
  return new Evaluator(expr, contexts, functions).evaluate();
};

const interpolate = (text, request) =>
  text.replace(/\$\{\{(.*?)\}\}/gs, (_, inner) =>
    asString(evaluate(inner.trim(), request)),
  );

// The runner's `if:` rules: a lone wrapper is stripped, mixed text is
// interpolated, and success() is implied unless a status function appears.
const condition = (text, request) => {
  const lone = text.trim().match(/^\$\{\{(.*)\}\}$/s);
  if (!lone && text.includes("${{")) return interpolate(text, request) !== "";
  const body = (lone ? lone[1] : text).trim();
  const hasStatus = /\b(success|failure|cancelled|always)\s*\(/i.test(body);
  const result = evaluate(hasStatus ? body : `success() && (${body})`, request);
  return Boolean(result.coerceBoolean ? result.coerceBoolean() : plain(result));
};

const modes = {
  evaluate: (text, request) => plain(evaluate(text, request)),
  condition,
  interpolate,
};

readline.createInterface({ input: process.stdin }).on("line", (line) => {
  let reply;
  try {
    const request = JSON.parse(line);
    reply = { ok: modes[request.mode](request.text, request) };
  } catch (error) {
    reply = { error: String(error.message ?? error) };
  }
  process.stdout.write(JSON.stringify(reply) + "\n");
});
