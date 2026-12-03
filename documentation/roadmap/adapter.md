# Phase 3: first real adapter

## Goal

Claude Code shows up in the notch, with no mock involved, and the user answers its permission requests from Blossom.

The maintainer chose Claude Code as the first agent.

## What the research found

Read from the Claude Code documentation at `code.claude.com/docs` and tested against Claude Code 2.1.332 on 30 November 2026. The tests were headless: `claude -p` in a temporary folder with hooks passed by `--settings`, and, for what needs several prompts or a program that answers permissions, `claude -p` driven through its stream-json control protocol. Nothing was driven through the interactive terminal. Hook payloads are not versioned and change between releases: check them again before building on a later version.

A statement marked *tested* was shown by a run. One marked *documented* comes only from the documentation.

### Claude Code reports through hooks

Hooks are commands or HTTP calls Claude Code runs on its own events. The documentation says they fire the same way in the terminal, the IDE extensions and the desktop app.

Every payload carried `session_id`, `cwd`, `transcript_path` and `hook_event_name`; `transcript_path` may name a file that does not exist. `permission_mode` is missing from `SessionStart`, `SessionEnd`, `Notification`, `SubagentStart` and `StopFailure` (*tested*).

The meanings below are tested unless a row says otherwise. The last column is the plan for the adapter, in words: the protocol additions below give the messages their names.

| Claude Code event | Meaning | The adapter reports |
|---|---|---|
| `SessionStart` | A session began, resumed, was cleared or was compacted; `source` says which | Nothing. The plan was a session started, once per `session_id`; the maintainer decided that a session appears when it starts working, not when it opens |
| `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PostToolBatch` | The agent is working. `PreToolUse` names the tool and its input | The session is working, and started if the adapter did not know it |
| `PreToolUse` for `AskUserQuestion`, or for `ExitPlanMode` (*documented*) | The agent asks something that is not a permission | The session waits for the user |
| `PermissionRequest` | The agent asks before using a tool | A permission request, except for `AskUserQuestion`, which is a question when it asks one to four questions of one choice; `ExitPlanMode` is a permission to approve the plan; see [questions.md](questions.md) and [../decisions/content.md](../decisions/content.md) |
| `Stop` | A turn finished. The session is still open | The session is done, unless `background_tasks` lists a subagent still running |
| `StopFailure` | A turn ended on an error from the API; `error` names it | The session failed |
| `SubagentStart`, `SubagentStop` | A subagent ran inside the session. `/compact` fires a `SubagentStop` with an empty `agent_type`, which is not a subagent of the user | No session of its own: the session is working, unless `agent_type` is empty or missing. How many are running is counted by `agent_id`, see the table below |
| `Notification` | `permission_prompt` when a permission dialog has waited about six seconds; `idle_prompt` about a minute after a turn ended with nothing typed (*documented*) | `permission_prompt`: the session waits for the user; it is the only sign of a network prompt of the sandbox (*documented*). `idle_prompt`: a session that did not fail is done; it may be the only sign after an interrupted turn (not verified, see below) |
| `SessionEnd` | The session closed; `reason` says why | The session closed |

What a session identifier means (*tested*):

- `/clear` ends the session with `SessionEnd`, reason `clear`, and starts another with a new `session_id`.
- `/compact` and `--continue` keep the `session_id` and fire `SessionStart` again, with `source` `compact` or `resume`. So `SessionStart` alone does not mean a new session.
- A hook that fires inside a subagent carries the `session_id` of the session that started it, plus `agent_id` and `agent_type`. A subagent has no session identifier of its own.

What `Stop` does not cover:

- It does not fire when the user interrupts a turn, and no other event does (*documented*). A permission denied with `interrupt` ended the turn with neither `Stop` nor `StopFailure` (*tested*). An interactive session interrupted with `esc` sent no hook either, while text streamed, while a tool ran and on a permission dialog; Claude Code wrote instead, within 60 milliseconds, a message of the user to the transcript whose content is one text block, `[Request interrupted by user]`, or `[Request interrupted by user for tool use]` after a tool or a dialog, and after it only lines of its own bookkeeping (*tested* on 2.1.334, in a pseudo-terminal with the stand-in for the model of [questions.md](questions.md), a temporary home folder and `esc` written to the terminal). The adapter reads that mark, see [../decisions/hooks.md](../decisions/hooks.md#the-exception-the-end-of-the-transcript-after-esc).
- It fires while a background subagent is still running, with that subagent listed in `background_tasks`. The session then starts a turn by itself when the subagent reports back, with a `UserPromptSubmit` whose prompt is a task notification, and stops again (*tested*).
- When a background subagent ends before the turn does, `Stop` lists no running subagent, and the session still starts that turn by itself: its `UserPromptSubmit` came 24 milliseconds after the `Stop`, in two runs on 2.1.333 (*tested*). So that `Stop` is not the end of the work either.
- With `claude -p`, `SessionEnd` follows `Stop` within milliseconds, with reason `other` (*tested*).

### A permission can be answered from outside

A `PermissionRequest` hook decides by returning a decision: allow, or deny with a message for the agent (*tested*). It cannot allow what a deny rule blocks (*documented*).

- The payload has `tool_name`, `tool_input` and `permission_suggestions`. It has no `tool_use_id`; the `PreToolUse` that precedes it carries one for the same tool and input (*tested*).
- "Always allow" is the decision allow with `updatedPermissions`. Returning the `addRules` entry of `permission_suggestions` with its `destination` changed to `session` adds the rule in memory: the same command ran again without asking, also inside a subagent, and no file was written. Returned unchanged, the entry keeps its destination `localSettings` and Claude Code writes `.claude/settings.local.json` in the project (*tested*). The adapter always sends `session`.
- A suggested rule is the exact command. A different command asks again (*tested*).
- `permission_suggestions` can be empty or hold no `addRules` entry: for a file created in the project it only suggested adding the folder and changing the mode of the session (*tested*). The adapter then offers no "always allow"; whether it should, and what it would add, is an open question.
- After a permission is denied, neither `PostToolUse` nor `PostToolUseFailure` fires for that tool. `PostToolBatch` does (*tested*).
- `PermissionRequest` also fires for `AskUserQuestion` (*tested*, with a program answering permissions; plain `claude -p` does not offer that tool) and for `ExitPlanMode` (*documented*). Allowing those needs the answers in `updatedInput` (*documented*). Since phase 15 a question of one choice is answered that way from Blossom, see [questions.md](questions.md), and since phase 25 up to four questions with typed answers and the plan of `ExitPlanMode`, allowed with the input Claude Code sent or denied with a note.
- No `PermissionRequest` fired in auto mode: Claude Code decided by itself (*tested* with one command). Nor does one fire when a rule or the mode already settles the call; what auto mode refuses fires `PermissionDenied` instead (*documented*). A user whose default mode is auto rarely sees a request in Blossom.
- When a program runs Claude Code and answers permissions itself, the request to that program and the hooks start at the same instant and the first answer wins. The documentation says the desktop app and the VS Code extension work that way. When the program answered first, the hook was left running, and its HTTP request open, until the session ended (*tested* with the control protocol of `claude -p`). A request shown in Blossom can therefore already be answered elsewhere: the adapter withdraws it when a later event of the session shows the tool ran or the turn moved on.
- A hook that reaches its `timeout` is cancelled and counts as no decision; Claude Code closes the connection of an HTTP hook at that moment and sends `SIGTERM` to a command hook (*tested* with three seconds). The default is ten minutes (*documented*). In `claude -p`, with nothing else to answer, the call was then denied (*tested*). What the dialog of the terminal does is not verified, see below.

### What does not work

- The Agent SDK and headless mode only see sessions they start themselves (*documented*).
- Transcript files are an internal format (*documented*).
- Nothing replays `SessionStart`. A hook that fails does not stop the session (*tested*), so a session that started while Blossom was closed is expected to send its later events, and the adapter starts a session from the first event it sees that gives the session a status. The documentation says a running session also picks up hooks added to a settings file later, while a plugin needs a restart or `/reload-plugins` (*documented*, not verified, see below).
- A managed policy can keep the hooks from running: `allowManagedHooksOnly` (*documented*). An `allowedHttpHookUrls` list limits HTTP hooks only, which the adapter does not use.

### Confirmed

Tested on Claude Code 2.1.332, unless a row says *documented*.

| Question | Answer |
|---|---|
| May an HTTP hook answer a `PermissionRequest`? | Yes. Allow, allow with a session rule, deny with a message, and deny with `interrupt` all took effect. The body of the request is the JSON a command hook reads. Nothing in the headers names the session; a header can carry a value from the environment of Claude Code when the hook lists it in `allowedEnvVars`. |
| Do HTTP hooks run in the background? | No. `async` only exists for command hooks; on an HTTP hook it is ignored and Claude Code waits for the response. |
| Do command hooks run in the background? | Only with `async`. Claude Code then does not wait, so the work of the hook can land after a later event, and the hook decides nothing (*documented*). Without it Claude Code waits for the hook to end, so the adapter must answer an observation at once. |
| Which events take an HTTP hook? | All the ones above except `SessionStart`, which takes a command hook (*documented*). |
| What happens to an HTTP hook when nothing listens on its port? | The connection is refused within milliseconds, the hook counts as a non-blocking error and the session goes on. Whether the terminal shows a notice for it is not verified. |
| What does a command hook that prints nothing and exits with 0 decide? | Nothing, and it is not an error. A `PermissionRequest` hook that could not connect ended that way within 12 to 19 milliseconds, and `claude -p` then denied the call, as it does with no hook. Tested on 2.1.333. |
| Can an HTTP hook reach a Unix socket? | Nothing in the documentation says so, and it was not tried. A command hook reaches one with `curl --unix-socket`. |
| The payload of `Stop` | The common fields, `permission_mode`, `stop_hook_active`, `last_assistant_message`, `background_tasks` and `session_crons`. |
| The payload of `StopFailure` | The common fields, `error` and `last_assistant_message`. `error` was `model_not_found`; the documentation lists `rate_limit`, `authentication_failed`, `billing_error`, `invalid_request`, `server_error`, `max_output_tokens` and `unknown` among others. |
| The payload of `SessionEnd` | The common fields and `reason`: `other` for every headless exit, `clear` after `/clear`. The documentation adds `resume`, `logout` and `prompt_input_exit`. |
| The payload of `Notification` | The common fields, `message` and `notification_type`. `permission_prompt` arrived six seconds after an unanswered request and not at all when it was answered in two. |
| The payload of the subagent events | `SubagentStart`: the common fields, `agent_id` and `agent_type`. `SubagentStop` adds `agent_transcript_path`, `last_assistant_message` and `background_tasks`. |
| Do hooks fire for `claude -p`? | Yes, from settings files and from `--settings`. A prompt with no tool fired `SessionStart`, `UserPromptSubmit`, `Stop` and `SessionEnd`, in that order. `PermissionRequest` fires too in the default mode, and a hook that allows is obeyed. |
| A `StopFailure` command hook | Claude Code sent it `SIGTERM` within milliseconds in `claude -p`, before it could do its work. A hook that ignored `TERM` ran to its end, and a `curl` that took about ten milliseconds was delivered. An HTTP hook for the same event was delivered. On 2.1.333 the `curl` of the adapter was delivered in four runs out of four, three of them without ignoring `TERM`. |

Most payloads also carry `prompt_id` and `effort`, which the adapter does not need.

For installing the hooks (*documented*):

- The same hook in a plugin and in a settings file runs twice, so the adapter is installed one way only.
- The hooks of `SessionEnd` share a second and a half.
- An HTTP hook gets no environment. Only a command hook can tell the terminal from the desktop app, through `CLAUDE_CODE_ENTRYPOINT`.
- The documentation lists the values `claude-desktop` and `claude-vscode` of that variable for the desktop app and the IDE extensions. Neither was tried, see below.

`CLAUDE_CODE_ENTRYPOINT` in the environment of a command hook (*tested*):

- It was `sdk-cli` in a `claude -p` run and in `claude --init-only`, on 2.1.332 and on 2.1.333, also when the variable was set to `cli` before Claude Code started.
- Started with `claude-vscode`, `claude-desktop` or `sdk-ts` already set, `claude --init-only` kept that value for its hooks, on 2.1.333, and `claude -p` kept `claude-vscode`. Only `cli` was replaced.
- It was `cli` in an interactive session in the terminal, seen once, on 2.1.332.
- A command hook runs in the folder of the session, with the environment of Claude Code, so `$HOME` in its command is the home folder Claude Code was started with (*tested* in `claude -p`).

### Not verified

Two of the questions the research left open are still open: what the dialog of the terminal does around a permission hook, and the session identifiers of the desktop app and the IDE extensions. So are six things the tests raised. Each needs an interactive session or another app.

The checks use a temporary folder and `--settings`, never the user's own settings, and need `jq`. Prepare them once, in one terminal:

```sh
T=$(mktemp -d) && cd "$T" && echo "$T"
jq -n --arg log "$T/events.jsonl" '{hooks: (["SessionStart", "UserPromptSubmit", "PreToolUse", "PermissionRequest", "PostToolUse", "PostToolBatch", "Notification", "Stop", "StopFailure", "SessionEnd"] | map({(.): [{hooks: [{type: "command", command: ("jq -c \". + {logged_at: (now | todate)}\" >> " + $log)}]}]}) | add)}' > observe.json
```

Unless a check says otherwise, start a session in that folder with `claude --settings "$T/observe.json" --setting-sources project,local --permission-mode default --model haiku`, accept the trust dialog, and read `events.jsonl` afterwards. Every line is one payload with the time it was logged. Delete the folder when done.

**What the dialog of the terminal does while a permission hook is running, and when the hook times out.** The documentation only describes the race for a program that answers permissions itself. The steps below use a hook that answers by itself; "Checks by hand" in [`adapters/claude/README.md`](../../adapters/claude/README.md) asks the same of the adapter, with Blossom answering.

1. Add a slow hook that allows after twenty seconds: `jq '.hooks.PermissionRequest[0].hooks += [{type: "command", command: "cat > /dev/null; sleep 20; echo \"{\\\"hookSpecificOutput\\\":{\\\"hookEventName\\\":\\\"PermissionRequest\\\",\\\"decision\\\":{\\\"behavior\\\":\\\"allow\\\"}}}\"", timeout: 60}]' observe.json > slow.json`, and start the session with `slow.json` instead of `observe.json`.
2. Ask for `run the bash command touch first.txt`. Note whether the dialog appears at once or only after twenty seconds. If it appears at once, choose the plain yes and note whether the file exists right away.
3. Ask for `run the bash command touch second.txt` and do not answer. Note what happens at twenty seconds: whether the dialog closes by itself and the file exists.
4. Change `timeout` to `5` in `slow.json`, start again, ask once more and do not answer. Note what the dialog does at five seconds and whether it still takes an answer.

**When `idle_prompt` arrives after an interrupted turn.** That no hook fires, and what the transcript gets instead, was tested with the stand-in for the model, see above. Ask for `count from 1 to 300, one number per line` and press `esc` halfway. Wait ninety seconds without typing and note whether a `Notification` with `idle_prompt` is logged, and how long after the event before it.

**Whether a running session picks up hooks installed after it started.** Run `mkdir -p .claude && echo '{}' > .claude/settings.json` in the folder, so the file exists before the session does. Start `claude --setting-sources project,local --model haiku`, with no `--settings`, and send a prompt. From another terminal run `cp <folder>/observe.json <folder>/.claude/settings.json`, with the folder the first command printed. Send a second prompt. Note whether the log shows `UserPromptSubmit` and `Stop` for a `session_id` that never logged a `SessionStart`.

**The session identifiers of the desktop app and the IDE extensions.** The documentation says both share the conversation history of the terminal, which implies the same identifiers. Run `mkdir -p .claude && cp observe.json .claude/settings.json` in the folder, open the folder in the desktop app and in the IDE extension, and send a prompt in each. Then run `claude --resume <session_id>` in a terminal in that folder with a `session_id` from the log: it should continue that conversation. In the default permission mode, ask each for a command that needs permission and note whether `PermissionRequest` is logged; in auto mode it is not, whatever the app.

**The entrypoint the desktop app and the IDE extensions report.** The hooks of the adapter skip a session whose `CLAUDE_CODE_ENTRYPOINT` is `sdk-cli`, so an app that reports that value would never show. In a new, empty folder run `mkdir -p .claude && echo '{"hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "echo \"$CLAUDE_CODE_ENTRYPOINT\" >> entrypoint.log"}]}]}}' > .claude/settings.json`, open the folder in the desktop app and in the IDE extension, and read `entrypoint.log` in it: one line per session that opened. With `claude --init-only` in that folder the line was `sdk-cli` (*tested* on 2.1.333). Step 11 of "Checks by hand" in [`adapters/claude/README.md`](../../adapters/claude/README.md) asks the same of the hooks of the adapter. A session that does not show up there is not proof by itself: hooks the app did not load, a Blossom that is not running or another home folder look the same, so read `entrypoint.log` to see what the app reports.

**Whether the terminal shows a notice for every event while Blossom is closed.** None is expected: the hooks of the adapter end with `|| /usr/bin/true`, so one that cannot connect is a success with no output, and the headless runs showed exactly that. The terminal itself was not looked at; step 9 of "Checks by hand" in [`adapters/claude/README.md`](../../adapters/claude/README.md) does.

**Whether `StopFailure` reaches a command hook in the terminal.** In `claude -p` the hook of the adapter was delivered. Step 10 of "Checks by hand" asks it of an interactive session: a session whose model does not exist fails its first turn at no cost.

**Which process the hooks of an interactive session, the desktop app and the IDE extensions name.** The adapter closes a session when the process its hooks named is gone, and assumes that this process lives as long as the session. In `claude --init-only` and `claude -p` it was the `claude` process. An app that gave its hooks no `CLAUDE_PID` and ran them through a helper that ends before the session does would lose its tile within five seconds of each event. Step 12 of "Checks by hand" in [`adapters/claude/README.md`](../../adapters/claude/README.md) kills a real interactive Claude Code and watches one that is left alone.

### Other agents that run these hooks

The adapter installs its hooks in `~/.claude/settings.json`, and other agents read that file too. Read from their documentation and source on 2 December 2026; none of them was installed or run:

- **Devin CLI** loads the hooks of `.claude/settings.json`, `.claude/settings.local.json`, `~/.claude.json`, `~/.claude/settings.json` and `~/.claude/settings.local.json` "when `read_config_from.claude` is enabled (the default)" (*documented*: [hooks overview](https://docs.devin.ai/cli/extensibility/hooks/overview.md), "Where Hooks Live"). Its payload carries `hook_event_name`, `session_id` and `prompt_id` with the fields of the event; neither that page nor [lifecycle hooks](https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks.md) lists `transcript_path` or `cwd`. It has a `PermissionRequest` event, and it decides with a top-level `decision`, `approve` or `block`, not with the `hookSpecificOutput` of Claude Code. "The `DEVIN_PROJECT_DIR` environment variable is automatically set to the project root directory" for a command hook (*documented*, same page).
- **Grok Build** takes `~/.claude/settings.json` as a global source it always trusts, and `<project>/.claude/settings.json` once the folder is trusted (*source*: [`docs/user-guide/10-hooks.md`](https://github.com/xai-org/grok-build/blob/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8/crates/codegen/xai-grok-pager/docs/user-guide/10-hooks.md)). Its payload has `hook_event_name` with the value of Claude Code, but `sessionId` and the other keys in camelCase, and no `transcript_path`. Its runner sets `GROK_HOOK_EVENT`, `GROK_HOOK_NAME`, `GROK_SESSION_ID` and `GROK_WORKSPACE_ROOT` on every hook process and strips them from the `env` a hook declares ([`runner/command.rs`](https://github.com/xai-org/grok-build/blob/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8/crates/codegen/xai-grok-hooks/src/runner/command.rs), line 221). `GROK_SESSION_ID` is also used outside hooks in that repository, so the hooks test `GROK_HOOK_EVENT`.
- **Trae** reads the hooks of Claude Code once the user turns on its import (*documented*: [automate actions with hooks](https://docs.trae.ai/ide/automate-actions-with-hooks), "Import hooks from Claude Code"). Its payload carries `session_id`, `cwd`, `hook_event_name` and `workspace_roots`, and no `transcript_path`; it has no `PermissionRequest` event. "When executing hook commands" it sets `TRAE_PROJECT_DIR` and, for compatibility, `CLAUDE_PROJECT_DIR` (*documented*: [hook configuration reference](https://docs.trae.ai/ide/hook-configuration-reference), "Environment variables"). That the variable is set for a hook imported from Claude Code too is *supposed*: the page does not tell them apart.

- **Qoder CLI and Qwen Code**, which copied the format of these hooks, do not run them. The documentation of Qoder CLI names no reading of `~/.claude/settings.json`; Qwen Code reads that file only to import MCP servers (*source*: `packages/cli/src/config/claudeMcpImport.ts` at `8bdcf178`). Each has its own adapter, see [qoder.md](qoder.md#the-hooks-of-claude-code) and [qwen.md](qwen.md#the-hooks-of-claude-code), so the guard is not extended for them: `QODER_PROJECT_DIR` and `QWEN_PROJECT_DIR`, which each sets for every hook, are the variables to add if that changes. `CLAUDE_PROJECT_DIR`, which both set too, tells nothing.

- **Devin CLI** has an adapter of its own, see [devin.md](devin.md). Its hooks post only there: these hooks end at `DEVIN_PROJECT_DIR`, and a test of that adapter runs both sets as Devin CLI would. **ZCode** lists these hooks as Legacy and runs them only once the user imports them (*documented*: [Hooks](https://zcode.z.ai/en/docs/hooks)); the guard does not test `ZCODE_SESSION_ID` for that step alone, which would make every user repair these hooks, see [zcode.md](zcode.md#the-hooks-of-claude-code). **Trae** has an adapter of its own, see [trae.md](trae.md#the-hooks-of-claude-code): its hooks post only there, since these end at `TRAE_PROJECT_DIR`, which its hook configuration reference documents for every hook, and a test of that adapter runs both sets as Trae would. **CodeBuddy Code** and **Droid** document no reading of these settings, see [codebuddy.md](codebuddy.md#the-hooks-of-claude-code) and [droid.md](droid.md#the-hooks-of-claude-code).

So, before this guard, a session of Devin CLI would have shown as one of Claude Code, and its `PermissionRequest` would have been held for up to a minute and answered in a shape Devin does not document (*supposed*). The payloads of Grok Build were not dropped: they carry `session_id`, `hook_event_name` and, when the session has a transcript, `transcript_path`, which is all the adapter reads (*source*, see [grok.md](grok.md)), so they would have started sessions as well, and so would those of Trae.

Two guards, one in each place:

- **In the hooks.** `GROK_HOOK_EVENT`, `DEVIN_PROJECT_DIR` and `TRAE_PROJECT_DIR` are the variables each agent documents for its own hook processes; Claude Code sets none of them. A command that finds a value in any ends before `curl`, prints nothing and exits 0, so the agent goes on as if the hook were not there. `CLAUDE_PROJECT_DIR` cannot tell them apart: Grok Build and Trae set it too.
- **In the adapter.** Claude Code documents `transcript_path` among the common input fields of every event ([hooks reference](https://code.claude.com/docs/en/hooks), "Common input fields"), every payload of the research carried it (*tested*, above), and the payload of every hook starts from `session_id` and `transcript_path` in 1.0.38, the release that brought hooks, and in 1.0.41, the one that added `hook_event_name` (*binary*: read in the published packages, not run). So no version the adapter already took lacks it. None of the three agents documents it. A payload without `transcript_path` as text starts and changes nothing, and a permission request without it is answered at once with nothing. The Cursor CLI sends it too, sometimes as `null`, and its events were already ignored.

What is left:

- A session of Claude Code started from a shell where one of the three variables has a value does not report: one started from inside a hook of those agents, or from a terminal that exports one. Whether the terminal of Trae exports `TRAE_PROJECT_DIR` is not known.
- An agent that reads these hooks and sets none of these variables still runs `curl`; the adapter drops its payload unless it carries `transcript_path` as text.
- A hook that ends before reading its standard input may leave the agent with a broken pipe on a large payload, as the headless guard already could. Grok Build ignores that error (*source*: the runner above); what Devin CLI and Trae do is not known.
- None of this was tried with a real agent. Step 19 of "Checks by hand" in [`adapters/claude/README.md`](../../adapters/claude/README.md#checks-by-hand) does.
- Hooks installed before this guard do not have it: they are not the template this Blossom installs, so Settings > Agents says "Its hooks are not the ones this Blossom installs." and offers Repair, which replaces them.

## Shape of the adapter

1. The adapter is the long-lived process Blossom launches, like any other. It listens on a Unix socket in a folder of the user that nobody else can open: `~/Library/Application Support/Blossom/claude/socket`.
2. Claude Code sends each event to that socket with a command hook that runs `curl --unix-socket`. Claude Code waits for the hook, so a payload cannot arrive after a later event, and the adapter answers an observation at once, with an empty response. A headless run sends nothing: its hooks end before `curl` starts.
3. The permission hook is the same call, held open, and what it prints is the answer: the adapter responds with the decision when Blossom answers. An empty response, a `curl` that gives up after sixty seconds and a `curl` that cannot connect all print nothing, which means no decision. The command ignores the curl configuration of the user, which could otherwise print something of its own; see "The adapter" below. The dialog of the terminal is expected to decide then; that is not verified, see above.
4. The adapter translates events into protocol messages.
5. The user installs the hooks once, as an entry in their Claude Code settings.

The adapter was first built with HTTP hooks on port `47821` of `127.0.0.1`. The research preferred them if they could answer a permission, the test showed they can, and they start no process. They were dropped for the port they need. Loopback is shared by every user of the Mac and nothing told one caller from another, so any process of any user could post events, and one that took the port while Blossom was closed received every hook payload and could answer a permission request with allow. A socket in a folder of the user closes both, and only a command hook reaches a socket. The decision is in [../decisions/socket.md](../decisions/socket.md).

The price is a process per event. Twenty posts with the hook of the adapter took a median of 8 milliseconds each on an idle Apple M3 Pro, between 8 and 12, and the same with nothing listening or with a socket left behind. While the same machine was busy with builds the median was 27, between 20 and 63. In the real runs Claude Code logged 10 to 45 milliseconds per hook. An HTTP hook starts no process. What was tested about HTTP hooks above is still true; the adapter just does not use them.

## Scope

One adapter, in `adapters/claude`, written with the TypeScript SDK, and the protocol additions it needs. Start after phase 2 merges: both edit the protocol and the bridge.

## Out of scope

Any other agent. Starting or prompting sessions from Blossom. Reading transcript files, apart from the end of the transcript of a session after `esc`, which came later. Subagents as sessions of their own.

## Tasks

### Confirm the unknowns

Done as far as a headless session can show. The answers are under "Confirmed" above. Two of the questions, and what the tests raised, need an interactive session or another app: they are under "Not verified", with a check to run by hand where one is needed.

- Read the current hooks reference in full and settle every item that was not confirmed with a small experiment against a real Claude Code.
- Done when: this file states each answer, with the Claude Code version it was tested on, or says that it is not verified and how to check it.

### Protocol additions

Built, following the recipe "A new message in the adapter protocol" in [../architecture/overview.md](../architecture/overview.md) and the names of the Agent Client Protocol. Only what something uses now was added, and nothing existing changed, so the protocol version stays `1`. The messages are described in [../architecture/protocol.md](../architecture/protocol.md).

1. The status `requires_action`: a session that waits for the user without a request. It needs you and it is not finished.
2. `session/closed`: a session the user ended in the agent's own interface. It leaves the notch at once and its pending requests are answered `cancelled`. It carries no reason: the host does the same whatever the reason.
3. `$/cancel_request`: the adapter withdraws a request that was answered in the terminal, and the host answers it `cancelled`.

Two conventions, with no new field:

- `completed` is the end of a turn: the agent finished what it was asked and it is the user's turn. The session stays open until `session/closed`.
- `toolCall.title` says what a permission is about, in the agent's own words, with the command or the path in it. It is the one text the request panel shows.

Not built yet, on purpose:

- The current activity of a session exists in the protocol since live, in [modes.md](modes.md). The adapter sends the name of the tool in use: `PreToolUse` of the session itself reports it, or withdraws the one before when it has no name, and `PostToolUse`, `PostToolUseFailure`, `PostToolBatch` or the next `UserPromptSubmit` withdraws it, only while the session is working. The last two are for a tool that never ran: a rejected permission fires neither of the first two. A tool the user interrupts may leave its name until the next prompt, or until Claude Code says it is idle. The tools of a subagent are not reported, and two tools at once show the one that started last until the first of them ends.
- The title of a session and the reason of a status exist since peek. The adapter sends the folder of a session as its title; it sends no reason yet, because the hooks say that a turn failed and not why.
- A subagent needs no message, because it is never a session: its work is reported as its session working and its request as a request of its session, with the subagent named in `toolCall.title`.
- How many subagents a session is running is sent since detail, with the folder of the session as its context and its tool calls as its steps; see [../decisions/hooks.md](../decisions/hooks.md).

- Done when: each addition exists in `crates/protocol`, the SDK, the mock and [../architecture/protocol.md](../architecture/protocol.md), with reducer tests for the new states.

### The adapter

Built in `adapters/claude`, a workspace with the commit scope `claude`. It reports sessions and their status. Its requests are under "Permissions" below.

- The process listens on the Unix socket `Library/Application Support/Blossom/claude/socket` under the home folder of the user, never under the working directory. It reads the payload of a hook, answers at once with an empty response, and translates the payload afterwards. Only the hook of `PermissionRequest` is held; see "Permissions". A hook it fails to handle still gets an empty response, never an error page, and the failure goes to standard error. When it cannot listen it says why on standard error and exits with a failure.
- Before it listens it makes the place its own, in this order:
  1. A path longer than 103 bytes is refused. Bun would listen on it, but `curl` cannot reach a socket whose path does not fit in a `sockaddr`, which holds 104 bytes on macOS.
  2. The folder `claude` is created with the mode `0700`. It must be a folder of its own, not a symbolic link, and belong to the user, or the adapter refuses it. Any other mode it has is set to `0700`.
  3. A symbolic link at the path of the socket is removed without being followed: a link to another listener would otherwise make the adapter exit as if it were already running, while the hooks talked to that listener. If anything else is at the path, the adapter connects to it. An answer means another adapter is alive, and this one exits: one Blossom at a time. A refused connection means a socket nobody listens on, left by an adapter that was killed, and the file is removed. Anything else, such as a file that is not a socket, is refused and left in place.
  4. The socket is created under a umask of `0177` and then set to `0600`, so it never exists with a wider mode. macOS checks that mode on every connection (*tested*: a socket of mode `000` refused its own user).
- The socket is removed when the adapter ends because its standard input closed, and only while the file at the path is still the one it created. Bun removes whatever is at the path when its server stops (*tested* on Bun 1.4.5), so the adapter stops the server only then. An adapter that is killed leaves its socket behind, and the next one replaces it.
- `adapters/claude/settings.json` is a Claude Code settings file that holds only the hooks: twelve command hooks, one per event, each the same `curl` that posts the payload from its standard input to the socket, which it finds through `$HOME`. `SessionStart` has no hook: a session that only opened has nothing to show. The command names `/usr/bin/curl` in full, so nothing earlier in the `PATH` of the session, such as a folder of the project, can run in its place and answer a permission. Its first argument is `-q`, the only place where `curl` obeys it, which keeps `curl` from reading the configuration of the user: `~/.curlrc`, `~/.config/curlrc` and the files `CURL_HOME` and `XDG_CONFIG_HOME` point at. A `write-out` line in one of them is printed even when the connection fails, and `--output /dev/null` does not cover it. Without `-q` every hook printed what the file said, with nothing listening, and that could be an allow decision (*tested* with curl 8.7.1, for each of the four places). `claude --settings` takes it as it is. The command is repeated in every hook, so the file can be merged into the settings of the user as it is.
- The hook of an observation is quiet and short: `--silent`; `--output /dev/null`, because Claude Code reads what the hook of some events prints; `--max-time 1`; and `|| /usr/bin/true`, so that a closed Blossom is never an error. `true` is named in full, like `curl`: a shell function of that name, exported into the environment of the session, would otherwise run and could print a decision. With no socket, or with one nobody listens on, `curl` fails at once. With an adapter that is alive and does not answer, as when Blossom is suspended, every event waits that second and a permission request its sixty, with no decision at the end (*tested* with a stopped adapter: 1.05 and 60.04 seconds). That is the bound. None is `async`: Claude Code does not wait for an asynchronous hook, so its payload could arrive after that of a later event. None sets a `timeout`: `curl` ends by itself within a second, inside the second and a half the `SessionEnd` hooks of the user share (*documented*).
- The hook of `StopFailure` starts with `trap '' TERM;`. Claude Code terminates a command hook of that event at once in `claude -p`, and a hook that ignores the signal finishes.
- A headless run started from a terminal never reaches Blossom, as the maintainer decided. Every command starts with `/bin/test "${CLAUDE_CODE_ENTRYPOINT-}" = sdk-cli ||`, after the `trap` in the hook of `StopFailure`: when the entrypoint is `sdk-cli` the test succeeds and the command ends there, with nothing printed, the status 0 and no `curl`. With the variable unset, or with any other value, the `curl` runs as before; the `-` in the expansion keeps a shell that refuses unset variables from failing there. So a `claude -p` run shows no tile, raises no request and is denied at once what it would be denied without Blossom. `test` is named in full, like `curl` and `true`: a shell function named `test` or `[`, exported into the environment of the session, changes nothing (*tested*). The signal is the one under "What the research found": `sdk-cli` in `claude -p` and in `claude --init-only` on 2.1.332 and 2.1.333, and `cli` in a terminal session, seen once. Of the values tried, each one that was already in the environment was kept, except `cli`: started with `claude-vscode`, `claude-desktop` or `sdk-ts` preset, `claude --init-only` gave its hooks that same value, and so did `claude -p` with `claude-vscode`; started with `cli`, both gave them `sdk-cli` (*tested* on 2.1.333). A headless run started where another entrypoint is already set keeps it, as one started from inside a session of an app that sets its own would: it is not skipped and still shows (*tested* by starting `claude -p` with `claude-vscode` set). And an interactive session started where `sdk-cli` is already set may keep that value and never show; that was not tried. So an app that sets its own value before it runs Claude Code is not taken for a headless run; that the desktop app and the IDE extensions do set theirs is what the documentation of Claude Code says, and is not verified. If one of them reports `sdk-cli`, its sessions do not show. What a program that runs Claude Code through the Agent SDK reports was not looked at either: only `sdk-cli` is skipped, so a run that reports anything else shows up.
- Other agents that run these hooks skip them; see "Other agents that run these hooks" below. Every command tests, right after the headless run, `/bin/test -n "${GROK_HOOK_EVENT-}${DEVIN_PROJECT_DIR-}${TRAE_PROJECT_DIR-}" ||`: when any of the three has a value the command ends there, with nothing printed, the status 0 and no `curl`, in `sh`, `bash` and `zsh`, and in a shell that refuses unset variables (*tested* by the hook tests, without those agents).
- Because the shipped hooks skip a headless run, a headless verification needs a scratch copy of the settings with the test taken out of every command. Such a copy stands in for an interactive session. The runs below that are older than the test used the settings as they were.
- Every command names a process, with `--header "Blossom-Process: ${process-}"` in its `curl`. A `case` before the `curl` sets `process`: the variable `CLAUDE_PID`, in which Claude Code gives its hooks its process identifier, when it holds only digits and no more than ten of them, and else the parent of the shell that runs the hook, `${PPID-}`. The length is bounded because a value of hundreds of thousands of digits, exported a second time as `process`, left no room to start `curl` or `true`, and the hook ended with an error (*tested*). With both empty `curl` sends no header, and the `-` keeps a shell that refuses unset variables from failing. Every variable a command names but `HOME` has that modifier, `${CLAUDE_PID-}` and `${process-}` included, because an agent that loads these hooks, Grok Build, refuses to start a command that names a variable it does not have without one, and records a failed hook for each event (*source*, see [grok.md](grok.md)); a test of the hooks checks it.
  - `CLAUDE_PID` was the process identifier of `claude` in the hooks of headless runs on 2.1.332 and 2.1.333, in `claude --init-only` on the second, and there Claude Code replaced a value of that name it was started with (*tested*).
  - The parent of the shell was that same process in the headless runs: `$PPID` equalled `CLAUDE_PID` in `claude --init-only`, and it was the process identifier of `claude` in the ten events of a `claude -p` run (*tested* on 2.1.333). It is not when `CLAUDE_CODE_SHELL_PREFIX` is set: Claude Code then runs the hook as `'<prefix>' '<command>'`, the parent of the shell of the hook is that wrapper, and the wrapper ends with the hook (read from the 2.1.333 binary, and *tested*). That is why `CLAUDE_PID` comes first: with a wrapper set, the header carried the process identifier of `claude`.
  - The shell sets `$PPID` itself: a variable of that name in the environment is replaced, in `sh`, `bash`, `zsh` and `dash` (*tested*). `CLAUDE_PID` is an ordinary variable, and a Claude Code that did not set it would pass on the one it was started with. That is why only digits are taken from it. `curl` writes a header value as it is: with a carriage return and a line break in it the value added a header line, and with a blank line and a `Content-Length` it ended the headers and its rest became the body, so the adapter read a payload of the attacker in place of the real one, a `PermissionRequest` for another command included (*tested* with curl 8.7.1, before the `case`). With the `case` such a value is not used and the real payload arrives, which a test pins. The listener takes the header only when it is a positive integer; anything else, more than one header and no header are no process.
  - A header prints nothing, so what a hook prints is what it printed before.
- The adapter keeps one entry per `session_id`: its status and the last one it reported, the process that last reported for it, whether a subagent stopped since the last prompt, the tool calls of its turn, the subagents that run and, while a question is open, the thread that asked it. It reports a status only when it changes. An event that names no process keeps the one the session had.
- A Claude Code that is killed or crashes sends no `SessionEnd`, so the adapter asks the system. Every five seconds, a time `main.ts` holds, it asks whether the process of each session still exists, with `process.kill` and the signal `0`, which sends nothing. A process exists unless the answer is `ESRCH`, that there is no such process; one that answers `EPERM`, because it belongs to another user, exists. A session whose process is gone is closed exactly as `SessionEnd` closes it: its pending requests are withdrawn, `session/closed` is sent and the entry is forgotten. So the session of a Claude Code that was killed leaves the notch within five seconds. A session with no known process, which is what hooks installed from an earlier version give, is left alone: it stays until Blossom restarts, as before.
- What the adapter watches is the process the last hook of the session named, and it closes the session when that process is gone. That this process lives as long as the session was seen in headless runs only; an interactive session, the desktop app and the IDE extensions were not looked at, see "Not verified". The limits:
  - A process identifier the system gave to another process keeps the dead session until that process ends too.
  - A hook run through a wrapper by a Claude Code that gives no `CLAUDE_PID` names the wrapper. The tile then leaves within five seconds of each event and comes back with the next. Not seen: 2.1.332 and 2.1.333 give `CLAUDE_PID`.
  - With two live Claude Code processes on one session, as after a resume in a second terminal, the last one to report is the one watched. When it dies the session is closed while the other lives, until the next event of the other starts it again.
- It reads `session_id`, `hook_event_name`, `transcript_path`, `tool_name`, `tool_use_id`, `tool_input`, `permission_suggestions`, `notification_type`, `agent_id`, `agent_type`, `background_tasks`, `cwd` and `prompt` from the payload, of which it keeps only the title the first line of the prompt gives, and the header `Blossom-Process` of the request. A payload without the first three as text is dropped, and a permission request without them is answered at once with nothing: see "Other agents that run these hooks" below for why `transcript_path` is one of them. Every other field is ignored. An event it does not know changes no status and starts no session.
- A session the adapter does not know is started by an event that would give it a status or raise a request, and by no other. That is one rule, read from the same translation as the table below, not a second list: a prompt, a tool event, the events of a real subagent, `Stop`, `StopFailure`, a permission request that is shown, and a `Notification` that makes a session wait. `SessionStart`, which hooks installed from an earlier version still send, starts nothing, and neither do `SessionEnd`, an `idle_prompt` or any other notification, an event the adapter does not know, the subagent events of Claude Code's own agents, and a `PermissionRequest` that raises no request. Once a session is known, every event acts on it as before.
- So a session shows nothing before its first prompt, as the maintainer decided, and three things follow, none of them built apart: after `/clear` the old session closes and the new one appears at its next prompt; a resumed session appears at its next prompt; a session that was already working when Blossom started appears at its next event. A session that opens and closes with no prompt never appears.

| Claude Code event | The adapter sends |
|---|---|
| An event that sends a status or a request below, with a `session_id` it does not know | `session/started`, before anything else, and then `session_info_update`: the first line of the prompt as the title, the repository of `cwd` as the project and its branch, with the branch as the one label of `context_update`; before a prompt titles it, the branch as the title, or outside a repository the name of the folder, whose characters that act or hide are shown as their escapes. Nothing comes from the home folder, whose name is the account. At every later event of the session the branch is read again, at most once every five seconds, and a field is sent only when it changed; the folder of a subagent's event is never used. A started session is working; see [../decisions/names.md](../decisions/names.md) |
| `SessionStart`, from hooks installed earlier | Nothing |
| `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PostToolBatch`, `SubagentStart`, `SubagentStop` | `working` |
| `PreToolUse` of the session itself, while it works | `activity_update` with the words of its step, below, after the status |
| `PostToolUse`, `PostToolUseFailure`, `PostToolBatch`, `UserPromptSubmit` of the session itself, while it works | `activity_update` with a blank activity, which withdraws it |
| `PreToolUse` of the session itself | `plan` with one more step in progress, saying what the call does: the `description` of `Bash`, `Task` and `Agent`, never the command; the verb and the name of the file of `Read`, `Edit`, `MultiEdit`, `Write` and `NotebookEdit`; a label for any other tool. The last fifty calls of the turn are kept |
| `PostToolUse` or `PostToolUseFailure` of the session itself | `plan` with that call completed or failed, found by `tool_use_id`, or else the oldest call of that tool that runs |
| `PostToolBatch`, `Stop`, `StopFailure`, and `Notification` with `idle_prompt`, of the session itself | `plan` with every call that still runs failed: it never reported |
| `UserPromptSubmit` of the session itself after a `completed` or `failed` it reported | `plan` with no steps, for a new turn. A prompt the session starts by itself while it still works keeps the steps of the turn |
| `SubagentStart` with an `agent_type`, `SubagentStop` of a subagent it counted | `subagents_update` with how many run, counted by `agent_id`. A stop without a start sends nothing |
| `Stop` that lists no running subagent, `StopFailure` | `subagents_update` with zero, when any was counted: a subagent that was killed never stops |
| `PermissionRequest` | `session/request_permission`, and no status: a pending request already makes the session need you. For `AskUserQuestion` with one to four questions of one choice, `elicitation/create` instead, see [questions.md](questions.md); for `ExitPlanMode` with a `plan`, a permission to approve it, with the plan as its content. Nothing for any other `AskUserQuestion`. See "Permissions" |
| `PreToolUse` for `AskUserQuestion` or `ExitPlanMode` | `requires_action`. While that question is open, the tool, subagent and stop events of the other threads of the session send nothing. A thread is the session itself or one subagent, told apart by `agent_id` |
| `SubagentStart` or `SubagentStop` with an empty or missing `agent_type` | Nothing. It is an agent of Claude Code itself, such as the one that compacts, and no `Stop` follows it |
| `Stop` | `completed`, or `working` while `background_tasks` lists a subagent with the status `running`. After a real subagent stopped since the last `UserPromptSubmit`, `completed` is sent one second later, and not at all if the status changes first. See "A session with a quick subagent is done once" below |
| `StopFailure` | `failed` |
| `Notification` | `requires_action` for `permission_prompt` and `elicitation_dialog`. `completed` for `idle_prompt` when the session works or waits: Claude Code waits at its prompt, which also ends a wait. Nothing for a failed session or one the adapter does not know, and nothing for any other type |
| `SessionEnd` | `session/closed`, and the entry is forgotten. Nothing for a session it does not know |
| No event: the process that last reported for a session no longer exists | `session/closed`, and the entry is forgotten, as after `SessionEnd`. Asked every five seconds |

A `requires_action` that came from a `Notification` names no thread. Unless a question is open as well, the next prompt, tool, subagent or stop event of the session ends it, also one of a subagent that works while the dialog is still open; after a subagent stopped, a `Stop` that completes the session ends it a second later, as below.

**A session with a quick subagent is done once.** A background subagent that ends before its turn does leaves nothing in `background_tasks`, so the `Stop` of that turn looks like the end of the work. The session then starts a turn by itself to read what the subagent reported, 24 milliseconds later in the runs, and stops again: `completed`, `working` and `completed` for one piece of work. So the adapter remembers, per session, that a real subagent, one with an `agent_type`, stopped since the last `UserPromptSubmit`. After that a `Stop` with no running subagent does not send `completed` at once. It sends it one second later, a time `main.ts` holds, unless the status of the session changes first:

- The `UserPromptSubmit` of the turn the session starts makes it working, which is what Blossom still shows, so nothing is sent. The prompt resets the mark, and the `Stop` of that turn sends `completed` at once.
- `StopFailure`, a question, a notification that makes the session wait and `SessionEnd` apply as always, and no `completed` follows. Neither does one follow a session closed because its process is gone.
- An event that changes no status, such as a second `Stop` from hooks installed twice, leaves the wait as it is.

A turn in which no subagent stopped is done at once, as before, and so is the turn that follows a subagent that outlived its own. The price is one second: a turn in which a subagent stopped, and that the session follows with no turn of its own, is done a second late. Not tried: a subagent that runs in the foreground, which may be such a turn, and two subagents that end in one turn, where the session may start a turn for each and then be done once per turn. Counting the task notifications was discarded: not every payload carries them.

The runs of 30 November 2026 below are kept as they were made. They are older than two changes: a session then started with its first event of any kind, so `session/started` came with `SessionStart`, when the session opened, and the hooks did not skip headless runs. The runs of 1 December 2026 after them show what the adapter does now.

Verified on Claude Code 2.1.333 on 30 November 2026, when the hooks were HTTP hooks on the port, with headless runs in a temporary folder, the hooks passed by `--settings`, and a program in the place of Blossom that printed what the adapter wrote:

- `claude --init-only`: `session/started`, then `session/closed`.
- A prompt with no tool: `session/started`, `completed` when the turn ended, `session/closed` when the process exited.
- Two `claude -p` at once, one of them with a tool: two session identifiers, each with its own `completed` and its own `session/closed`.
- A subagent that outlived the turn: one `session/started`. The `Stop` that listed the running subagent sent nothing, and `completed` came once, after the turn the session started by itself.
- A subagent that ended before the turn did: one `session/started`. `Stop` listed no running subagent, so the adapter sent `completed`. The turn the session starts by itself came 24 milliseconds later and sent `working`, and its `Stop` sent `completed` again. A quick subagent therefore finished its session twice then. Since 1 December `completed` waits for that turn, and such a session is done once: see the run below.
- Closing the standard input of the adapter ended the process and freed the port. So did terminating the app that had launched it.
- A second adapter, started while the first held the port, logged the failure and exited with code 1.

Verified again over the socket, on Claude Code 2.1.333 on 30 November 2026, the same way, with a copy of the settings whose hooks named a socket in a scratch home folder instead of `$HOME`:

- `claude --init-only`: `session/started`, then `session/closed`.
- A prompt with no tool: `session/started`, `completed` when the turn ended, `session/closed` when the process exited.
- A model that does not exist: `session/started`, `failed`, `session/closed`. The hook of `StopFailure` reached the adapter, and it did in three more runs with the `trap` taken out of the copy.
- With Blossom closed, once with no socket and once with the socket of an adapter killed with `SIGKILL`: every hook ended as a success with no output within 12 to 45 milliseconds, and the run finished as it does without hooks.

Without Claude Code, on the same day:

- The folder showed `drwx------` and the socket `srw-------`.
- A second adapter, started while the first listened, logged `another adapter is listening on` and the path, and exited with code 1. The first kept answering.
- An adapter killed with `SIGKILL` left its socket. Hooks posted to it ended at once with success, and the next adapter replaced it and listened.
- Closing the standard input of the adapter ended the process with code 0 and removed the socket.
- A folder that was a symbolic link, and a home folder that made the path 128 bytes long, each made the adapter log why and exit with code 1. The long path created nothing.
- The program in the place of Blossom read nothing but protocol messages from the standard output of the adapter in any of these runs.

Not run again over the socket then: two sessions at once and the two subagent runs. They exercise the translation, which did not change until `completed` waited after a subagent; that has a run of its own below.

Verified on Claude Code 2.1.333 on 1 December 2026, once a session waited for its first prompt and the hooks skipped headless runs. The runs were headless, in a temporary folder, with a program in the place of Blossom that printed what the adapter wrote, a scratch home folder, and copies of the settings whose hooks named the socket in that folder. Three of them called the model.

With the copy as shipped, the test in place. These two ran with the test as `"$CLAUDE_CODE_ENTRYPOINT"`; `claude --init-only` was run again with the final `"${CLAUDE_CODE_ENTRYPOINT-}"`, and the adapter received nothing then either:

- `claude --init-only`: a listener in the place of the adapter received nothing, and the adapter, in its place again, sent nothing. The hook of `SessionEnd` ended with the status 0.
- A `claude -p` prompt that asked for `touch probe.txt` in the default permission mode: the adapter sent nothing, so neither a session nor a request. The hooks of `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PostToolBatch` and `Stop` each ended with the status 0 and no output in 5 to 12 milliseconds, that of `PermissionRequest` in 5. The call was denied at once, no file was created, and the run took 2.4 seconds: what it does without Blossom.

With a copy that has the test taken out of every command, which stands in for an interactive session:

- `claude --init-only`: the listener received `SessionEnd` and nothing else, and the adapter sent nothing. A session that opened and closed with no prompt never appeared.
- A prompt with no tool: `session/started` when the hook of `UserPromptSubmit` ran, `completed` when the turn ended 2.4 seconds later, `session/closed` 29 milliseconds after that.

With the thirteen hooks of the earlier version, `SessionStart` among them and no test, as an install that was not renewed has them:

- `claude --init-only`: the listener received `SessionStart` and `SessionEnd`, and the adapter sent nothing.
- A prompt with no tool: the hook of `SessionStart` was delivered and the adapter sent nothing; `session/started` came 53 milliseconds later, with the prompt, then `completed` and `session/closed`.

Without Claude Code, on the same day, the commands of `PreToolUse`, `PermissionRequest` and `StopFailure` as shipped, each run by `/bin/sh -c` in a scratch home folder with the entrypoint `sdk-cli`, `cli` and unset:

- With a listener on the socket that answered every post with an allow decision: with `sdk-cli` the listener received nothing and the three printed nothing; with `cli` and with the variable unset each post arrived, and only the hook of `PermissionRequest` printed the decision.
- With nothing listening: nothing printed, whatever the entrypoint.
- With a shell function named `test`, and then one named `[`, exported into the environment, each printing an allow decision and succeeding: every result above was the same. The shell does import them: a plain `test` in the same environment ran the function.
- Every command ended with the status 0 in every case.

Verified on Claude Code 2.1.333 on 1 December 2026, once every hook named the process of Claude Code, the same way: headless, in a temporary folder, a scratch home folder, and a copy of the settings with the test taken out of every command and the socket of that folder. Two of the runs called the model.

- `claude --init-only`, with a listener in the place of the adapter: the hook of `SessionEnd` arrived with the header `Blossom-Process`, and its value was the process identifier of that `claude`.
- `claude --init-only` started with `PPID=evil` in its environment, with a hook that wrote down what it saw: the shell was `/bin/sh`, its parent was `claude`, and `$PPID` and `CLAUDE_PID` were both the process identifier of that `claude`.
- A prompt that launched a subagent in the background, with the same listener: ten events arrived, `UserPromptSubmit`, `PreToolUse`, `SubagentStart`, `PostToolUse`, `PostToolBatch`, `Stop`, `SubagentStop`, `UserPromptSubmit`, `Stop` and `SessionEnd`, each with the process identifier of that `claude` in the header, those of the subagent included.
- A `claude -p` that was asked to count from 1 to 400, killed with `kill -9` a second after the adapter sent `session/started`: the adapter sent `session/closed` 1.4 seconds after the kill, at its next check, with no `completed` before it. Claude Code sent no `SessionEnd`.

Those four runs sent `$PPID` alone. The header then became `${CLAUDE_PID:-${PPID-}}`, and two more runs of `claude --init-only`, which calls no model, were made with it on the same day, with the listener. The `case` that takes only digits came after those: one more `claude --init-only` was run with it, and the listener received the process identifier of that `claude`. No `claude -p` was run with either: there the header is `CLAUDE_PID` if Claude Code gives one, and else the `$PPID` the ten events above carried.

- With `CLAUDE_CODE_SHELL_PREFIX` set to a script that runs its argument with `/bin/sh -c`: the script ran as a process of its own, with that `claude` as its parent and in `CLAUDE_PID`, and the listener received the process identifier of that `claude`. With `$PPID` alone it would have been the process of the script, which was gone when the hook ended.
- Started with `CLAUDE_PID=evil` and `PPID=evil` in its environment: the listener received the process identifier of that `claude`.

Without Claude Code, on the same day:

- With a variable `PPID` set to `evil` in its environment, each of `/bin/sh`, `/bin/bash`, `/bin/zsh` and `/bin/dash` printed the process identifier of its parent for `$PPID`, and for `${CLAUDE_PID:-${PPID-}}` with `CLAUDE_PID` unset or empty, also under `nounset`; with `CLAUDE_PID` set they printed that.
- The shipped command run as Claude Code runs a hook with a prefix, `/bin/sh -c "'<wrapper>' '<command>'"`, against a listener that showed the request as sent: with no `CLAUDE_PID` the header named the wrapper, and with `CLAUDE_PID` the process in it. With a line break and a second header in `CLAUDE_PID`, `curl` sent two header lines; with `evil`, that word. Nothing was printed, and the status was 0. That was before the `case`: now neither value is used and the header names the parent.
- The tests run every command with `CLAUDE_PID` set, empty and unset, through a wrapper with and without it, and with a `PPID` in the environment that holds a line break and a second header. Through the listener of the adapter, a `CLAUDE_PID` that is a word, negative, two numbers, two header lines or a whole forged request gives the parent of the shell and the real payload, and zero leaves the event with no process. Every one of those runs ends with the status 0 and prints nothing.

Verified on Claude Code 2.1.333 on 1 December 2026, once `completed` waited after a subagent, the same way, with the adapter and a program in the place of Blossom. One run called the model: a prompt that launched one general-purpose subagent in the background and then answered with one word. The subagent ended before the turn did. The hooks are from the debug file of Claude Code and the messages from the program, all within one minute:

| Second | Hook of Claude Code | The adapter sent |
|---|---|---|
| 49.609 | `UserPromptSubmit` | `session/started` |
| 51.863 to 51.926 | `PreToolUse` and `PostToolUse` for `Agent`, `SubagentStart`, `PostToolBatch` | Nothing |
| 52.963 | `SubagentStop` | Nothing |
| 53.736 | `Stop` | Nothing: `completed` waits |
| 53.760 | `UserPromptSubmit`, the turn the session starts, 24 milliseconds later | Nothing: the session was still working |
| 54.951 | `Stop` | `completed`, the only one |
| 54.974 | `SessionEnd` | `session/closed` |

The run with the listener above, made before it, was the other case: the same prompt, and the subagent outlived the turn by 58 milliseconds, with its `Stop` listing it as running. Which of the two a prompt gives is a race.

Not verified against a real session, because each needs an interactive one or another app: that an interactive session in the terminal shows up with the shipped hooks, which rests on the one time its entrypoint was seen to be `cli`; that the process its hooks name lives as long as the session, and the same for the desktop app and the IDE extensions; what the desktop app and the IDE extensions report; `/clear` and a resumed session, which the tests cover as sequences of payloads; `AskUserQuestion`, `ExitPlanMode`, every `Notification`, `/compact` and an interrupted turn as the adapter sees it: the mark it reads in the transcript was seen with a logger of raw hooks and the stand-in for the model, and the adapter read it from that transcript, not from a live session. The tests in `adapters/claude/tests` cover how they are translated, with payloads shaped like the captured ones, and the tests of the socket cover the folder, the modes and the socket left behind. The open question that outlives the events of other threads has a test and no real run. What the notch draws was not looked at either: the tile and its badge are left to check by eye.

- Done when: a real session shows the Claude Code tile from its first prompt; the end of the turn turns it to done and the next prompt to working; closing the session removes it at once; a subagent adds no session; several sessions at once stay separate; closing Blossom ends the adapter.

### Permissions

Built in `adapters/claude`. Answering from Blossom allows or denies the tool in Claude Code, and "always allow" adds the rule for the session only, never to a settings file.

- The hook of `PermissionRequest` in `adapters/claude/settings.json` is the same `curl` without `--output`: what the adapter responds is what the hook prints, with nothing else, and that is the decision. It has `--fail`, so a response with an error status prints nothing, and `--max-time 60` under a `timeout` of sixty-five seconds, so `curl` ends by itself before Claude Code cancels the hook, and the adapter sees the connection close.
- A permission that got no answer never becomes allow. With Blossom closed, the adapter gone, the sixty seconds over or any other failure, the hook prints nothing, whatever the curl configuration of the user says, and exits with 0, which Claude Code reads as no decision. Whether the terminal shows its own dialog while the hook is pending is not verified; if it does not, sixty seconds is the longest the terminal waits for Blossom.
- The adapter holds the response of that hook until there is a decision, for seventy-five seconds at most, above both limits of the hook. It keeps that time itself, and `main.ts` gives it to the listener, so a test can give a shorter one. On the port `server.timeout` of Bun closed the request; over a Unix socket Bun 1.4.5 ignores it and never closes a held request that carried a body (*tested*: with seventy-five seconds set, a request nobody answered was still open after a hundred). A request that nobody closes, such as a forged one, gets an empty response then and is withdrawn.
- A `PermissionRequest` becomes a `session/request_permission` of its session, and changes no status. An `ExitPlanMode` without a `plan`, and an `AskUserQuestion` that is not one to four questions of one choice, raise no request and get an empty response at once: the session already waits for the user since their `PreToolUse`. An `ExitPlanMode` with a `plan` raises a permission to approve it; see [../decisions/content.md](../decisions/content.md). So does a payload without a `tool_name`, which has nothing to show. An `AskUserQuestion` of one to four questions, none a multiple choice, raises a question instead, held and withdrawn like a permission; see [questions.md](questions.md). The run a question answered in Blossom is expected to have is the call with the answers it was allowed with, which is the input its `PostToolUse` carries. A `PermissionRequest` that raises a request starts a session the adapter does not know; one that raises none does not.
- `toolCall.title` is the command for `Bash`, after the other fields of its input as compact JSON when it has any besides `description`: `dangerouslyDisableSandbox`, `run_in_background` and `timeout` are part of what is approved, as in `{"dangerouslyDisableSandbox":true} rm -rf build`. They come first so that a long command cannot push them out of sight. The description stays out: it is the agent's own summary and could contradict the command. For any other tool it is the name of the tool followed by the first of `file_path`, `notebook_path`, `path`, `url`, `query` and `pattern` its input has, or else by the input as compact JSON, or by nothing when there is no input. A tool of an MCP server, whose name starts with `mcp__`, always shows its whole input as compact JSON: the title is the one text the user approves, and the short form could hide the rest of the input of a tool Blossom does not know. The request of a subagent starts with its `agent_type`: `general-purpose: touch sub.txt`.
- In the whole title, the name of the subagent included, every control character, format character and line or paragraph separator of Unicode is replaced by its escape: `\n`, `\t`, `\r`, or the code point, as in `\u202e`. Forty line breaks, a right-to-left override or an escape sequence would otherwise push the command out of sight or make it read as another, and an `agent_type` with line breaks could pass for an answer. A joiner inside an emoji is one of them and shows as `\u200d`. It is not every character that hides text: blank characters that are letters or spaces to Unicode pass, a backslash is not escaped, so a line break and the two characters `\n` look the same, and a long or padded command can still end below what the panel shows. The title has no length limit. One with half of a surrogate pair is not valid text: the host drops the request, nobody answers, and the hook ends without a decision at its time limit (read from the code of the host, not tried).
- The options are Allow, Reject and, only when `permission_suggestions` holds an `addRules` entry that allows, Always. The adapter reads the `rules` of the first such entry, each a `toolName` that names one tool and a `ruleContent` with more than wildcards, colons and blanks; with no rule, or one without such content, with a pattern for a tool name, of another shape or with any other field, there is no suggested rule and no Always. A rule without content allows the whole tool for the session, and the panel shows the command, not the rule. A rule with content can still be a pattern wider than the command shown. There is no "always reject".

| Answer in Blossom | The hook answers |
|---|---|
| Allow | `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}` |
| Always | The same, and in the decision `"updatedPermissions"` with one entry built from the suggested one: `"type": "addRules"`, its `rules`, `"behavior": "allow"` and `"destination": "session"`. Every other key of the suggestion is dropped |
| Reject | The decision `{"behavior":"deny","message":"Rejected in Blossom."}`. Claude Code gives the message to the agent |
| `cancelled`, an option the adapter did not offer, or an outcome of another shape | An empty response: no decision, and Claude Code decides by itself |

The adapter withdraws a pending request with `$/cancel_request` and, if its hook is still open, answers it with an empty response:

| When | Which requests |
|---|---|
| The hook closes its connection: `curl` gave up after sixty seconds, or Claude Code ended the hook or the session | That request |
| Seventy-five seconds pass | That request |
| `PostToolUse` or `PostToolUseFailure` with the same `tool_name` and an equal `tool_input` | One request at most. If a request for that call was allowed in Blossom, this is its run, and nothing is withdrawn. Otherwise the oldest pending request of the same thread for that tool and input: the tool ran, so it was answered elsewhere. Of two identical calls that wait at once, the other stays until it is answered or a run of its own reports |
| `PostToolBatch` | Every request of the same thread. A tool denied in the terminal fires only this |
| `Stop` or `UserPromptSubmit` | Every request of the session itself |
| `SubagentStop` | Every request of that subagent |
| `StopFailure` or `SessionEnd` | Every request of the session |

A tool that ran settles one request, never two. A `PostToolUse` names a tool and its input, not the request it belongs to, so the adapter counts. A request allowed in Blossom, with Allow or Always, makes it expect one run of that call: the same session, thread, tool and input. A `PostToolUse` or `PostToolUseFailure` for that call first uses up such an expected run and withdraws nothing; with none expected it withdraws the oldest pending request for the call. A rejected request expects no run, and neither does one that got no decision or was answered after its withdrawal. An expected run is forgotten by the events that withdraw the requests of its thread: `PostToolBatch` of the thread, `Stop` or `UserPromptSubmit` for the session itself, `SubagentStop` for that subagent, `StopFailure` and `SessionEnd` for all of them, and a session closed because its process is gone. So a run that never reports, as when the call had already been denied in the terminal, cannot be taken for a run of a later batch or turn. An identical call later in the same batch can be: when request A was allowed in Blossom and its tool never reports, and an identical request B is raised in the same thread before the batch ends and is answered in the terminal, the `PostToolUse` of B uses up the run A expected, and B stays in the panel until `PostToolBatch` withdraws it. An expected run has no time limit of its own either: for a subagent that sends nothing more, it stays until `StopFailure`, `SessionEnd` or the end of the process. Before, a `PostToolUse` withdrew every pending request for the call: with two identical calls waiting, allowing the first in Blossom took the second out of the panel when the first ran, and the user still had to answer it.

A thread is the session itself or one subagent, told apart by `agent_id`. An answer in Blossom that crosses a withdrawal does no harm: the SDK sends no cancellation after the answer, and Claude Code ignores a decision that comes late (*documented*).

The runs below are older than the test that makes the hooks skip a headless run. Run again, they need a copy of the settings without it.

Verified on Claude Code 2.1.333 on 30 November 2026, when the hooks were HTTP hooks on the port, with five headless runs of `claude -p` in the default permission mode, the hooks passed by `--settings`, and a program in the place of Blossom that answered each request:

- Allow: `touch allowed.txt` raised a request with that command as its title and the options Allow and Reject, and the file was created.
- Reject: no file, and the result of the tool was `Rejected in Blossom.`
- `cancelled`: the adapter returned no decision, and `claude -p`, with nobody else to ask, denied the call.
- Always: `node -e 'console.log("same")'` twice in one prompt. The first raised a request that offered Always; the second raised none and ran. No `.claude` folder appeared in the project.
- A copy of the settings with a timeout of three seconds and nobody answering: the adapter sent `$/cancel_request` three seconds after the request, and `claude -p` denied the call.
- A subagent: its request had the title `general-purpose: touch sub.txt` and the `sessionId` of the session that started it. The file was created.
- An answer that came after twelve seconds, longer than Bun leaves an idle connection open: the hook got it and the command ran. No `permission_prompt` notification arrived while the hook waited.
- A command that creates a file in the project came with no rule to add, so it offered no Always, as the research found.

With `curl` in the place of Claude Code, on the port: a held hook got its decision after 65 seconds, and one that nobody answered was closed after 76, with its request withdrawn; an outcome of another shape from the host, and a handler that threw, each got an empty response with the status 200; a `PostToolUse` with the same tool and an equal input, its keys in another order, withdrew the request and the hook got an empty response, while one with another input and one of another thread did not; a client that gave up after two seconds withdrew its request.

Verified again over the socket, on Claude Code 2.1.333 on 30 November 2026, with three headless runs of `claude -p` and the same program:

- Allow, Reject and Always in one run: `touch allowed.txt` raised a request with that command as its title and the file was created; `touch rejected.txt` created no file and the result of the tool was `Rejected in Blossom.`; `node -e 'console.log("same")'` twice raised one request, which offered Always, and both ran. No `.claude` folder appeared in the project.
- A copy of the settings with `--max-time 3` and a `timeout` of five seconds, and nobody answering: the adapter sent `$/cancel_request` three seconds after the request, the hook ended as a success that printed nothing, and `claude -p` denied the call.
- Blossom closed, once with no socket and once with the socket of a killed adapter: the hook of `PermissionRequest` ended in 19 and in 12 milliseconds with nothing printed, and `claude -p` denied the call as it does without the hook. Nothing waited.

With `curl` in the place of Claude Code, over the socket: a held hook got its decision after 65 seconds; one that nobody answered got an empty response after 75, with its request withdrawn; a client that gave up after two seconds withdrew its request; a `PostToolUse` with the same tool and an equal input, its keys in another order, withdrew the request and the hook got an empty response, while one with another input did not; a body that is not JSON got an empty response.

Not run again over the socket: `cancelled`, the subagent, the answer after twelve seconds and the command with no rule to add.

Hardened against the curl configuration of the user, a symbolic link at the path of the socket and an adapter that does not answer, and verified on 1 December 2026 without Claude Code, with the commands of `adapters/claude/settings.json` run by `sh` in a scratch home folder. By hand it was the hooks of `PermissionRequest`, `PreToolUse` and `StopFailure`; the tests run every one:

- A `write-out` that prints an allow decision, in `~/.curlrc`, in `~/.config/curlrc` and in the files of `CURL_HOME` and `XDG_CONFIG_HOME`, each alone: with `-q` taken out, the hooks printed the decision with no socket anywhere. With `-q` they printed nothing and exited with 0.
- With an adapter listening in that home folder and the same files in place: the hook of `PermissionRequest` printed exactly the decision the adapter responded, and the other two printed nothing.
- A symbolic link at the path of the socket that led to another listener, which answered the hook with allow: the adapter removed the link, listened on a socket of its own with the mode `0600`, and the hook got the answer of the adapter. The socket of the other listener was left alone.
- An adapter stopped with `SIGSTOP`: the hook of an observation ended after 1.05 seconds and the hook of `PermissionRequest` after 60.04, both with nothing printed.

The tests in `adapters/claude/tests` now run every command of the settings file against those configuration files, with the entrypoint unset, `cli` and `sdk-cli`, check that a headless run posts nothing to a listener and prints nothing, and cover through the real listener what had no test: a client that closes its connection, an observation answered with nothing whatever the listener would decide, a listener that fails, and the time a request is held.

Two identical calls that wait at once were not shown with a real Claude Code: that cannot be done without an interactive session. The tests cover it with payloads: the run of the one allowed in Blossom leaves the other pending, a run with no answer from Blossom withdraws the oldest only, a rejected request expects no run, and an expected run is forgotten at the end of its batch. Step 13 of "Checks by hand" asks it of a real session.

Not verified, because each needs an interactive session: whether the terminal shows its dialog while Blossom shows the request, that an answer in the terminal takes the request out of the panel, what the dialog does after the sixty seconds, a request denied in the terminal with `esc` and an Allow given in Blossom after it, which must run nothing, and how the request looks in the panel. One more depends on the first: if the terminal shows its dialog, its `permission_prompt` notification makes the session wait for the user after six seconds, and an answer given in Blossom after that changes no status, so the session would still count as waiting until the tool ends. The steps are under "Checks by hand" in [`adapters/claude/README.md`](../../adapters/claude/README.md). The tests in `adapters/claude/tests` cover every withdrawal with payloads shaped like the captured ones.

- Done when: allow, always allow and deny each have the effect they name in a real session; ignoring the request leaves Claude Code's own dialog working.

### Installing the hooks

Documented in [`adapters/claude/README.md`](../../adapters/claude/README.md): running Blossom with the adapter, trying it in one session with `claude --settings`, installing the hooks for every session, removing them, what to know and the checks left to do by hand. Since phase 5 Blossom installs and removes them itself when the user connects or disconnects Claude Code, from first launch or from the Agents pane, see [../decisions/connecting.md](../decisions/connecting.md); the commands below stay for a clone without the app and for a file Blossom leaves alone.

- The hooks are installed as an entry in the user's `~/.claude/settings.json`, not as a plugin. A plugin needs a folder named `.claude-plugin`, which breaks the naming rule of this repository, and the same hook installed as a plugin and in the settings runs twice (*documented*), so there is one way only.
- By hand, Blossom writes nothing; connected from Blossom, it writes only its own entries, with a dated copy and an atomic write, as [../decisions/connecting.md](../decisions/connecting.md) says. A `jq` command merges the hooks of `adapters/claude/settings.json` into a new file, after the hooks the user already has for each event, and the user reviews it and puts its content in place: after a backup that is never overwritten, only when the new file is valid JSON, and by replacing the content of the settings file, so a symbolic link and the mode of the file survive. Another drops the hooks whose command names the socket, and what they leave empty, and nothing else: the header a command sends changes nothing for it. The hooks of the earlier version name `127.0.0.1:47821` instead, and the same command removes them with that address in its filter.

Verified on copies in a scratch folder, with `HOME` pointing at it, never on the user's files, and run again with the hooks of the socket. Install and then remove gave back the original, compared with `jq -S`, for an empty object, for settings with no hooks, and for settings with the user's own hooks on the same events. A file of zero bytes comes back as `{}`, and an event the user had with an empty list comes back without that key. A file that does not exist makes `jq` fail, and the README says to copy the file of the adapter then, with a copy that overwrites nothing. Settings that are not valid JSON are left untouched. Installing twice and removing once gave back the original. A file of mode `600` kept its mode, and a symbolic link stayed a link while its target changed. The user's own hooks that post to another socket or to another port stayed. Settings with the hooks of the earlier version kept them through the command, and lost them, and nothing else, with the address of the port in its filter. The built app, started with nothing in its environment but a scratch `HOME` and a configuration that names `bun` and `source/main.ts` by absolute path, as the README gives it for a launch from Finder, launched the adapter, which listened on the socket under that home folder, with the folder `drwx------` and the socket `srw-------`. Terminating the app ended the adapter and removed the socket. Checked with the earlier version and not again: a `claude --init-only` on Claude Code 2.1.333 whose configuration folder was a scratch one with the merged file ran the user's own `SessionStart` hook and reported to the adapter.

Run again on 1 December 2026 with the twelve hooks and their test, the same way. Install and then remove gave back the original for an empty object and for settings with the user's own hooks on the same events, one of them on `SessionStart`, where the adapter adds nothing now. Installing twice and removing once gave back the original. The remove matches a hook by the socket it names, so it also dropped the thirteen hooks of the earlier version, which have no test: alone, which left `{}`, next to the user's own hooks, which stayed, and with the new hooks installed over them without removing first.

Run again on 1 December 2026 with the hooks that name the process, the same way, with `HOME` on a scratch folder. Install and then remove gave back the original for an empty object, for settings with no hooks and for settings with the user's own hooks on the same events, one of them a `curl` to another socket: twelve hooks named the socket after the install and none after the remove. Installing twice and removing once gave back the original. The twelve hooks of the version before, which send no header, were dropped by the same command, alone and with the new ones installed over them.

Not verified: that a session already running picks up the installed hooks (*documented*), and a launch from Finder itself with the configuration in Application Support, which was not created: the path of the configuration was given by `BLOSSOM_CONFIGURATION`.

- Done when: a user with Claude Code installed gets from nothing to a tile in the notch by following the documentation.

## Decided by the maintainer

| Question | Decision |
|---|---|
| A turn finishes and Claude Code waits for the next prompt | The session is done: green. "Done" means the agent finished what was asked and it is the user's turn. A new prompt makes it working again. |
| The agent stops mid-task to ask something that is not a permission | The session needs you: amber, like a request. |
| The user closes a Claude Code session | It leaves the ear at once. A closed session has nothing left to act on. |
| "Always allow" | Adds the rule for the session only. Blossom never writes to the user's Claude Code settings. |
| "Always allow" when Claude Code suggests no rule to add | The option is not offered. |
| Subagents | Never a session of their own. A subagent belongs to the session that started it: its work counts as that session working, its request is shown as that session's request and names the subagent, and peek shows how many are running. |
| A `claude -p` run | It does not appear in the notch. |
| A session before its first prompt | It shows nothing: it appears when it starts working, not when it opens. |
| The names of the status values | Nothing is renamed after ACP for now. |
| The limits of the plan | Read through `get_usage` of a `claude` the adapter starts, only while "Start command lines to read limits" is on, off by default. See [limits.md](limits.md). |
