# Phase 40: QoderWork adapter

## Goal

QoderWork, the desktop agent of Qoder, `QoderWork.app`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, its subagents, and when it asks for a permission.

**State: built, from the documentation, observing.** The adapter is in `adapters/qoderwork`, connected with one click like the others, and was never run against a real QoderWork: nothing below is *tested*. It is the tracker of the SDK that reads the format of Claude Code, with a dialect of its own. Its permissions are answered in QoderWork. What a run must show is in "Not verified" and in the checks of [../../adapters/qoderwork/README.md](../../adapters/qoderwork/README.md#checks-by-hand).

## How it was researched

QoderWork was not installed or run, and nothing under `~/.qoderwork` was read. Only its documentation was read, on 3 December 2026: [Hooks](https://docs.qoder.com/qoderwork/hooks) and [Install on macOS](https://docs.qoder.com/qoderwork/install-macos). A statement marked *documented* is on those pages; one marked *supposed* is an inference.

## QoderWork hooks

### The file

- QoderWork loads hooks from `~/.qoderwork/settings.json`, "user (global)", and names no other file (*documented*).
- The format: `hooks`, each event a list of groups with an optional `matcher` and `hooks`, each a `type` that must be `command`, a `command` and an optional `timeout`, 60 seconds by default (*documented*).
- "Hot reload is not yet supported — restart QoderWork after editing hook configurations for changes to take effect" (*documented*). The row of the agent says to quit and open it again.
- The app is `/Applications/QoderWork.app` (*documented*: Install on macOS).

### How a command hook runs

- The page does not say which shell runs a command. The hooks of Blossom are POSIX and were tested with `sh`, `bash` and `zsh`.
- "QoderWork currently does not inject environment variables into hook scripts. All data is passed via stdin JSON" (*documented*). So there is no variable to tell a hook of QoderWork from another.
- Exit 0 reads standard output as JSON only for "some events", each of which says what it takes; exit 2 blocks where the event can; any other status is not blocking (*documented*). Every hook of Blossom sends what `curl` receives to `/dev/null` and ends with `|| /usr/bin/true`.
- That `$PPID` of the shell is a process of QoderWork that lives as long as the session is *supposed*.

### The payload

Every payload carries `session_id`, `cwd` and `hook_event_name`, and no `transcript_path` (*documented*). So the dialect of QoderWork does not require a transcript.

| Event | Its fields (*documented*) | The adapter reports |
|---|---|---|
| `SessionStart` | `source`, `model` | Not installed: a session shows with its first prompt |
| `UserPromptSubmit` | `prompt` | Working, the session started if it was unknown; the title, the folder, the terminal |
| `PreToolUse` | `tool_name`, `tool_input`, `tool_use_id` | The tool in use; a step |
| `PostToolUse` | the same and `tool_response` | The step completed |
| `PostToolUseFailure` | the same, `error` and `is_interrupt` | The step failed |
| `PermissionRequest` | `tool_name`, `tool_input` | Read as a notification of a permission prompt: needs you; never held |
| `Notification` | `message`, `title`, `notification_type`: `permission` or `result` | Needs you on `permission`; done on `result` |
| `SubagentStart`, `SubagentStop` | `agent_id`, `agent_type` | The count of subagents |
| `Stop` | none | Done; calls still running fail |
| `SessionEnd` | `reason` | Closed |
| `PreCompact` | `trigger`, `custom_instructions` | Not installed |

The tools named: `Bash`, `Write`, `Edit`, `Read`, `Glob`, `Grep` and `mcp__<server>__<tool>` (*documented*). The input of `Bash` holds `command` and that of `Write` `file_path` and `content` (*documented*: examples); the example of lint after a write reads `tool_input.file_path` for `Write|Edit` (*documented*), so `Edit` has a `file_path` too. The steps name the file of `Write` and `Edit` without its folder, and say `Running a command` for `Bash`.

### Why permissions are not answered

QoderWork has a `PermissionRequest`, "fires when a tool execution requires user authorization", with no output documented, where other events list theirs; exit 2 blocks (*documented*). There is no documented way to allow, and an answer in the shape of Claude Code would be a guess. So the request is not held: the dialect of the adapter names `PermissionRequest` in `eventsThatNotify`, which the SDK reads as a `Notification` of `permission_prompt`. The session needs you, the hook prints nothing, and the listener answers it at once. `PreToolUse` can only block.

### Where a session runs

The hook of `UserPromptSubmit` runs `terminalCapture`. QoderWork is an app, so the hook is expected to find no terminal device, only the processes above it and the bundle identifier of the app when QoderWork passes `__CFBundleIdentifier` on (*supposed*). A jump then brings QoderWork forward at most.

### QwenWork, and one package or two

QwenWork documents the same hooks, see [qwenwork.md](qwenwork.md). Each has its own package. The core connects one file to one socket for each included adapter, `IncludedAdapter` and `Location` are one per adapter, and the Agents pane shows one row each, so one package for both would need a second target, a second socket and a row with two apps under it. Two packages need nothing new in the core and share all their code through the SDK; each keeps its data, the names of its tools and its dialect, so each follows its own documentation if they part.

### The hooks of other agents

QoderWork documents no reading of the settings of Claude Code or of Qoder CLI. Neither guard is extended: it puts no variable in the environment of a hook to test. QoderWork CN, a separate release in China, is not covered.

## Decisions

- The hooks go into `~/.qoderwork/settings.json`, merged after the user's.
- QoderWork is found by `QoderWork.app` in `~/Applications` or `/Applications`.
- No permission is answered from the notch; a `PermissionRequest` and a `Notification` of `permission` make the session need you, and a `result` ends the turn.
- The row says to quit and open QoderWork again.
- The tile shows initials on `#f2f2f0` with black: Simple Icons 16.39.0 has no mark of Qoder.

## Not verified

1. Which shell runs a hook, and that its parent is a process of QoderWork that lives as long as the session.
2. That `cwd` is the folder of a task.
3. That every permission QoderWork asks comes as a `PermissionRequest`, and a task ends with a `Notification` of `result`.
4. That the tool calls of a subagent carry its `agent_id`.
5. That `Edit` carries `file_path` as the example of lint reads it.
