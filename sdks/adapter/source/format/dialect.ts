import type { HookDecision } from "./decision.ts";

export interface HookDialect {
  isTranscriptRequired: boolean;
  readsAFailureFromTheResponse: boolean;
  answerOf(decision: HookDecision): object;
  eventsThatNotify?: ReadonlyMap<string, string>;
  notificationTypes?: ReadonlyMap<string, string>;
}

export const claudeCodeDialect: HookDialect = {
  isTranscriptRequired: true,
  readsAFailureFromTheResponse: false,
  answerOf: (decision) => decision,
};
