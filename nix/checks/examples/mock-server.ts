import { appendFileSync } from "node:fs";
import { createServer, type IncomingMessage } from "node:http";

type Stored = { body: Buffer; headers: Record<string, string> };

const [port, owner, runners, runnerStatus] = [
  Number(process.argv[2]),
  process.argv[3] ?? "",
  Number(process.argv[4] ?? 0),
  process.argv[5] ?? "online",
];
const artifacts = new Map<string, Stored>();
const recentRun = process.env.MOCK_RECENT_RUN;
const durationMs = Number(process.env.MOCK_DURATION_MS ?? 100);
const requests = process.env.MOCK_LOG;

const runner = (id: number) => ({
  id,
  name: `orbit-${id}`,
  os: "linux",
  status: runnerStatus,
  busy: false,
  labels: ["self-hosted", "Linux", "X64", "orbit"].map((name, index) => ({
    id: index + 1,
    name,
    type: index < 3 ? "read-only" : "custom",
  })),
});

const readBody = async (request: IncomingMessage) => {
  const chunks: Buffer[] = [];
  for await (const chunk of request) chunks.push(chunk as Buffer);
  return Buffer.concat(chunks);
};

const server = createServer(async (request, response) => {
  const url = new URL(request.url ?? "/", "http://mock");
  const path = url.pathname;
  const send = (status: number, body: unknown = {}) => {
    response.statusCode = status;
    response.setHeader("content-type", "application/json");
    response.end(request.method === "HEAD" ? undefined : JSON.stringify(body));
  };

  if (requests && !path.startsWith("/v8/"))
    appendFileSync(requests, `${request.method} ${path}\n`);
  const hash = path.match(/^\/v8\/artifacts\/([^/]+)$/)?.[1];
  const body = await readBody(request);
  if (path === "/v8/artifacts/status") return send(200, { status: "enabled" });
  if (path === "/v8/artifacts/events") return send(200);
  if (path === "/v8/artifacts" && request.method === "POST") {
    const { hashes } = JSON.parse(body.toString()) as { hashes: string[] };
    return send(
      200,
      Object.fromEntries(
        hashes.map((name) => [
          name,
          artifacts.has(name)
            ? {
                size: artifacts.get(name)?.body.length,
                taskDurationMs: durationMs,
                tag: "",
              }
            : null,
        ]),
      ),
    );
  }
  if (hash && request.method === "PUT") {
    const headers: Record<string, string> = {};
    for (const name of ["x-artifact-duration", "x-artifact-tag"]) {
      const value = request.headers[name];
      if (typeof value === "string") headers[name] = value;
    }
    artifacts.set(hash, { body, headers });
    return send(201, hash);
  }
  const stored = hash ? artifacts.get(hash) : undefined;
  if (hash && (request.method === "GET" || request.method === "HEAD")) {
    if (!stored) return send(404);
    for (const [name, value] of Object.entries(stored.headers))
      response.setHeader(name, value);
    response.setHeader("content-length", stored.body.length);
    response.end(request.method === "HEAD" ? undefined : stored.body);
    return;
  }
  if (/\/actions\/workflows\/[^/]+\/runs$/.test(path)) {
    const pushed = recentRun && url.searchParams.get("event") === "push";
    const runs = pushed
      ? [
          {
            id: Number(recentRun),
            run_attempt: 1,
            head_repository: { full_name: `${owner}/example` },
            updated_at: "2026-01-01T00:00:00Z",
          },
        ]
      : [];
    return send(200, { total_count: runs.length, workflow_runs: runs });
  }
  const runId = path.match(/\/actions\/runs\/(\d+)$/)?.[1];
  if (runId && request.method === "GET")
    return send(200, {
      id: Number(runId),
      run_attempt: 1,
      head_repository: { full_name: `${owner}/example` },
      updated_at: "2026-01-01T00:00:00Z",
    });
  if (/\/actions\/runs\/\d+\/cancel$/.test(path)) return send(202);
  if (path === `/orgs/${owner}/actions/runner-groups`) {
    return send(200, {
      total_count: 1,
      runner_groups: [{ id: 7, name: "orbit", inherited: false }],
    });
  }
  if (path === `/orgs/${owner}/actions/runner-groups/7/runners`) {
    const list = Array.from({ length: runners }, (_, index) =>
      runner(index + 1),
    );
    return send(200, { total_count: list.length, runners: list });
  }
  console.error("mock-server: unhandled", request.method, request.url);
  return send(404, { message: "Not Found" });
});

server.listen(port, "127.0.0.1");
