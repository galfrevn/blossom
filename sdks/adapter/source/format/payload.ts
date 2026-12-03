import type { SessionTerminal } from "../protocol/session.ts";
import { titleOfPrompt } from "../session/prompt.ts";
import { isRecord } from "../value/record.ts";
import { claudeCodeDialect, type HookDialect } from "./dialect.ts";
import type { HookEvent } from "./event.ts";
import { readSuggestedRule } from "./rule.ts";

interface HookPayload {
  session_id: string;
  hook_event_name: string;
  transcript_path?: unknown;
  tool_name?: unknown;
  tool_response?: unknown;
  tool_use_id?: unknown;
  tool_input?: unknown;
  permission_suggestions?: unknown;
  notification_type?: unknown;
  agent_id?: unknown;
  agent_type?: unknown;
  background_tasks?: unknown;
  cwd?: unknown;
  prompt?: unknown;
}

interface BackgroundTask {
  type?: unknown;
  status?: unknown;
}

export function readHookEvent(
  body: unknown,
  processIdentifier?: number,
  terminal?: SessionTerminal,
  folder?: string,
  dialect: HookDialect = claudeCodeDialect,
): HookEvent | undefined {
  if (!isHookPayload(body, dialect)) {
    return undefined;
  }
  const notifiedBy = dialect.eventsThatNotify?.get(body.hook_event_name);
  return {
    sessionIdentifier: body.session_id,
    name: notifiedBy === undefined ? nameOf(body, dialect) : "Notification",
    toolName: textOrNothing(body.tool_name),
    toolUseIdentifier: textOrNothing(body.tool_use_id),
    toolInput: body.tool_input,
    suggestedRule: readSuggestedRule(body.permission_suggestions),
    notificationType: notifiedBy ?? notificationTypeOf(body.notification_type, dialect),
    subagentIdentifier: textOrNothing(body.agent_id),
    agentType: textOrNothing(body.agent_type),
    hasRunningSubagent: hasRunningSubagent(body.background_tasks),
    workingDirectory: textOrNothing(body.cwd) ?? folder,
    promptTitle: typeof body.prompt === "string" ? titleOfPrompt(body.prompt) : undefined,
    transcriptPath: textOrNothing(body.transcript_path),
    processIdentifier,
    terminal,
  };
}

function isHookPayload(body: unknown, dialect: HookDialect): body is HookPayload {
  return (
    isRecord(body) &&
    typeof body.session_id === "string" &&
    typeof body.hook_event_name === "string" &&
    (!dialect.isTranscriptRequired || typeof body.transcript_path === "string")
  );
}

function nameOf(body: HookPayload, dialect: HookDialect): string {
  const hasFailed =
    dialect.readsAFailureFromTheResponse &&
    body.hook_event_name === "PostToolUse" &&
    isRecord(body.tool_response) &&
    body.tool_response.success === false;
  return hasFailed ? "PostToolUseFailure" : body.hook_event_name;
}

function notificationTypeOf(notificationType: unknown, dialect: HookDialect): string | undefined {
  const type = textOrNothing(notificationType);
  return type === undefined ? undefined : (dialect.notificationTypes?.get(type) ?? type);
}

function hasRunningSubagent(backgroundTasks: unknown): boolean {
  return Array.isArray(backgroundTasks) && backgroundTasks.some(isRunningSubagent);
}

function isRunningSubagent(backgroundTask: unknown): boolean {
  if (!isRecord(backgroundTask)) {
    return false;
  }
  const { type, status }: BackgroundTask = backgroundTask;
  return type === "subagent" && status === "running";
}

function textOrNothing(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}
