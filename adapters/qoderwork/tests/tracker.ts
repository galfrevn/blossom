import { expect, test } from "bun:test";
import { HookSessionTracker, readHookEvent } from "@blossom/adapter";
import { qoderWork } from "../source/agent.ts";
import { dialectOfQoderWork } from "../source/dialect.ts";
import { RecordingHost } from "./host.ts";

function hook(eventName: string, fields: object = {}): object {
  return {
    session_id: "abc123",
    cwd: "/Users/me/project",
    hook_event_name: eventName,
    ...fields,
  };
}

function after(payloads: object[]): RecordingHost {
  const host = new RecordingHost();
  const tracker = new HookSessionTracker(
    host,
    qoderWork,
    () => true,
    1_000,
    () => () => {},
  );
  for (const payload of payloads) {
    const event = readHookEvent(payload, 4821, undefined, undefined, dialectOfQoderWork);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }
  return host;
}

test("a prompt starts a session titled after it, its steps say what each call does, and its turn ends done", () => {
  const host = after([
    hook("SessionStart", { source: "startup", model: "Auto" }),
    hook("UserPromptSubmit", { prompt: "Write a sorting function for me\nin go" }),
    hook("PreToolUse", {
      tool_name: "Write",
      tool_input: { file_path: "/Users/me/project/sort.go", content: "secret" },
      tool_use_id: "toolu_01",
    }),
    hook("PostToolUse", {
      tool_name: "Write",
      tool_input: { file_path: "/Users/me/project/sort.go", content: "secret" },
      tool_response: "File written successfully",
      tool_use_id: "toolu_01",
    }),
    hook("PreToolUse", {
      tool_name: "Bash",
      tool_input: { command: "npm test secret" },
      tool_use_id: "toolu_02",
    }),
    hook("PostToolUseFailure", {
      tool_name: "Bash",
      tool_input: { command: "npm test secret" },
      tool_use_id: "toolu_02",
      error: "Command exited with non-zero status code 1",
      is_interrupt: false,
    }),
    hook("Stop"),
    hook("SessionEnd", { reason: "other" }),
  ]);

  expect(host.calls).toEqual(["started abc123 qoderwork", "completed abc123", "closed abc123"]);
  expect(host.work).toContain("abc123 titled Write a sorting function for me");
  expect(host.work).toContain('abc123 does "Write sort.go"');
  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "abc123 plans Write sort.go:completed Running a command:failed",
  );
  expect(host.work.join("\n")).not.toContain("secret");
});

test("a permission request needs you without being held, as its notification does, and a result is done", () => {
  for (const asking of [
    hook("PermissionRequest", {
      tool_name: "Bash",
      tool_input: { command: "rm -rf node_modules" },
    }),
    hook("Notification", {
      message: "Agent is requesting permission to run: rm -rf node_modules",
      title: "Permission Required",
      notification_type: "permission",
    }),
  ]) {
    const host = after([
      hook("UserPromptSubmit", { prompt: "Clean up" }),
      hook("PreToolUse", {
        tool_name: "Bash",
        tool_input: { command: "rm -rf node_modules" },
        tool_use_id: "toolu_01",
      }),
      asking,
      hook("PostToolUse", {
        tool_name: "Bash",
        tool_input: { command: "rm -rf node_modules" },
        tool_use_id: "toolu_01",
      }),
      hook("Notification", { message: "Agent finished", notification_type: "result" }),
    ]);

    expect(host.calls).toEqual([
      "started abc123 qoderwork",
      "requires_action abc123",
      "working abc123",
      "completed abc123",
    ]);
    expect(host.raised).toEqual([]);
  }
});

test("a subagent is counted while it runs", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Look around" }),
    hook("SubagentStart", { agent_id: "a1b2c3d4", agent_type: "task" }),
    hook("SubagentStop", { agent_id: "a1b2c3d4", agent_type: "task" }),
  ]);

  expect(host.work).toContain("abc123 runs 1");
  expect(host.work).toContain("abc123 runs 0");
});
