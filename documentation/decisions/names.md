# A session is named after its first prompt and its repository, and its steps say what they do

**Status:** accepted. Decided by the maintainer on 2 December 2026, after a session in a worktree showed up as `agent-a188f007a2b40639e` with the steps `Yield`, `Bash`, `Bash`, `Bash`. The limits below, the length of a title, the rules for a prompt that titles nothing and the words of each step, are provisional: see [Provisional decisions](../roadmap/README.md#provisional-decisions). It replaces the parts of [hooks.md](hooks.md) about the context and the names of the steps.

## Context

The adapters of the agents named a session after the folder it ran in, and a step after the tool, by the name the agent gives it. A session that runs in a worktree, as a subagent of Claude Code does, sits in a folder with a generated name, so the notch showed a name that says nothing, and several sessions of one repository were not stacked, since each had a folder of its own. A step called `Bash` does not say which command ran, and one called `Yield` says nothing to the user.

The protocol already has what is needed: `session_info_update` carries a `title`, a `branch` and a `project`, and the core stacks two or more sessions of one agent with the same project.

## Decision

The code is in `sdks/adapter`: `SessionNames` names a session and follows its branch, `readRepository` reads the repository, `titleOfPrompt` takes the title out of a prompt, and `labelOfTool`, `shortLine` and `fileNameOf` make the words of a step. Every adapter of an agent uses them, so the rules are the same for all.

### The name

| Field | What it holds |
|---|---|
| `project` | The name of the repository the folder of the session belongs to, the folder of the main checkout also in a linked worktree. Outside a repository, the folder, once a prompt titles the session |
| `title` | The first line of the first prompt of the session that titles one, below. Without one, the branch, and outside a repository the folder, as before |
| `branch` | The current branch, or the short hash of a detached `HEAD`. Sent only beside a title from a prompt: when the branch is the title, it is not repeated |
| `context` | The branch, the one label, so detail, which draws no `branch`, shows it. Only beside a title from a prompt |

So, with the repository `blossom` on the branch `plugin/clocks`:

| Where | Reads |
|---|---|
| Peek and the command bar, a session alone | `blossom · Fix the flaky notch tests`, and `plugin/clocks` in secondary |
| Peek and the command bar, two or more sessions of the repository | `blossom · 3 sessions`; opened, each row its title and its branch |
| Detail | `blossom · Fix the flaky notch tests` in the header, the chip `plugin/clocks` |
| Live, between tools, and the toast | `blossom · Fix the flaky notch tests` |
| Before any prompt titles it | `blossom · plugin/clocks` |
| Outside a repository | `notes · Sort the notes`, or `notes` before a prompt |

- **The title is fixed.** The first prompt that titles the session titles it, and the next prompts change nothing, so a session does not rename itself at each turn. A session first seen without a prompt, as when Blossom starts while it works, keeps the branch or the folder until its next prompt.
- **A prompt that titles nothing** is passed over, and the session waits for the next one: one that starts with `/`, an order to the agent such as `/clear`, or an absolute path; one that starts with `!`, a command for the shell; one whose first line with a letter is a single word with a `/` or a `\`, a path or an address alone; and one with no letter in its first 4096 characters, which are all that is read. The first line with a letter is the title, so a prompt that opens with a fence of code or a brace is titled by its first line of words.
- **Cleaned and cut in the adapter.** Control characters, line separators and the characters that hide or reorder text are dropped, the joiners of an emoji kept, spaces joined, and the line cut to 60 characters at the last space of its second half, or at 59, with an ellipsis. The core cleans the title, the branch, the project, the labels and the steps again as a line.
- **The branch follows the session.** At each event of a session the adapter reads `HEAD` again, at most once every five seconds, and sends a field only when it changed: a session that creates its branch after its first prompt, or a worktree that gets a branch of its own, shows it within a few seconds of its next event. The folder is the first one an event gives, as before, and the event of a subagent never moves it.
- **The title can be replaced.** The adapter sends the title only when it changes, and sends the branch or the project alone, so a title the user gives a session in the notch later, when the core has one, is not overwritten by a change of branch.

### The repository

`readRepository` reads files of `.git` and nothing else, and runs no program:

1. From the folder of the session up, the first `.git`, but not in the home folder or above it, so a repository of the home folder, such as one of dotfiles, names no session. A `.git` that is a link names nothing.
2. A `.git` that is a file, of 4 KiB at most, holds `gitdir: <path>`, relative to the folder or absolute. When that folder has a `commondir`, it must be `<common folder>/worktrees/<name>` of that common folder, a linked worktree, and the repository is the folder of the common `.git`, or the name of a bare repository without `.git`. Without a `commondir`, as for a submodule, the repository is the folder of the `.git` file.
3. `HEAD`, 4 KiB at most: `ref: refs/heads/<branch>` gives the branch, a hash of 40 or 64 digits its first seven, anything else nothing.

Every file is opened without following a link in its last part and without waiting, and only a regular file is read. A name or a branch with a control character, a character that hides or reorders text, or one longer than 255 characters names nothing. Whatever fails or looks odd gives nothing, and the session is named as without a repository.

### The steps and live

A step, and the activity live shows, says what the call does in words the hook already carries, and nothing a tool holds:

- **A command:** the description the agent wrote for it, such as the `description` of `Bash` in Claude Code, cleaned and cut to 80; without one, `Running a command`. Never the text of the command.
- **A file:** the verb and the name of the file without its folder, `Edit reducer.rs`, `Read package.json`, `Write notes.md`. Never its content or its path.
- **A subagent:** its short description when the call carries one, else `Running a subagent`.
- **Anything else:** a label per tool, `Searching the code`, `Finding files`, `Fetching a page`, `Searching the web`, `Updating the plan`; a tool of an MCP server, `Using <server>`; a tool no table knows, `Using <its name>`. The tools of Claude Code that only serve the agent have a label too, `Waiting for background work` for `Yield` and `Loading tools` for `ToolSearch`, rather than being left out: a step that is left out would hide the time the turn spends on it.

A permission request still shows the whole command, since that is what the user answers.

### What each adapter can say

| Adapter | Title from the prompt | Repository and branch | Steps |
|---|---|---|---|
| Claude Code | `prompt` of `UserPromptSubmit` | `cwd` | Description of `Bash`, `Task` and `Agent`; the file of `Read`, `Edit`, `MultiEdit`, `Write` and `NotebookEdit`; a label for the rest |
| Codex | `prompt` of `UserPromptSubmit` | `cwd` | Sends no steps |
| Copilot CLI | `prompt` of `userPromptSubmitted` | `cwd` | Description of `bash` and `task`; the file of `view`, `edit` and `create`, from `toolArgs`, an object or a string of JSON of 64 KiB at most; a label for the rest. From the documentation, not seen in a run |
| Grok Build | `prompt` of `UserPromptSubmit` | `cwd` | Description of `run_terminal_command` and `spawn_subagent`; the file of `read_file`, `search_replace` and `write`, from `toolInput`; a label for the rest. From the source, not seen in a run |
| Kimi Code | The text of `prompt` of `UserPromptSubmit`, a list of parts | `cwd` | Description of `Bash` and `Agent`; the file of `Read`, `Edit` and `Write`, from `tool_input`; a label for the rest. From the source, not seen in a run |
| Mistral Vibe | `prompt` of `pre_agent` | `cwd` | The file of `read_file`, `edit` and `write_file`, from `tool_input`; a label for the rest, `bash` included, which has no description. From the source, not seen in a run |
| Qoder CLI | `prompt` of `UserPromptSubmit` | `cwd` | Description of `Bash` and `Agent`; the file of `Read`, `Edit` and `Write`; a label for the rest. From the documentation, not seen in a run |
| Qwen Code | `prompt` of `UserPromptSubmit` | `cwd` | Description of `run_shell_command` and `agent`; the file of `read_file`, `edit`, `write_file` and `notebook_edit`; a label for the rest. From the source, not seen in a run |
| ZCode | `prompt` of `UserPromptSubmit` | `cwd` | The file of `Write`; a label for the rest. From the documentation, not seen in a run |
| Devin CLI | `prompt` of `UserPromptSubmit` | `DEVIN_PROJECT_DIR`, which every hook sends in a header when it is an absolute path of plain characters, 1024 at most; `cwd` when a payload has it | A label for each tool, `exec` included, which has no description. From the documentation, not seen in a run |
| CodeBuddy Code | `prompt` of `UserPromptSubmit` | `cwd` | The file of `Write`; a label for the rest. From the documentation, not seen in a run |
| Droid | `prompt` of `UserPromptSubmit` | `cwd` | The file of `Create` and `Edit`; a label for the rest. From the documentation, not seen in a run |
| Codewhale | `DEEPSEEK_MESSAGE` of `message_submit`, cut by Codewhale at 5,000 bytes | `DEEPSEEK_WORKSPACE` | Description of `bash`, `Bash` and `exec_shell`; the file of `read`, `edit`, `write`, `read_file`, `edit_file` and `write_file`, from `DEEPSEEK_TOOL_ARGS` when it is whole JSON; a label for the rest. From the source, not seen in a run |
| Hermes Agent | `user_message` of `pre_llm_call`, text or a list of parts | None: the `cwd` of a payload is the folder of the gateway of Hermes | The file of `read_file`, `write_file` and `patch`; a label for the rest, `terminal` included, which has no description. From the source, not seen in a run |
| Trae | `prompt` of `UserPromptSubmit` | `cwd`, the root of the first folder of the workspace for a global hook | A label for each tool, `RunCommand` included: the documentation names the tools of Trae but not the fields of their inputs. From the documentation, not seen in a run |
| QoderWork, QwenWork | `prompt` of `UserPromptSubmit` | `cwd` | The file of `Write` and `Edit`; a label for the rest. From the documentation, not seen in a run |
| Gemini CLI | None: its hooks send no payload | `GEMINI_CWD`, which the hook of `BeforeAgent` adds when it is an absolute path of plain characters, 256 at most | Sends no steps |
| Cursor CLI | None: its hooks cut the payload down to a few fields | The folder of the workspace | A label from the name of the tool |
| OpenCode | None: its events do not carry the prompt the adapter reads | The folder of the session | A label from the name of the tool |

The adapter keeps the title, never the prompt: the hook payload is read, the title taken out of it and the rest dropped, in memory, as before.

## Consequences

- A screen someone else sees now shows the first line of a prompt, the description of a command and the names of files. The rest of the prompt and the path of a file are still never shown; the text of a command and the content of a file show only in the panel of a request that asks to run or change them, while it waits, see [content.md](content.md). Nothing of it leaves the Mac or is written to disk, and the diagnostic of About carries no session; [../privacy.md](../privacy.md) says it.
- The adapters read `HEAD`, `commondir` and the `.git` file of the folder of each session, a few small files, at most once every five seconds per session.
- A session in a worktree and one in the checkout of the same repository stack under one project, each with its branch.
- The hook of `BeforeAgent` of Gemini CLI changed, so its users connect it again to get the folder; until then a session is unnamed, as before.
- Rejected: the folder as the title, which says nothing in a worktree and does not stack; the branch as the only title, which says what changed and not what the session is about; the whole prompt, or more than its first line; the title OpenCode generates, which comes from a model and is not what the user typed; running `git`, which costs a process per read and runs the configuration of the repository; leaving out the tools that serve only the agent.

## A title given by hand

Added on 2 December 2026, asked for by the maintainer. The key and the rule of the pointer are provisional, see [Provisional decisions](../roadmap/README.md#provisional-decisions).

- **From peek.** With the row of a session selected, `R` turns its title into a field of one line, by agent and by project alike. `↩` saves what it holds, `esc` cancels, and a field left empty gives the session back the title of its adapter.
- **In the core.** `BeginRenaming` starts on the selected row, and `RenameSession` saves. The title given by hand wins over the one the adapter sends, now and when it sends another, everywhere the session is named: peek, the command bar, detail, live and the toast, `blossom · Release checks`. It is cleaned as one line, as above, and cut at 60 characters with an ellipsis.
- **Kept with the session.** It lives in the notch state with its session, in memory, like the rest of a session: nothing of a session is written to disk, so a title given by hand is gone when Blossom quits or the session closes. It never reaches the adapter.
- **While a name is typed.** The field holds the keyboard as the command bar does, so the keys go to it wherever the pointer is, and `↑`, `↓` and `↩` do not move the selection or open a row. The pointer that leaves peek does not close it: peek waits for the name, and closes once the name is saved or cancelled if the pointer is still away; coming back before keeps it open. A click on another row of peek saves the name first and then does what the click does. The keyboard going elsewhere, a click outside Blossom or another app in front, saves what was typed, as a rename in Finder does. A session that leaves while its name is typed ends the edit.
- **Rejected:** a name that closes with peek and loses what was typed; keeping the name in the view, which forgets it at each snapshot and decides what the core should; writing it to `state.json`, which would keep words of a session past its life; sending it to the adapter, which the protocol does not carry.
