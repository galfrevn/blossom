import type { HookDialect } from "@blossom/adapter";

export const dialectOfTrae: HookDialect = {
  isTranscriptRequired: false,
  readsAFailureFromTheResponse: false,
  answerOf: (decision) => decision,
  notificationTypes: new Map([
    ["ask_user_question", "elicitation_dialog"],
    ["document_review", "elicitation_dialog"],
    ["browser_interaction", "elicitation_dialog"],
  ]),
};
