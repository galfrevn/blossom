import type { HookAgent } from "@blossom/adapter";

export const trae: HookAgent = {
  identifier: "trae",
  tools: {
    shell: new Set(),
    edit: new Set(),
    write: new Set(),
    files: new Map(),
    described: new Map(),
    plain: new Map([["RunCommand", "Running a command"]]),
  },
};
