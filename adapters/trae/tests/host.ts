import type {
  Host,
  PermissionOutcome,
  PermissionRequest,
  PlanEntry,
  QuestionOutcome,
  SessionStarted,
  SessionStatus,
  SessionTerminal,
} from "@blossom/adapter";

interface RaisedRequest {
  request: PermissionRequest;
  withdrawal: AbortSignal | undefined;
  answer: (outcome: PermissionOutcome) => void;
}

export class RecordingHost implements Host {
  readonly calls: string[] = [];
  readonly work: string[] = [];
  readonly raised: RaisedRequest[] = [];

  startSession(session: SessionStarted): void {
    this.calls.push(`started ${session.sessionId} ${session.agentId}`);
  }

  updateSession(sessionIdentifier: string, status: SessionStatus): void {
    this.calls.push(`${status} ${sessionIdentifier}`);
  }

  nameSession(sessionIdentifier: string, title?: string): void {
    this.work.push(`${sessionIdentifier} titled ${title}`);
  }

  placeSession(sessionIdentifier: string, terminal: SessionTerminal): void {
    this.work.push(`${sessionIdentifier} in ${terminal.program}`);
  }

  reportActivity(sessionIdentifier: string, activity: string): void {
    this.work.push(`${sessionIdentifier} does "${activity}"`);
  }

  updateStages(): void {}

  reportSubagents(sessionIdentifier: string, running: number): void {
    this.work.push(`${sessionIdentifier} runs ${running}`);
  }

  reportContext(): void {}

  reportPlan(sessionIdentifier: string, entries: PlanEntry[]): void {
    const steps = entries.map((entry) => `${entry.content}:${entry.status}`);
    this.work.push(`${sessionIdentifier} plans ${steps.join(" ")}`);
  }

  reportOutput(): void {}

  closeSession(sessionIdentifier: string): void {
    this.calls.push(`closed ${sessionIdentifier}`);
  }

  requestPermission(
    request: PermissionRequest,
    withdrawal?: AbortSignal,
  ): Promise<PermissionOutcome> {
    return new Promise((answer) => {
      this.raised.push({ request, withdrawal, answer });
    });
  }

  askQuestion(): Promise<QuestionOutcome> {
    return Promise.resolve({ outcome: "cancelled" });
  }
}
