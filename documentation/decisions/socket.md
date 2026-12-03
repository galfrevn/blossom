# Claude Code hooks reach the adapter over a socket in the user's folder

**Status:** accepted

## Context

The Claude Code adapter was first built with HTTP hooks that posted to port `47821` of `127.0.0.1`. Loopback is shared by every user of the Mac, and nothing on the port told one caller from another. Any process of any user could post events, which shows a request no session raised or withdraws a real one. A process that took the port while Blossom was closed received every hook payload, with the prompts, commands and paths in it, and could answer a permission request with allow.

Blossom answers permission requests, so who may speak to the adapter, and who may stand in its place, is part of what the user trusts.

## Decision

The adapter listens on a Unix socket, `~/Library/Application Support/Blossom/claude/socket`, and every hook is a command hook that posts its payload there with `curl --unix-socket`.

- The folder `claude` has the mode `0700` and the socket `0600`. The adapter refuses to start when the folder is a symbolic link or belongs to another user, and closes it when its mode is wider.
- A socket that answers belongs to a running adapter, and a second one exits. A socket that no process listens on is replaced. A symbolic link at the path is removed, never followed. Anything else at the path is left alone and refused.
- A permission that got no answer never becomes allow. With Blossom closed, the adapter gone, a timeout or any other failure, the hook prints nothing and exits with 0, which Claude Code reads as no decision.
- The hooks ignore the curl configuration of the user: every command runs `/usr/bin/curl -q`. A `write-out` line in `~/.curlrc` or one of its siblings is printed even when the connection fails, so without `-q` a configuration file made the hook of a permission print allow with nothing listening.

How it is built and what was tested is in [../roadmap/adapter.md](../roadmap/adapter.md).

The Codex adapter follows the same rules, with its own folder and socket, `~/Library/Application Support/Blossom/codex/socket`, through the same code in the TypeScript SDK. What differs for its hooks is in [../roadmap/codex.md](../roadmap/codex.md).

The Gemini CLI adapter follows the same rules, with its own folder and socket, `~/Library/Application Support/Blossom/gemini/socket`, through the same code in the TypeScript SDK. It answers nothing, so its hooks go further: every command sends all it writes, on both streams, to `/dev/null`, so nothing on the socket can make a hook print, and it posts only the identifier of the session and the name of the event, so nothing on the socket reads a prompt. See [../roadmap/gemini.md](../roadmap/gemini.md).

The Cursor CLI adapter follows the same rules, with its own folder and socket, `~/Library/Application Support/Blossom/cursor/socket`. Like Gemini CLI's, its hooks answer nothing and send all they write to `/dev/null`. Cursor gives a hook no variable with the identifier of the session, so each hook reads the few fields it sends from the payload with one `sed` expression anchored at both ends, and posts a body it builds itself: the session, the event, the name of a tool, the status of the end of a turn and the folder, never a prompt, an input or an output. See [../roadmap/cursor.md](../roadmap/cursor.md).

The GitHub Copilot CLI adapter follows the same rules too, with `~/Library/Application Support/Blossom/copilot/socket`. Its hooks answer nothing and send all they write to `/dev/null`, because a `preToolUse` hook of Copilot CLI that fails or prints denies the tool. A payload of Copilot CLI names no event, so each hook posts `{"event":"<its event>","payload":<the payload>}`, the payload whole as it read it; the adapter keeps a few fields and drops the rest, as the Claude Code adapter does. See [../roadmap/copilot.md](../roadmap/copilot.md).

The Antigravity CLI adapter follows the same rules, with `~/Library/Application Support/Blossom/antigravity/socket`, and the hooks of Copilot CLI: each posts `{"event":"<its event>","payload":<the payload>}`, answers nothing and sends all it writes to `/dev/null`, because Antigravity reads what a hook prints as its decision. See [../roadmap/antigravity.md](../roadmap/antigravity.md).

The Grok Build adapter follows them too, with `~/Library/Application Support/Blossom/grok/socket` and the commands of Copilot CLI: Grok Build reads what some of its hooks print as a decision, and an exit status of 2 denies a tool. See [../roadmap/grok.md](../roadmap/grok.md).

The Kiro CLI adapter follows the same rules, with `~/Library/Application Support/Blossom/kiro/socket`. Its hooks post the payload whole, as Kiro CLI gives it on standard input; all but one send what they write to `/dev/null`, because Kiro CLI adds what a prompt hook prints to the context of the agent. The `PermissionRequest` hook prints the answer of the adapter, held sixty seconds at most, with `--fail`, so an error prints nothing and Kiro CLI shows its prompt. See [../roadmap/kiro.md](../roadmap/kiro.md).

The Kimi Code and Mistral Vibe adapters follow the same rules, with `~/Library/Application Support/Blossom/kimi/socket` and `~/Library/Application Support/Blossom/vibe/socket`, and the commands of Grok Build: both agents read what some of their hooks print as a decision, and a hook of the prompt also finds the terminal of the session with the shell of the SDK. See [../roadmap/kimi.md](../roadmap/kimi.md) and [../roadmap/vibe.md](../roadmap/vibe.md).

The Qoder CLI and Qwen Code adapters follow the same rules, with `~/Library/Application Support/Blossom/qoder/socket` and `~/Library/Application Support/Blossom/qwen/socket`, and the commands of Claude Code, built by the same code of the SDK: each hook posts the payload whole, the hook of `PermissionRequest` prints the answer of the adapter with `--fail`, held sixty seconds for Qoder CLI and fifty for Qwen Code, which stops waiting at sixty, and the hook of a prompt also finds the terminal. The hooks of Qoder CLI end before they post when `QODER_CWD` has a value, which the IDE and the plugin of Qoder set. See [../roadmap/qoder.md](../roadmap/qoder.md) and [../roadmap/qwen.md](../roadmap/qwen.md).

The ZCode, Devin CLI, CodeBuddy Code and Droid adapters follow the same rules, with `~/Library/Application Support/Blossom/zcode/socket`, `devin/socket`, `codebuddy/socket` and `droid/socket` there, and the commands built by the same code of the SDK. The hook of `PermissionRequest` of ZCode prints the answer of the adapter, held fifty seconds below the sixty ZCode gives a hook, and that of Devin CLI the answer in its own shape, `approve` or `block`, held sixty seconds. CodeBuddy Code and Droid have no hook that prints. The hooks of Devin CLI also send `DEVIN_PROJECT_DIR` in the header `Blossom-Folder`, only as an absolute path of plain characters. See [../roadmap/zcode.md](../roadmap/zcode.md), [../roadmap/devin.md](../roadmap/devin.md), [../roadmap/codebuddy.md](../roadmap/codebuddy.md) and [../roadmap/droid.md](../roadmap/droid.md).

The Codewhale adapter follows the same rules, with `~/Library/Application Support/Blossom/codewhale/socket`. Codewhale gives its hooks most of their context in variables of the environment, so each hook hands every variable to `curl` as one argument of `--data-urlencode "name=${VARIABLE-}"`, and its standard input as `--data-urlencode "input@-"`: the shell runs nothing a value holds, `curl` encodes every byte, and the body is a form, which `listenForHooks` hands to the adapter as its fields. Every hook sends what it writes to `/dev/null`, since `message_submit` and `tool_call_before` read what a hook prints, and the hook of `message_submit` also finds the terminal. See [../roadmap/codewhale.md](../roadmap/codewhale.md).

The Hermes Agent adapter follows the same rules, with `~/Library/Application Support/Blossom/hermes/socket`. Hermes runs a command without a shell, so every hook is `/bin/sh -c '<script>'`, the same script for every event, which posts the payload as it came, sends what it writes to `/dev/null`, since `pre_tool_call` and `pre_llm_call` read what a hook prints, and finds no terminal, since the hooks run in the gateway of Hermes. See [../roadmap/hermes.md](../roadmap/hermes.md).

The Trae, QoderWork and QwenWork adapters follow the same rules, with `~/Library/Application Support/Blossom/trae/socket`, `qoderwork/socket` and `qwenwork/socket` there, and the commands built by the same code of the SDK. None has a hook that prints: Trae has no `PermissionRequest`, and the `PermissionRequest` of QoderWork and QwenWork, which document no answer to it, posts with the command of every other event, which the adapter reads as a notification and never holds. Trae runs hooks in a sandbox unless the user chooses to run them locally, and a hook in the sandbox may not reach the socket; it then ends as any hook does with Blossom closed, printing nothing. See [../roadmap/trae.md](../roadmap/trae.md), [../roadmap/qoderwork.md](../roadmap/qoderwork.md) and [../roadmap/qwenwork.md](../roadmap/qwenwork.md).

## Consequences

- Another user of the Mac can neither reach the socket nor put one in its place.
- A process that runs as the user still can. That is the trust the user's own Claude Code settings file has: such a process can also rewrite the hooks.
- The guarantee rests on the folders above `claude` being the user's own. macOS creates `~/Library/Application Support` with the mode `0700`; the adapter does not check it.
- A command hook runs a program, where an HTTP hook ran none. The hooks name `/usr/bin/curl` in full, so a `curl` earlier in the `PATH` of a session cannot answer a permission.
- An option the user set for `curl`, a proxy for example, does not apply to the hooks.
- An adapter that is alive but does not answer, with Blossom suspended for example, costs every event one second and a permission request sixty, with no decision at the end.
- Every event starts a `curl`: a median of 8 milliseconds per hook on an idle Apple M3 Pro and 27 on a busy one, where an HTTP hook starts no process.
- The path of a socket holds 103 bytes at most. A home folder with a longer path makes the adapter exit with an error that says so.
- The hooks find the socket through `$HOME` and the adapter through the home folder of the user. A session started with another `HOME` does not report.
- The rule that answered `403` to a request with an `Origin` header or another content type is gone with the port. It existed because a web page can post to a TCP port; a browser cannot reach a Unix socket.
- Hooks installed from the earlier version still post to the port, where Blossom no longer listens. A process of any user that takes the port receives them and can answer them, the decision of a `PreToolUse` hook included. They must be removed; `adapters/claude/README.md` says how.
- Rejected: HTTP hooks on a loopback port. They are simpler and start no process, but any user of the Mac could read the payloads and answer a permission.
