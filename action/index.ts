// Replaces this process with the bundled turboshard binary.
import { join } from "node:path";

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

function requireSupported(platform: string, arch: string): void {
  if (platform !== "linux" || (arch !== "x64" && arch !== "arm64")) {
    failLaunch(
      `no turboshard build for ${platform} ${arch}; use Linux x64 or arm64`,
    );
  }
}

function requireExecve(): NonNullable<typeof process.execve> {
  if (process.execve === undefined) {
    failLaunch("this Node has no process.execve; it needs 24.0 or later");
  }

  return process.execve;
}

function chooseBinary(arch: string): string {
  return join(ACTION_DIR, "bin", `linux-${arch}`, "turboshard");
}

function launchBinary(): void {
  requireSupported(process.platform, process.arch);
  const execve = requireExecve();
  const binary = chooseBinary(process.arch);

  // The binary runs expressions through this Node and the helper beside us.
  const env = {
    ...process.env,
    TURBOSHARD_NODE: process.execPath,
    TURBOSHARD_ACTION_DIR: ACTION_DIR,
  };

  execve(binary, [binary], env);
}

try {
  launchBinary();
} catch (error) {
  const reason = error instanceof Error ? error.message : String(error);
  failLaunch(`couldn't start turboshard: ${reason}`);
}
