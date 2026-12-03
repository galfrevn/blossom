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
import { qoderWork } from "./agent.ts";
import { dialectOfQoderWork } from "./dialect.ts";

const socketPath = join(
  homedir(),
  "Library",
  "Application Support",
  "Blossom",
  "qoderwork",
  "socket",
);
const millisecondsAHookIsHeld = 1_000;
const millisecondsBetweenChecksOfProcesses = 5_000;
const millisecondsACompletionWaitsAfterASubagent = 1_000;

const manifest: AdapterManifest = {
  displayName: "QoderWork",
  agents: [
    {
      agentId: qoderWork.identifier,
      displayName: "QoderWork",
      colors: { background: "#f2f2f0", foreground: "#000000" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new HookSessionTracker(
    host,
    qoderWork,
    processExists,
    millisecondsACompletionWaitsAfterASubagent,
    systemClock.runAfter,
  );
  try {
    const stopListening = await listenForHookEvents(
      qoderWork.identifier,
      tracker,
      socketPath,
      millisecondsAHookIsHeld,
      dialectOfQoderWork,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`qoderwork adapter: cannot listen for the hooks of qoderwork. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
