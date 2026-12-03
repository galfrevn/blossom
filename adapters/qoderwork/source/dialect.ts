import type { HookDialect } from "@blossom/adapter";

export const dialectOfQoderWork: HookDialect = {
  isTranscriptRequired: false,
  readsAFailureFromTheResponse: false,
  answerOf: (decision) => decision,
  eventsThatNotify: new Map([["PermissionRequest", "permission_prompt"]]),
  notificationTypes: new Map([
    ["permission", "permission_prompt"],
    ["result", "idle_prompt"],
  ]),
};
