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
import { trae } from "./agent.ts";
import { dialectOfTrae } from "./dialect.ts";

const socketPath = join(homedir(), "Library", "Application Support", "Blossom", "trae", "socket");
const millisecondsAHookIsHeld = 1_000;
const millisecondsBetweenChecksOfProcesses = 5_000;
const millisecondsACompletionWaitsAfterASubagent = 1_000;

const manifest: AdapterManifest = {
  displayName: "Trae",
  agents: [
    {
      agentId: trae.identifier,
      displayName: "Trae",
      colors: { background: "#32f08c", foreground: "#000000" },
      logo: { catalog: "trae" },
    },
  ],
};

async function track(host: Host): Promise<void> {
  const tracker = new HookSessionTracker(
    host,
    trae,
    processExists,
    millisecondsACompletionWaitsAfterASubagent,
    systemClock.runAfter,
  );
  try {
    const stopListening = await listenForHookEvents(
      trae.identifier,
      tracker,
      socketPath,
      millisecondsAHookIsHeld,
      dialectOfTrae,
    );
    process.on("exit", stopListening);
  } catch (error) {
    console.error(`trae adapter: cannot listen for the hooks of trae. ${String(error)}`);
    process.exit(1);
  }
  setInterval(
    () => tracker.closeSessionsWhoseProcessIsGone(),
    millisecondsBetweenChecksOfProcesses,
  );
}

await serve(manifest, (host) => void track(host));
