// Evaluates GitHub expressions for turboshard: a JSON line in, one out.
import { createHash } from "node:crypto";
import { globSync, readFileSync, statSync } from "node:fs";
import { relative, resolve } from "node:path";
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

type Status = "success" | "failure" | "cancelled";
type Mode = "condition" | "interpolate";
type Functions = Map<string, FunctionDefinition>;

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

function hashBytes(bytes: Uint8Array): Buffer {
  return createHash("sha256").update(bytes).digest();
}

// A SHA-256 over the SHA-256 of each match in sorted order, as GitHub does.
function hashFiles(
  workspace: string,
  patterns: data.ExpressionData[],
): data.StringData {
  const root = resolve(workspace);
  const found = new Set<string>();

  for (const pattern of patterns.map((each) => each.coerceString())) {
    const negated = pattern.startsWith("!");
    const matches = globSync(negated ? pattern.slice(1) : pattern, {
      cwd: root,
    })
      .map((file) => resolve(root, file))
      .filter((file) => !relative(root, file).startsWith(".."))
      .filter((file) => statSync(file).isFile());
    for (const file of matches) {
      if (negated) found.delete(file);
      else found.add(file);
    }
  }

  const digests = [...found]
    .sort()
    .map((file) => hashBytes(readFileSync(file)));
  const total = digests.length
    ? hashBytes(Buffer.concat(digests)).toString("hex")
    : "";
  return new data.StringData(total);
}

function buildFunctions(request: Request): Functions {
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
    call: (...patterns) => hashFiles(request.workspace, patterns),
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

function interpolateText(request: Request): string {
  const functions = buildFunctions(request);
  // A `}}` inside a quoted string doesn't close the expression.
  return request.text.replace(
    /\$\{\{((?:'[^']*'|[^'])*?)\}\}/gs,
    (_match, inner: string) => {
      const expr = parseExpression(inner.trim(), functions);
      return evaluateExpression(expr, request, functions).coerceString();
    },
  );
}

// The runner's `if:` rules: a lone wrapper is stripped, mixed text is
// interpolated, and success() is implied unless a status function appears.
function judgeCondition(request: Request): boolean {
  const lone = request.text.trim().match(/^\$\{\{(.*)\}\}$/s);
  if (!lone && request.text.includes("${{"))
    return interpolateText(request) !== "";

  const functions = buildFunctions(request);
  const expr = parseExpression((lone?.[1] ?? request.text).trim(), functions);
  if (!callsStatusFunction(expr) && request.status !== "success") return false;
  return truthy(evaluateExpression(expr, request, functions));
}

function answerRequest(line: string): string {
  try {
    const request: Request = JSON.parse(line);
    const ok =
      request.mode === "condition"
        ? judgeCondition(request)
        : interpolateText(request);
    return JSON.stringify({ ok });
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    return JSON.stringify({ error: reason });
  }
}

createInterface({ input: process.stdin }).on("line", function (line) {
  process.stdout.write(answerRequest(line) + "\n");
});
