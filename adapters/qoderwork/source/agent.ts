import type { HookAgent } from "@blossom/adapter";

export const qoderWork: HookAgent = {
  identifier: "qoderwork",
  tools: {
    shell: new Set(),
    edit: new Set(),
    write: new Set(),
    files: new Map([
      ["Write", { verb: "Write", field: "file_path", withoutAName: "Writing a file" }],
      ["Edit", { verb: "Edit", field: "file_path", withoutAName: "Editing a file" }],
    ]),
    described: new Map(),
    plain: new Map(),
  },
};
