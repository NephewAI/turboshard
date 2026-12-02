// Evaluates GitHub expressions for turboshard: a JSON line in, one out.
import { resolve } from "node:path";
import { createInterface } from "node:readline";
import { Evaluator, Lexer, Parser, data } from "@actions/expressions";
import type { Expr } from "@actions/expressions";
import {
  Binary,
  FunctionCall,
  Grouping,
  IndexAccess,
  Logical,
  Unary,
} from "@actions/expressions/ast";
import type { FunctionDefinition } from "@actions/expressions/funcs/info";
import { truthy } from "@actions/expressions/result";
import { hashFiles } from "@actions/glob";

type Status = "success" | "failure" | "cancelled";
type Mode = "condition" | "interpolate";
type Functions = Map<string, FunctionDefinition>;
type Hashes = Map<string, string>;

interface Request {
  mode: Mode;
  text: string;
  status: Status;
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

function joinPatterns(patterns: data.ExpressionData[]): string {
  return patterns.map((each) => each.coerceString()).join("\n");
}

function buildFunctions(request: Request, hashes: Hashes): Functions {
  const functions: Functions = new Map();

  for (const name of STATUS_FUNCTIONS) {
    const holds = name === "always" || name === request.status;
    functions.set(name, {
      name,
      minArgs: 0,
      maxArgs: 0,
      call: () => new data.BooleanData(holds),
    });
  }

  functions.set("hashfiles", {
    name: "hashfiles",
    minArgs: 1,
    maxArgs: Infinity,
    call: (...patterns) => {
      const hash = hashes.get(joinPatterns(patterns));
      if (hash === undefined) throw new Error("hashFiles can't be nested");
      return new data.StringData(hash);
    },
  });
  return functions;
}

function parseExpression(text: string, functions: Functions): Expr {
  const tokens = new Lexer(text).lex().tokens;
  return new Parser(tokens, CONTEXT_NAMES, [...functions.values()]).parse();
}

function evaluateExpression(
  expr: Expr,
  request: Request,
  functions: Functions,
): data.ExpressionData {
  const empty = Object.fromEntries(CONTEXT_NAMES.map((name) => [name, {}]));
  const given = {
    ...empty,
    ...request.contexts,
    job: { status: request.status },
  };
  const contexts = JSON.parse(JSON.stringify(given), data.reviver);
  return new Evaluator(expr, contexts, functions).evaluate();
}

function listChildren(expr: Expr): Expr[] {
  if (expr instanceof FunctionCall || expr instanceof Logical) return expr.args;
  if (expr instanceof Binary) return [expr.left, expr.right];
  if (expr instanceof IndexAccess) return [expr.expr, expr.index];
  if (expr instanceof Unary) return [expr.expr];
  if (expr instanceof Grouping) return [expr.group];
  return [];
}

function findHashCalls(expr: Expr): FunctionCall[] {
  const own =
    expr instanceof FunctionCall &&
    expr.functionName.lexeme.toLowerCase() === "hashfiles"
      ? [expr]
      : [];
  return [...own, ...listChildren(expr).flatMap(findHashCalls)];
}

// The runner's own hashFiles is async, so the evaluator gets results made ahead.
async function computeHashes(
  exprs: Expr[],
  request: Request,
): Promise<Hashes> {
  const functions = buildFunctions(request, new Map());
  const workspace = resolve(request.workspace);
  // Relative patterns match from the working directory, as on the runner.
  process.chdir(workspace);
  const entries = await Promise.all(
    exprs.flatMap(findHashCalls).map(async (call) => {
      const patterns = joinPatterns(
        call.args.map((arg) => evaluateExpression(arg, request, functions)),
      );
      return [patterns, await hashFiles(patterns, workspace)] as const;
    }),
  );
  return new Map(entries);
}

function callsStatusFunction(expr: Expr): boolean {
  const names =
    expr instanceof FunctionCall
      ? [expr.functionName.lexeme.toLowerCase()]
      : [];
  return (
    names.some((name) => STATUS_FUNCTIONS.includes(name)) ||
    listChildren(expr).some(callsStatusFunction)
  );
}

async function interpolateText(request: Request): Promise<string> {
  const parsing = buildFunctions(request, new Map());
  const parsed = [...request.text.matchAll(WRAPPED)].map((found) => ({
    found: found[0],
    expr: parseExpression((found[1] ?? "").trim(), parsing),
  }));
  const hashes = await computeHashes(
    parsed.map((each) => each.expr),
    request,
  );
  const functions = buildFunctions(request, hashes);
  const values = new Map(
    parsed.map((each) => [
      each.found,
      evaluateExpression(each.expr, request, functions).coerceString(),
    ]),
  );
  return request.text.replace(WRAPPED, (found) => values.get(found) ?? "");
}

// The runner's `if:` rules: a lone wrapper is stripped, mixed text is
// interpolated, and success() is implied unless a status function appears.
async function judgeCondition(request: Request): Promise<boolean> {
  const lone = request.text.trim().match(/^\$\{\{(.*)\}\}$/s);
  if (!lone && request.text.includes("${{"))
    return (await interpolateText(request)) !== "";

  const parsing = buildFunctions(request, new Map());
  const expr = parseExpression((lone?.[1] ?? request.text).trim(), parsing);
  if (!callsStatusFunction(expr) && request.status !== "success") return false;

  const functions = buildFunctions(
    request,
    await computeHashes([expr], request),
  );
  return truthy(evaluateExpression(expr, request, functions));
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
