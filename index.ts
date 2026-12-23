// Unpacks the brotli turboshard binary and replaces this process with it.
import { createHash } from "node:crypto";
import {
  chmodSync,
  existsSync,
  readFileSync,
  renameSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { brotliDecompressSync } from "node:zlib";

const ACTION_DIR = import.meta.dirname;

function escapeMessage(message: string): string {
  return message
    .replaceAll("%", "%25")
    .replaceAll("\r", "%0D")
    .replaceAll("\n", "%0A");
}

function failLaunch(message: string): never {
  console.log(`::error title=turboshard::${escapeMessage(message)}`);
  process.exit(1);
}

function isSupported(platform: string, arch: string): boolean {
  return (
    (platform === "linux" && (arch === "x64" || arch === "arm64")) ||
    (platform === "darwin" && arch === "arm64")
  );
}

function requireSupported(platform: string, arch: string): void {
  if (!isSupported(platform, arch)) {
    failLaunch(
      `no turboshard build for ${platform} ${arch}; ` +
        "use Linux x64 or arm64, or macOS arm64",
    );
  }
}

function requireExecve(): NonNullable<typeof process.execve> {
  if (process.execve === undefined) {
    failLaunch("this Node has no process.execve; it needs 24.0 or later");
  }

  return process.execve;
}

function chooseArchive(platform: string, arch: string): string {
  return join(ACTION_DIR, "bin", `${platform}-${arch}`, "turboshard.br");
}

function readArchive(archive: string, platform: string, arch: string): Buffer {
  try {
    return readFileSync(archive);
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    return failLaunch(
      `no turboshard binary for ${platform} ${arch} at ${archive}: ${reason}`,
    );
  }
}

function unpackBinary(packed: Buffer, archive: string, target: string): void {
  let binary: Buffer;
  try {
    binary = brotliDecompressSync(packed);
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    return failLaunch(`couldn't decompress ${archive}: ${reason}`);
  }

  // Jobs share the target; a rename never shows a half-written file.
  const staged = `${target}.${process.pid}.tmp`;
  writeFileSync(staged, binary);
  chmodSync(staged, 0o755);
  renameSync(staged, target);
}

// The unpacked file is named by the archive's hash, so jobs reuse a match.
function prepareBinary(platform: string, arch: string): string {
  const archive = chooseArchive(platform, arch);
  const packed = readArchive(archive, platform, arch);
  const hash = createHash("sha256").update(packed).digest("hex").slice(0, 16);
  const target = join(
    process.env.RUNNER_TEMP ?? tmpdir(),
    `turboshard-${hash}`,
  );
  if (!existsSync(target)) {
    unpackBinary(packed, archive, target);
  }

  return target;
}

// The preload that records a task's reads; only Linux builds ship one.
function findTraceShim(platform: string, arch: string): string | undefined {
  const shim = join(ACTION_DIR, "bin", `${platform}-${arch}`, "trace-shim.so");
  return existsSync(shim) ? shim : undefined;
}

function launchBinary(): void {
  requireSupported(process.platform, process.arch);
  const execve = requireExecve();
  const binary = prepareBinary(process.platform, process.arch);

  // The binary runs expressions through this Node and the helper beside us.
  const shim = findTraceShim(process.platform, process.arch);
  const env = {
    ...process.env,
    TURBOSHARD_NODE: process.execPath,
    TURBOSHARD_ACTION_DIR: ACTION_DIR,
    ...(shim === undefined ? {} : { TURBOSHARD_TRACE_SHIM: shim }),
  };

  execve(binary, [binary], env);
}

try {
  launchBinary();
} catch (error) {
  const reason = error instanceof Error ? error.message : String(error);
  failLaunch(`couldn't start turboshard: ${reason}`);
}
