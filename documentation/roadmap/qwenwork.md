# Phase 41: QwenWork adapter

## Goal

QwenWork, the desktop agent of Qwen on Alibaba Cloud, `QwenWork.app`, shows up in the notch next to the other agents: its sessions with their status, the tool in use, its repository, its branch and its folder as its name, its tool calls as steps, its subagents, and when it asks for a permission.

**State: built, from the documentation, observing.** The adapter is in `adapters/qwenwork`, connected with one click like the others, and was never run against a real QwenWork: nothing below is *tested*. It is the adapter of QoderWork with its own identifier, folder, socket and tile. Its permissions are answered in QwenWork. What a run must show is in "Not verified" and in the checks of [../../adapters/qwenwork/README.md](../../adapters/qwenwork/README.md#checks-by-hand).

## How it was researched

QwenWork was not installed or run, and nothing under `~/.qwenwork` was read. Only its documentation was read, on 3 December 2026: [Hooks](https://www.alibabacloud.com/help/en/qwenwork/hooks), last updated on 28 October 2026, and the [desktop guide](https://help.aliyun.com/zh/qwenwork/qw-desktop-usage), which installs `/Applications/QwenWork.app`. A statement marked *documented* is on those pages; one marked *supposed* is an inference.

## QwenWork hooks

The page of QwenWork documents what the page of QoderWork does, word for word in most places: the file `~/.qwenwork/settings.json` at the level of the user, the format of groups with `matcher` and command hooks, `timeout` of 60 seconds by default, no hot reload, no variable injected into a hook, the payload of `session_id`, `cwd` and `hook_event_name` with no transcript, the same twelve events with the same fields, the notification types `permission` and `result`, and a `PermissionRequest` with no output documented (*documented*). So [qoderwork.md](qoderwork.md) holds for QwenWork, with these differences:

- The file is `~/.qwenwork/settings.json`, the app `QwenWork.app` and the socket `~/Library/Application Support/Blossom/qwenwork/socket`.
- Its tools named are `Bash`, `Write`, `Edit`, `Read`, `Glob`, `Grep` and the tools of MCP servers, with the same examples of input (*documented*).
- QwenWork also runs in a browser, at its site, without a download (*documented* in its English quick start); a session there runs no hook on the Mac and does not show.
- The English page names `qwenwork.ai` and the Chinese one `qwenwork.cn`; that both releases read `~/.qwenwork/settings.json` is *supposed*.

### Why permissions are not answered

As for QoderWork: no output of `PermissionRequest` is documented and exit 2 blocks, so there is no documented way to allow. The dialect reads the request as a notification of a permission prompt, which makes the session need you and is never held.

### Why a package of its own

See "QwenWork, and one package or two" in [qoderwork.md](qoderwork.md#qwenwork-and-one-package-or-two). The two adapters have the same code, from the SDK, and the same data today; they are two packages so that the core keeps one file and one socket per adapter and each app has its own row.

### The hooks of other agents

QwenWork documents no reading of the settings of Claude Code or of Qwen Code, and puts no variable in the environment of a hook; no guard is extended.

## Decisions

- The hooks go into `~/.qwenwork/settings.json`, merged after the user's.
- QwenWork is found by `QwenWork.app` in `~/Applications` or `/Applications`.
- No permission is answered from the notch; a `PermissionRequest` and a `Notification` of `permission` make the session need you, and a `result` ends the turn.
- The row says to quit and open QwenWork again.
- The tile shows the mark `qwen` of the catalog, the mark of Qwen, on `#6950ef` with white, as Qwen Code does.

## Not verified

1. Which shell runs a hook, and that its parent is a process of QwenWork that lives as long as the session.
2. That `cwd` is the folder of a task.
3. That every permission QwenWork asks comes as a `PermissionRequest`, and a task ends with a `Notification` of `result`.
4. That the tool calls of a subagent carry its `agent_id`.
5. That the English and the Chinese releases both read `~/.qwenwork/settings.json` and install `QwenWork.app`.
