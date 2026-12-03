import { homedir } from "node:os";
import { join } from "node:path";
import {
  type AdapterManifest,
  HookSessionTracker,
  type Host,
  listenForHookEvents,
  processExists,
  serve,
  systemClock,
} from "@blossom/adapter";
import { qwenWork } from "./agent.ts";
import { dialectOfQwenWork } from "./dialect.ts";

const socketPath = join(
  homedir(),
  "Library",
  "Application Support",
  "Blossom",
  "qwenwork",
  "socket",
);
const millisecondsAHookIsHeld = 1_000;
const millisecondsBetweenChecksOfProcesses = 5_000;
const millisecondsACompletionWaitsAfterASubagent = 1_000;

const manifest: AdapterManifest = {
  displayName: "QwenWork",
  agents: [
    {
      agentId: qwenWork.identifier,
      displayName: "QwenWork",
      colors: { background: "#6950ef", foreground: "#ffffff" },
      logo: { catalog: "qwen" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new HookSessionTracker(
    host,
    qwenWork,
    processExists,
    millisecondsACompletionWaitsAfterASubagent,
    systemClock.runAfter,
  );
  try {
    const stopListening = await listenForHookEvents(
      qwenWork.identifier,
      tracker,
      socketPath,
      millisecondsAHookIsHeld,
      dialectOfQwenWork,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`qwenwork adapter: cannot listen for the hooks of qwenwork. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
