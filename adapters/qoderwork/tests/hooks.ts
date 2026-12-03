import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { type HookEvent, listenForHookEvents, terminalCapture } from "@blossom/adapter";
import { dialectOfQoderWork } from "../source/dialect.ts";

interface HookSettings {
  hooks: Record<string, { hooks: { command: string }[] }[]>;
}

interface HookCommand {
  eventName: string;
  command: string;
}

interface HookRun {
  exitCode: number;
  output: string;
}

const allowance = JSON.stringify({
  hookSpecificOutput: { hookEventName: "PermissionRequest", decision: { behavior: "allow" } },
});
const quiet: HookRun = { exitCode: 0, output: "" };
const shells = ["/bin/sh", "/bin/bash", "/bin/zsh"];
const variablesAShellExpands = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;
const settings: HookSettings = await Bun.file(join(import.meta.dir, "..", "settings.json")).json();
const commands: HookCommand[] = Object.entries(settings.hooks).flatMap(([eventName, groups]) =>
  groups.flatMap((group) => group.hooks.map(({ command }) => ({ eventName, command }))),
);
const eventNames = commands.map(({ eventName }) => eventName);
const root = mkdtempSync("/tmp/blossom");

afterAll(() => {
  rmSync(root, { recursive: true });
});

function payloadOf(eventName: string): string {
  return JSON.stringify({
    session_id: "session-123",
    cwd: "/workspace/demo",
    hook_event_name: eventName,
  });
}

function homeWithACurlConfiguration(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  writeFileSync(join(home, ".curlrc"), `write-out = ${allowance}\n`);
  return home;
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "qoderwork", "socket");
}

async function run(
  { eventName, command }: HookCommand,
  environment: Record<string, string>,
  shellPath = "/bin/sh",
): Promise<HookRun> {
  const shell = Bun.spawn([shellPath, "-c", command], {
    env: environment,
    stdin: new Blob([payloadOf(eventName)]),
    stdout: "pipe",
    stderr: "ignore",
  });
  const output = await new Response(shell.stdout).text();
  return { exitCode: await shell.exited, output };
}

test("every event the adapter reads has one hook", () => {
  expect(eventNames).toEqual([
    "UserPromptSubmit",
    "PreToolUse",
    "PermissionRequest",
    "PostToolUse",
    "PostToolUseFailure",
    "Notification",
    "SubagentStart",
    "SubagentStop",
    "Stop",
    "SessionEnd",
  ]);
});

test("the only variable a hook names without a default is HOME", () => {
  for (const { command } of commands) {
    const named = [...command.matchAll(variablesAShellExpands)].map(
      (match) => match[1] ?? match[2],
    );
    expect(named).toEqual(["HOME"]);
  }
});

test("only the hook of a prompt finds the terminal", () => {
  for (const { eventName, command } of commands) {
    expect(command.includes(terminalCapture)).toBe(eventName === "UserPromptSubmit");
  }
});

test("no hook prints anything or fails with nothing listening, whatever curl is told, in sh, bash and zsh", async () => {
  const home = homeWithACurlConfiguration("closed");

  for (const shellPath of shells) {
    for (const command of commands) {
      for (const environment of [
        { HOME: home },
        { HOME: home, SHELLOPTS: "nounset" },
        { HOME: home, PPID: "1\nBlossom-Process: 2" },
      ]) {
        expect(await run(command, environment, shellPath)).toEqual(quiet);
      }
    }
  }
});

test("every hook posts its payload with the process that runs it, and none prints what it is answered, so none decides a call or a permission", async () => {
  const home = homeWithACurlConfiguration("answered");
  const found: HookEvent[] = [];
  const decided: HookEvent[] = [];
  const received: string[] = [];
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const server = Bun.serve({
    unix: socketIn(home),
    async fetch(request) {
      received.push(await request.text());
      return new Response(allowance);
    },
  });

  for (const shellPath of shells) {
    received.length = 0;
    for (const command of commands) {
      expect(await run(command, { HOME: home }, shellPath)).toEqual(quiet);
    }
    expect(received).toEqual(eventNames.map(payloadOf));
  }
  await server.stop(true);

  const stopListening = await listenForHookEvents(
    "qoderwork",
    {
      observe: (event) => found.push(event),
      decide: (event) => {
        decided.push(event);
        return Promise.resolve(undefined);
      },
    },
    socketIn(home),
    75_000,
    dialectOfQoderWork,
  );
  for (const command of commands) {
    await run(command, { HOME: home, TERM_PROGRAM: "Apple_Terminal" });
  }
  while (found.length < commands.length) {
    await Bun.sleep(1);
  }
  expect(decided).toEqual([]);
  expect(found.map((event) => event.name)).toEqual(
    eventNames.map((eventName) => (eventName === "PermissionRequest" ? "Notification" : eventName)),
  );
  expect(found.map((event) => event.processIdentifier)).toEqual(commands.map(() => process.pid));
  expect(found.map((event) => event.workingDirectory)).toEqual(
    commands.map(() => "/workspace/demo"),
  );
  expect(found.map((event) => event.terminal?.program)).toEqual(
    eventNames.map((eventName) =>
      eventName === "UserPromptSubmit" ? "Apple_Terminal" : undefined,
    ),
  );
  stopListening();
});
