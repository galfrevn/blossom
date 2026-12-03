# Phase 39: Trae adapter

## Goal

The agent of Trae, the IDE `Trae.app`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, and when it waits for a confirmation, an answer, a review or something in its browser.

**State: built, from the documentation, observing.** The adapter is in `adapters/trae`, connected with one click like the others, and was never run against a real Trae: nothing below is *tested*. It is the tracker of the SDK that reads the format of Claude Code, with a dialect of its own. Its permissions are answered in Trae. What a run must show is in "Not verified" and in the checks of [../../adapters/trae/README.md](../../adapters/trae/README.md#checks-by-hand).

## How it was researched

Trae was not installed or run, and nothing under `~/.trae` was read. Only its documentation was read, on 3 December 2026: [Hook configuration reference](https://docs.trae.ai/ide/hook-configuration-reference) and [Automate actions with hooks](https://docs.trae.ai/ide/automate-actions-with-hooks). The name of the app comes from the cask `trae` of Homebrew, version 2.3.106769, which installs `Trae.app` into `/Applications`. A statement marked *documented* is on those pages; one marked *supposed* is an inference.

## Trae hooks

### The file

- Global hooks are `~/.trae/hooks.json` on macOS and Linux; project hooks are `$PROJECT_FOLDER/.trae/hooks.json`, in the first project of a workspace with several (*documented*). Blossom writes only the global file.
- The file is `{ "version": 1, "hooks": { "<Event>": [ { "matcher", "loop_limit", "hooks": [ { "type", "command", "timeout" } ] } ] } }`. `version` is optional, 1 by default and the only one; `matcher` is optional and matches everything when left out; `type` is optional and only `command` exists; `timeout` is 30 seconds by default (*documented*). The template holds `hooks` alone, with no `matcher` and no `timeout`, so a file Blossom creates is version 1 for Trae, and the `version` of a file of the user is kept.
- Settings > Hooks creates the file, enables it, and has a switch per configuration to turn hooks on and off (*documented*). Whether a file Blossom creates is on without that switch is not said: the row of the agent says to check it.
- Trae also reads the hooks of Claude Code, `~/.claude/settings.json` and those of a project, once the user turns on their import, and runs all the enabled ones together (*documented*). See below.
- Whether Trae reads a changed file at once is not documented.

### How a command hook runs

- With Bash on macOS and Linux, and PowerShell on Windows (*documented*). The hooks of Blossom are POSIX and were tested with `sh`, `bash` and `zsh`.
- `TRAE_PROJECT_DIR` and `CLAUDE_PROJECT_DIR`, the folder of the workspace, equal to `cwd`, are set for every hook; `TRAE_ENV_FILE` and `CLAUDE_ENV_FILE` for `SessionStart` (*documented*). A global hook runs in the root of the first folder of the workspace (*documented*).
- **Execution mode.** Run in Sandbox: "hook commands are automatically executed within the sandbox. File access and system permissions are restricted by the sandbox." Run Automatically Locally: outside the sandbox, with access to the local environment (*documented*). Whether the sandbox lets a hook reach a socket in `~/Library/Application Support` is not said; Blossom supposes it may not. A hook that cannot post ends like any hook with Blossom closed: no output, status 0. The row of the agent says to choose the local mode.
- Exit 0 reads standard output as JSON or, for `SessionStart` and `UserPromptSubmit`, as text added to the context of the model; exit 2 blocks where the event can; any other status is ignored (*documented*). Every hook of Blossom sends what `curl` receives to `/dev/null` and ends with `|| /usr/bin/true`.
- That `$PPID` of the shell is a process of Trae that lives as long as Trae is *supposed*: Trae is an Electron app, and which of its processes runs the agent is not documented.

### The payload

Every payload carries `session_id`, `cwd`, `hook_event_name` and `workspace_roots`, and no `transcript_path` (*documented*). So the dialect of Trae does not require a transcript.

| Event | Its fields (*documented*) | The adapter reports |
|---|---|---|
| `SessionStart` | `source`, only `startup` | Not installed: a session shows with its first prompt |
| `UserPromptSubmit` | `prompt` | Working, the session started if it was unknown; the title, the folder, the terminal |
| `PreToolUse` | `tool_use_id`, `tool_name`, `llm_tool_name`, `tool_input` | The tool in use; a step |
| `PostToolUse` | the same and `tool_response` | The step completed |
| `Stop` | `stop_hook_active`, `loop_count`, `last_assistant_message` | Done; calls still running fail |
| `Notification` | `notification_type`, `message`, `tool_use_id` for a call; run without waiting for the hook | Needs you on `permission_prompt`, `ask_user_question`, `document_review` and `browser_interaction`; done on `idle_prompt` |

Trae has no `SessionEnd`, `SubagentStart`, `SubagentStop`, `PermissionRequest` or `PostToolUseFailure` (*documented*: the six events are listed as all there are). A session closes when the process its hooks name is gone, and no subagent is counted.

The values of `notification_type`: `idle_prompt`, the agent completed the task; `permission_prompt`, a call needs the user's confirmation; `document_review`, the review of a document in a Plan or Spec workflow; `ask_user_question`, the agent needs more from the user; `browser_interaction`, a wait in the browser (*documented*). The dialect maps the last three to `elicitation_dialog` of the format of Claude Code, which the tracker reads as needing the user. That a notification can arrive after the event that follows it, since it runs without waiting, is *supposed* from "executed asynchronously"; the session then needs the user until its next event.

The tools, as `tool_name`: `Read`, `Write`, `Edit`, `Glob`, `Grep`, `LS`, `RunCommand`, `WebSearch`, `WebFetch`, `AskUserQuestion`, `Skill`, and `mcp__<server>__<tool>` (*documented*). Only the input of `RunCommand`, `command`, appears in an example; the fields of the other inputs are not documented. So the steps are labels: `Running a command` for `RunCommand`, and the common words of the SDK for the others, without the name of a file.

### Why permissions are not answered

Trae has no `PermissionRequest`. `PreToolUse` takes `permissionDecision` `allow`, `deny` or `ask`, but it runs on every call, and "if the return value is allow but the tool's operation mode is manual confirmation, the tool's operation mode takes precedence and user confirmation is still required" (*documented*). So no hook can approve only what Trae was going to ask: holding `PreToolUse` would delay every call and approve none of the asked ones. The adapter only observes; the notification of a permission prompt makes the session need you.

### Where a session runs

The hook of `UserPromptSubmit` runs `terminalCapture`. A hook run by an IDE has no terminal above it, so it is expected to find no device, only the processes above the hook and `__CFBundleIdentifier` when Trae passes it on, `com.trae.app` for the cask of Homebrew (*supposed*). The plan of a jump of the core then holds at most the app: `com.trae.app` is not one of the editors whose folder the core opens, and that plan needs a pseudo-terminal anyway. Going to the folder of a session in Trae would need the core to know Trae and a way to name its window; it is not built.

### The hooks of Claude Code

Trae runs the hooks of `~/.claude/settings.json` once the user turns on "Import Hook configuration in CLAUDE" (*documented*), with `TRAE_PROJECT_DIR` set for every hook it runs (*documented*; that it is set for an imported hook too is *supposed*, since the page does not tell them apart). The hooks of Claude Code already end before `curl` when `TRAE_PROJECT_DIR` has a value, so the guard holds and is not changed. `tests/hooks.ts` of the adapter runs both sets with the environment Trae documents: only the socket of Trae receives anything, and nothing prints.

### TRAE CLI and Trae CN

TRAE CLI 2.0, `traecli`, is built on Codex, and no file of hooks of its own was found in its documentation; it is not covered. Trae CN keeps its files in `~/.trae-cn` and installs `Trae CN.app` (the cask `trae-cn` of Homebrew); it is not covered either.

## Decisions

- The hooks go into `~/.trae/hooks.json`, merged after the user's, its `version` kept; the hooks of a project are never touched.
- Trae is found by `Trae.app` in `~/Applications` or `/Applications`: its package names `Trae.app` as its program, and the finder of the core looks for a program that ends in `.app` as a folder there, reading nothing else.
- No permission is answered from the notch; a confirmation, a question, a review or a wait in the browser is shown as a session that needs you.
- The row says to turn the global hooks on and to choose Run Automatically Locally.
- The tile shows the mark `trae` of Simple Icons 16.39.0 on `#32f08c`, its color, with black.

## Not verified

1. That a `~/.trae/hooks.json` created by Blossom is on without the switch of Settings > Hooks.
2. That Trae reads a changed file without a restart.
3. That the parent of the shell of a hook is a process of Trae that lives as long as Trae.
4. That a hook in Run Automatically Locally reaches the socket, and that one in Run in Sandbox does not.
5. That `TRAE_PROJECT_DIR` is set for a hook imported from Claude Code.
6. That `__CFBundleIdentifier` reaches a hook, and what a jump then does.
7. That `Trae.app` is in `/Applications` for an install from the site of Trae.
