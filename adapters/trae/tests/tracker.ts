import { expect, test } from "bun:test";
import { HookSessionTracker, readHookEvent } from "@blossom/adapter";
import { trae } from "../source/agent.ts";
import { dialectOfTrae } from "../source/dialect.ts";
import { RecordingHost } from "./host.ts";

function hook(eventName: string, fields: object = {}): object {
  return {
    session_id: "abc123",
    cwd: "/Users/me/project",
    hook_event_name: eventName,
    workspace_roots: ["/Users/me/project"],
    ...fields,
  };
}

function after(payloads: object[]): RecordingHost {
  const host = new RecordingHost();
  const tracker = new HookSessionTracker(
    host,
    trae,
    () => true,
    1_000,
    () => () => {},
  );
  for (const payload of payloads) {
    const event = readHookEvent(payload, 4821, undefined, undefined, dialectOfTrae);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }
  return host;
}

test("a prompt starts a session titled after it, its steps name the tools of trae, and its turn ends done", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Add a readme\nwith the usage" }),
    hook("PreToolUse", {
      tool_use_id: "toolcall-1",
      tool_name: "RunCommand",
      llm_tool_name: "RunCommand",
      tool_input: { command: "ls secret" },
    }),
    hook("PostToolUse", {
      tool_use_id: "toolcall-1",
      tool_name: "RunCommand",
      llm_tool_name: "RunCommand",
      tool_input: { command: "ls secret" },
      tool_response: {},
    }),
    hook("PreToolUse", {
      tool_use_id: "toolcall-2",
      tool_name: "Write",
      llm_tool_name: "Write",
      tool_input: { file_path: "/Users/me/project/secret.md" },
    }),
    hook("Stop", {
      stop_hook_active: false,
      loop_count: 0,
      last_assistant_message: "Done",
    }),
  ]);

  expect(host.calls).toEqual(["started abc123 trae", "completed abc123"]);
  expect(host.work).toContain("abc123 titled Add a readme");
  expect(host.work).toContain('abc123 does "Running a command"');
  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "abc123 plans Running a command:completed Writing a file:failed",
  );
  expect(host.work.join("\n")).not.toContain("secret");
});

test("a payload without a transcript is taken, as trae sends none", () => {
  expect(readHookEvent(hook("UserPromptSubmit", { prompt: "Go" }))).toBeUndefined();
  expect(
    readHookEvent(
      hook("UserPromptSubmit", { prompt: "Go" }),
      1,
      undefined,
      undefined,
      dialectOfTrae,
    ),
  ).toMatchObject({ sessionIdentifier: "abc123", workingDirectory: "/Users/me/project" });
});

test("a confirmation, a question, a review and a wait in the browser need you, and a finished task is done", () => {
  for (const notificationType of [
    "permission_prompt",
    "ask_user_question",
    "document_review",
    "browser_interaction",
  ]) {
    const host = after([
      hook("UserPromptSubmit", { prompt: "Go" }),
      hook("Notification", {
        notification_type: notificationType,
        message: "Waiting for you",
        tool_use_id: "toolcall-1",
      }),
      hook("PostToolUse", { tool_use_id: "toolcall-1", tool_name: "RunCommand", tool_input: {} }),
    ]);

    expect(host.calls).toEqual(["started abc123 trae", "requires_action abc123", "working abc123"]);
    expect(host.raised).toEqual([]);
  }
  expect(
    after([
      hook("UserPromptSubmit", { prompt: "Go" }),
      hook("Notification", {
        notification_type: "idle_prompt",
        message: "Agent has completed the task",
      }),
    ]).calls,
  ).toEqual(["started abc123 trae", "completed abc123"]);
});
