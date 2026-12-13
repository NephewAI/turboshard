// Evaluates GitHub expressions for turboshard: a JSON line in, one out.
import { resolve } from "node:path";
import { createInterface } from "node:readline";
import { Evaluator, Lexer, Parser, data } from "@actions/expressions";
import type { FunctionDefinition } from "@actions/expressions/funcs/info";
import { TokenType } from "@actions/expressions/lexer";
import { truthy } from "@actions/expressions/result";
import { hashFiles } from "@actions/glob";

interface Request {
  mode: "condition" | "interpolate";
  text: string;
  status: "success" | "failure" | "cancelled";
  workspace: string;
  contexts: Record<string, unknown>;
}

const STATUS_FUNCTIONS = ["success", "failure", "cancelled", "always"];
const CONTEXT_NAMES = [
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

// A `}}` inside a quoted string doesn't close the expression.
const WRAPPED = /\$\{\{((?:'[^']*'|[^'])*?)\}\}/gs;

// hashFiles is async and the evaluator isn't, so evaluation reruns until
// every pattern it asked for has been hashed.
async function evaluateExpression(
  text: string,
  request: Request,
): Promise<data.ExpressionData> {
  const hashes = new Map<string, string>();
  const missing = new Set<string>();
  const statusFunctions = STATUS_FUNCTIONS.map((name): FunctionDefinition => {
    const holds = name === "always" || name === request.status;
    return {
      name,
      minArgs: 0,
      maxArgs: 0,
      call: () => new data.BooleanData(holds),
    };
  });
  const hashFunction: FunctionDefinition = {
    name: "hashfiles",
    minArgs: 1,
    maxArgs: Infinity,
    call: (...args) => {
      const patterns = args.map((arg) => arg.coerceString()).join("\n");
      const hash = hashes.get(patterns);
      if (hash === undefined) missing.add(patterns);
      return new data.StringData(hash ?? "");
    },
  };
  const functions = [...statusFunctions, hashFunction];
  const tokens = new Lexer(text).lex().tokens;
  const expr = new Parser(tokens, CONTEXT_NAMES, functions).parse();
  const empty = Object.fromEntries(CONTEXT_NAMES.map((name) => [name, {}]));
  const given = {
    ...empty,
    ...request.contexts,
    job: { status: request.status },
  };
  const contexts = JSON.parse(JSON.stringify(given), data.reviver);
  const byName = new Map(functions.map((each) => [each.name, each]));
  const workspace = resolve(request.workspace);
  for (;;) {
    missing.clear();
    const value = new Evaluator(expr, contexts, byName).evaluate();
    if (missing.size === 0) return value;
    // Relative patterns match from the working directory, as on the runner.
    process.chdir(workspace);
    for (const patterns of missing)
      hashes.set(patterns, await hashFiles(patterns, workspace));
  }
}

async function interpolateText(request: Request): Promise<string> {
  const found = [...request.text.matchAll(WRAPPED)];
  const values = new Map<string, string>();
  for (const [whole, body] of found) {
    const value = await evaluateExpression((body ?? "").trim(), request);
    values.set(whole, value.coerceString());
  }
  return request.text.replace(WRAPPED, (whole) => values.get(whole) ?? "");
}

function callsStatusFunction(text: string): boolean {
  const tokens = new Lexer(text).lex().tokens;
  return tokens.some(
    (token, at) =>
      token.type === TokenType.IDENTIFIER &&
      STATUS_FUNCTIONS.includes(token.lexeme.toLowerCase()) &&
      tokens[at + 1]?.type === TokenType.LEFT_PAREN,
  );
}

// The runner's `if:` rules imply success() unless a status function appears.
// An `if:` that is more than one `${{ }}` is a string, true unless empty.
async function judgeCondition(request: Request): Promise<boolean> {
  const trimmed = request.text.trim();
  const found = [...trimmed.matchAll(WRAPPED)];
  const lone = found.length === 1 && found[0]?.[0] === trimmed;
  if (!lone && found.length > 0) return (await interpolateText(request)) !== "";

  const text = (lone ? (found[0]?.[1] ?? "") : trimmed).trim();
  if (!callsStatusFunction(text) && request.status !== "success") return false;
  return truthy(await evaluateExpression(text, request));
}

async function answerRequest(line: string): Promise<string> {
  try {
    const request: Request = JSON.parse(line);
    const ok =
      request.mode === "condition"
        ? await judgeCondition(request)
        : await interpolateText(request);
    return JSON.stringify({ ok });
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    return JSON.stringify({ error: reason });
  }
}

// @actions/glob logs workflow commands to stdout, which carries the replies.
const reply = process.stdout.write.bind(process.stdout);
process.stdout.write = process.stderr.write.bind(process.stderr);

for await (const line of createInterface({ input: process.stdin })) {
  reply((await answerRequest(line)) + "\n");
}
