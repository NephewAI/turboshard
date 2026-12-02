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

function chooseBinary(platform: string, arch: string): string {
  if (platform !== "linux" || (arch !== "x64" && arch !== "arm64")) {
    failLaunch(
      `no turboshard build for ${platform} ${arch}; use Linux x64 or arm64`,
    );
  }

  return join(ACTION_DIR, "bin", `turboshard-linux-${arch}`);
}

function startBinary(binary: string): never {
  // The binary runs expressions through this Node and the helper beside us.
  const env = {
    ...process.env,
    TURBOSHARD_NODE: process.execPath,
    TURBOSHARD_ACTION_DIR: ACTION_DIR,
  };

  if (process.execve === undefined) {
    return failLaunch(
      "this Node has no process.execve; it needs 24.0 or later",
    );
  }

  try {
    process.execve(binary, [binary], env);
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    failLaunch(`couldn't start ${binary}: ${reason}`);
  }

  return failLaunch("execve returned");
}

startBinary(chooseBinary(process.platform, process.arch));
