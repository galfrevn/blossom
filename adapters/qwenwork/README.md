# QwenWork adapter

Shows the sessions of QwenWork, the desktop agent of Qwen on Alibaba Cloud, `QwenWork.app`, in the notch: working, done when a turn ends or QwenWork sends its result, needing you while it asks for a permission, what the tool in use does, its first prompt, its repository and its branch as its name, its tool calls as steps, and the subagents it runs.
QwenWork reports through hooks: each hook posts its event with `curl` to a Unix socket in your own folder, `~/Library/Application Support/Blossom/qwenwork/socket`, where this adapter listens. Blossom launches the adapter.
The hooks of QwenWork take the format of those of Claude Code, with no transcript in their payload and notifications of their own, so this adapter reads them with the same code of the SDK as the Claude Code adapter, through a dialect of its own. [QoderWork](../qoderwork/README.md) documents the same hooks, and its adapter is this one with its own folder and socket.
The hooks are an entry `hooks` of your settings of QwenWork, `~/.qwenwork/settings.json`, added after yours. QwenWork documents no other file of hooks.

**Permissions are answered in QwenWork, not in Blossom.** QwenWork has a `PermissionRequest` event, but its documentation gives it no answer: what a hook prints is read only for the events that support it, and none is documented for this one, while exiting with 2 blocks. With no documented way to allow, Blossom does not hold the request: it shows that the session needs you, and you answer in QwenWork. The hook that can block a call, `PreToolUse`, runs on every call, and blocking is all it can do.

**This adapter was written from the documentation of QwenWork and was never run against a real one.** What the documentation says and what is only supposed is in [../../documentation/roadmap/qwenwork.md](../../documentation/roadmap/qwenwork.md); the checks at the end say what to look at.

You need:

- Blossom. It includes this adapter and the Bun that runs it; from a clone, `bun run build` makes one.
- QwenWork, `QwenWork.app` in `/Applications` or `~/Applications`, signed in. The hooks follow the page [Hooks](https://www.alibabacloud.com/help/en/qwenwork/hooks), last updated on 28 October 2026 and read on 3 December 2026; the place of the app follows its [desktop guide](https://help.aliyun.com/zh/qwenwork/qw-desktop-usage).
- `curl` and `ps`, which every hook runs by their full paths under `/usr/bin` and `/bin`. The documentation does not say which shell runs a hook; the hooks were tested with `sh`, `bash` and `zsh`.

## Connect from Blossom

The quickest way. Blossom finds `QwenWork.app` in `/Applications` or `~/Applications`, and connecting it is one click: "Continue" on the second step of the introduction, with QwenWork checked, or its switch in Settings > Agents. Blossom then adds this adapter to its configuration, starts it, and puts the hooks of `adapters/qwenwork/settings.json` in `~/.qwenwork/settings.json`, after the hooks you already have, as it does for Claude Code. Nothing of yours changes, and a file that does not exist is created with the hooks alone.

Before it writes over the file, Blossom keeps a copy of it in `~/Library/Application Support/Blossom/backups/qwenwork/`, named after the moment in UTC, and puts the new content in place in one rename. A file that is not plain JSON is left alone and the row says why. "Repair" puts the hooks back when they are missing or not the ones this Blossom installs. "Disconnect", shown while the agent is off, takes the adapter out of Blossom and its hooks out of the file, which then holds what it held before. What Blossom writes and why is in [the decision](../../documentation/decisions/connecting.md).

**Restart QwenWork.** Its documentation says hot reload is not supported: QwenWork reads its hooks when it starts. After connecting, and after Disconnect, quit QwenWork and open it again; the row of the agent in Settings > Agents says so.

## Run Blossom with the adapter

From the root of the clone:

```sh
bun install && bun run bootstrap && bun run build
BLOSSOM_CONFIGURATION=adapters/qwenwork/configuration.json apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom
```

The notch shows nothing until a session of QwenWork reports. Run one Blossom at a time: the adapter holds the socket, and the adapter of a second Blossom logs `cannot listen for the hooks of qwenwork` and exits.

An app opened from Finder reads `~/Library/Application Support/Blossom/configuration.json`; name the adapter there by its package, `{ "adapters": [{ "package": "qwenwork" }] }`.

## What you should see

- Nothing when the session opens. The tile appears next to the notch with the first prompt, with the mark of Qwen, named after the first line of that prompt and the repository of its folder, with its branch beside it.
- No badge while it works, and the tool in use in live.
- The amber badge, and no panel, while QwenWork asks you for a permission: answer in QwenWork.
- The green badge when a turn ends.
- The tile gone when the session ends, or when QwenWork quits.

## Install by hand

For a clone without the app. The `hooks` of `adapters/qwenwork/settings.json` go into your `~/.qwenwork/settings.json`, next to the hooks you have; the merge of [the Claude Code adapter](../claude/README.md#install-by-hand) does it, with `~/.qwenwork/settings.json` and `adapters/qwenwork/settings.json` in place of the files of Claude Code. Then restart QwenWork.

## Remove by hand

After an install by hand; after connecting from Blossom, Disconnect does it, and removing Blossom takes out the hooks of every tool, see [Removing it](../../documentation/privacy.md#removing-it). The `jq` command of [the Claude Code adapter](../claude/README.md#remove-by-hand) does it, with `~/.qwenwork/settings.json` and `Blossom/qwenwork/socket`. Then check that nothing is left; this prints `0`:

```sh
grep -c 'Blossom/qwenwork/socket' ~/.qwenwork/settings.json
```

## What to know

- **Needing you comes from the request and its notification.** A `PermissionRequest`, or a `Notification` of the type `permission`, makes the session need you until its next event, such as the call running. A `Notification` of the type `result` makes it done, as `Stop` does.
- **A session shows up with its first prompt.** `SessionStart` is not installed, and `SessionEnd` closes it.
- **The name and the steps** follow the Claude Code adapter: the first line of the first prompt, the repository and the branch of `cwd`; one step per tool call, paired by `tool_use_id`, saying what it does and never what it holds: the name of the file of `Write` and `Edit`, whose `file_path` the documentation shows, and a label for the rest, such as `Running a command` for `Bash`. A call fails with `PostToolUseFailure`, and every call still running fails when the turn ends. `SubagentStart` and `SubagentStop` count the subagents that run.
- **The terminal of a session.** The hook of `UserPromptSubmit` runs the shell of the SDK that finds the terminal of a session. QwenWork is an app, not a terminal, so it is expected to find no terminal device: it sends the processes above the hook and, when QwenWork passes it on, the bundle identifier of the app. A jump to such a session can at most bring QwenWork forward.
- **The hooks send the whole payload, and the adapter keeps a few fields.** Each hook posts the payload as QwenWork gives it on standard input, your prompt and the input and output of tools included. The adapter keeps the identifier of the session, the title taken from the first line of the prompt, the name of the tool and the words of its step, the folder, a subagent and the type of a notification. Nothing else is kept, logged or sent to Blossom.
- **The hooks print nothing and decide nothing.** Every hook sends what `curl` receives to `/dev/null`, and every command ends with `|| /usr/bin/true`, so a hook never fails, never exits 2, which blocks a call or keeps the agent working, and prints no JSON. With Blossom closed, each hook gives up at once and QwenWork works as before. The documentation gives a hook sixty seconds; these end within one.
- **A session whose QwenWork was quit or killed leaves within seconds.** Every command names the parent of its shell, which is supposed to be a process of QwenWork, in the header `Blossom-Process`, and every five seconds the adapter asks whether it still exists.
- **The hooks name `$HOME` and nothing else without a default**, and ignore your curl configuration with `-q`. QwenWork documents that it puts no variable of its own in the environment of a hook.
- **QwenWork documents no reading of the hooks of Claude Code or of Qwen Code**, so those hooks are not expected to run in it. The web version of QwenWork runs no hooks on your Mac.
- **The socket is yours alone.** See [../../documentation/decisions/socket.md](../../documentation/decisions/socket.md).

### Not confirmed

Read in the documentation, never seen in a run:

1. Which shell runs a hook, and that the parent of that shell is a process of QwenWork that lives as long as the session.
2. That `cwd` is the folder of the task, so the name of the session carries a repository.
3. That a `PermissionRequest` comes for every permission QwenWork asks, and a `Notification` of `result` at the end of a task.
4. That the tool calls of a subagent carry its `agent_id`; if not, they show as steps of the session.
5. That `QwenWork.app` is where the guide says, for an app installed some other way.
6. That the English and the Chinese releases of QwenWork both read `~/.qwenwork/settings.json`.

## Checks by hand

The adapter was tested with its hook commands run by `sh`, `bash` and `zsh` against the socket, with payloads written from the documentation, never captured from a run. Each check needs QwenWork signed in, connected from Blossom and opened again after connecting, and Blossom running with the adapter. Write down what the line in italics asks.

1. **A turn.** Start a task with `hi`. *Does the tile appear with the prompt, with no badge, and turn green when the answer ends?*
2. **A permission.** Ask for something that needs your authorization, such as running a command. *Does the tile turn amber, with no panel, while QwenWork asks, and does the badge leave once you answer there?*
3. **A failure.** Ask for a command that fails. *Is its step failed in the detail of the session?*
4. **A subagent.** Ask for a task QwenWork hands to a subagent. *Does the row count it while it runs?*
5. **The end.** Quit QwenWork. *Does the tile leave within about five seconds?*
