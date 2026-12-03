import { expect, test } from "bun:test";
import { join } from "node:path";
import { hookTemplate } from "@blossom/adapter";

interface HookSettings {
  version?: number;
  hooks: Record<string, { matcher?: string; hooks: { type: string; timeout?: number }[] }[]>;
}

const written = await Bun.file(join(import.meta.dir, "..", "hooks.json")).text();

test("the template is the one the sdk builds, byte for byte, and holds no hook that waits for an answer", () => {
  expect(
    hookTemplate(
      {
        socket: "trae",
        guard: "",
        process: "process=${PPID-}; ",
        secondsADecisionIsAwaited: 60,
      },
      [
        { event: "UserPromptSubmit", findsTheTerminal: true },
        { event: "PreToolUse" },
        { event: "PostToolUse" },
        { event: "Notification" },
        { event: "Stop" },
      ],
    ),
  ).toBe(written);
});

test("every hook is a command for every tool and every notification, with no timeout and no version, which trae takes as 1", () => {
  const settings: HookSettings = JSON.parse(written);

  expect(settings.version).toBeUndefined();
  for (const groups of Object.values(settings.hooks)) {
    expect(groups).toHaveLength(1);
    expect(groups[0]?.matcher).toBeUndefined();
    expect(groups[0]?.hooks.map((hook) => hook.type)).toEqual(["command"]);
    expect(groups[0]?.hooks[0]?.timeout).toBeUndefined();
  }
});
