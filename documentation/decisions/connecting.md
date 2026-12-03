# Blossom writes the hooks of an agent into its configuration only when the user connects it

**Status:** accepted. The maintainer decided it.

## Context

Claude Code, Codex, Gemini CLI, the Cursor CLI, GitHub Copilot CLI, Antigravity CLI, Grok Build, Kiro CLI, Kimi Code, Mistral Vibe, Qoder CLI, Qwen Code, ZCode, Devin CLI, CodeBuddy Code, Droid, Codewhale, Hermes Agent, Trae, QoderWork and QwenWork report to their adapters through hooks, entries of a configuration file of the agent itself. Until now Blossom never edited that file: each adapter README gave `jq` commands that wrote a merged copy for the user to review and put in place, and seeing a real session meant starting the app with a configuration file named by hand. The maintainer wants a user who installs Blossom to connect their agents with one click, and does not want them to edit files.

The file is the user's. It holds their own hooks and, for Claude Code, Gemini CLI, Kimi Code, Qoder CLI, Qwen Code, ZCode, Devin CLI, CodeBuddy Code, Droid, Codewhale, Hermes Agent, QoderWork and QwenWork, every other setting, sometimes secrets. Qoder CLI shares its file with the IDE, the plugin and the desktop app of Qoder. Antigravity keeps the hooks of the user, for its app, its CLI and its IDE, in one file that Blossom shares with them. What Blossom writes there runs in every session of the agent.

This replaces the rule "Blossom never edits that file" of the adapter READMEs and "Blossom writes nothing" of [../roadmap/adapter.md](../roadmap/adapter.md).

## Decision

Blossom writes the configuration of another agent only when the user asks for it, and only Blossom's own entries. The safety lies underneath and is not shown: the introduction says nothing about files, and shows no diff and no confirmation.

### When it writes

Only after an explicit action of the user:

- **Continue** on the agents step of the introduction connects every agent that is marked, see [introduction.md](introduction.md).
- In Settings > Agents: the switch of an agent that is found but not connected connects it; **Repair** and **Try again** connect it again; **Disconnect**, in the block an included agent shows while its switch is off, removes what Blossom put there. Turning the switch off only stops the adapter: the hooks stay and post nothing.

Nothing else writes: not a launch, not an inspection, not opening a pane, not an update from the catalog. Inspecting reads.

The template comes from the package the adapter host would run for that agent, chosen with the same trust: the one Blossom includes, or a newer one installed from the signed catalog. A package written by hand in the folder of the catalog is never used. When the version chosen is revoked, connecting writes nothing and the host does not start it either; Disconnect still takes Blossom's entries out. Whatever a package declares, Blossom writes only into the file of the table below for its agent, only a template whose bytes match the digest of its manifest, and only a template whose root holds `hooks`, or for Antigravity `blossom`, and `version`, which the Cursor CLI, Copilot CLI and Kiro CLI need, or for a file in TOML only entries of Blossom's; anything else is refused as a missing template. When an update brings other templates, the next inspection finds the hooks outdated and the row offers **Repair**, which writes those of the version that runs.

### What it writes, and where

| Agent | File | What goes there |
|---|---|---|
| Claude Code | `~/.claude/settings.json` | The `hooks` of the template of the `claude` package, `adapters/claude/settings.json` in this repository |
| Codex | `~/.codex/hooks.json` | The `hooks` of the template of the `codex` package, `adapters/codex/hooks.json` in this repository. `CODEX_HOME` is not followed |
| Gemini CLI | `~/.gemini/settings.json` | The `hooks` of the template of the `gemini` package, `adapters/gemini/settings.json` in this repository. `GEMINI_CLI_HOME` is not followed |
| Cursor CLI | `~/.cursor/hooks.json` | The `hooks` of the template of the `cursor` package, `adapters/cursor/hooks.json` in this repository |
| GitHub Copilot CLI | `~/.copilot/hooks/blossom.json` | The `hooks` of the template of the `copilot` package, `adapters/copilot/hooks.json` in this repository: a file of Blossom's own, which Copilot CLI loads with the other files of `~/.copilot/hooks`, so no file of the user is merged. `COPILOT_HOME` is not followed |
| Antigravity CLI | `~/.gemini/config/hooks.json` | The key `blossom` of the template of the `antigravity` package, `adapters/antigravity/hooks.json` in this repository: the keys of that file are names of hooks, each holding its events, so Blossom's hooks are the one key named after it, added after the hooks of the user. It is not the file of Gemini CLI, `~/.gemini/settings.json`, and each keeps its backups apart |
| Grok Build | `~/.grok/hooks/blossom.json` | The `hooks` of the template of the `grok` package, `adapters/grok/hooks.json` in this repository: a file of Blossom's own, which Grok Build loads with the other files of `~/.grok/hooks`, always trusted, so no file of the user is merged. `GROK_HOME` is not followed |
| Kiro CLI | `~/.kiro/hooks/blossom.json` | The `hooks` of the template of the `kiro` package, `adapters/kiro/hooks.json` in this repository: a file of Blossom's own, which Kiro CLI V3 loads with the other files of `~/.kiro/hooks`, so no file of the user is merged. `KIRO_HOME` is not followed |
| Kimi Code | `~/.kimi-code/config.toml` | The entries `[[hooks]]` of the template of the `kimi` package, `adapters/kimi/hooks.toml` in this repository, after the last entry `[[hooks]]` of the user, in the one configuration file of Kimi Code, which has no file of hooks of its own and no folder of them. `KIMI_CODE_HOME` is not followed |
| Mistral Vibe | `~/.vibe/hooks.toml` | The entries `[[hooks]]` of the template of the `vibe` package, `adapters/vibe/hooks.toml` in this repository, after the last entry of the user. The hooks file of a project, `./.vibe/hooks.toml`, is never touched. `VIBE_HOME` is not followed |
| Qoder CLI | `~/.qoder/settings.json` | The `hooks` of the template of the `qoder` package, `adapters/qoder/settings.json` in this repository, merged after the user's as for Claude Code. The settings of a project, `.qoder/settings.json` and `.qoder/settings.local.json`, are never touched. `QODER_CONFIG_DIR` is not followed |
| Qwen Code | `~/.qwen/settings.json` | The `hooks` of the template of the `qwen` package, `adapters/qwen/settings.json` in this repository, merged after the user's as for Claude Code. The settings of a project, `.qwen/settings.json`, are never touched. `QWEN_HOME` is not followed |
| ZCode | `~/.zcode/cli/config.json` | The groups of the template of the `zcode` package, `adapters/zcode/config.json` in this repository, under `hooks.events` after the user's, and `"enabled": true` in `hooks` when it is missing. The configuration of a workspace, `<project>/.zcode/config.json` or `<project>/zcode.json`, and the hooks of plugins are never touched |
| Devin CLI | `~/.config/devin/config.json` | The `hooks` of the template of the `devin` package, `adapters/devin/config.json` in this repository, merged after the user's as for Claude Code. The files of a project, `.devin/hooks.v1.json`, `.devin/config.json` and `.devin/config.local.json`, are never touched |
| CodeBuddy Code | `~/.codebuddy/settings.json` | The `hooks` of the template of the `codebuddy` package, `adapters/codebuddy/settings.json` in this repository, merged after the user's as for Claude Code. The settings of a project, `.codebuddy/settings.json` and `.codebuddy/settings.local.json`, are never touched |
| Droid | `~/.factory/settings.local.json` | The `hooks` of the template of the `droid` package, `adapters/droid/settings.json` in this repository, merged after the user's as for Claude Code. An event of `~/.factory/hooks.json` replaces the same event of `~/.factory/settings.json`, so hooks in either file would silence the user's or be silenced by them; `settings.local.json` is only added to the others. `hooks.json`, `settings.json` and the files of a project are never touched |
| Codewhale | `~/.codewhale/config.toml` | The entries `[[hooks.hooks]]` of the template of the `codewhale` package, `adapters/codewhale/hooks.toml` in this repository, after the last entry of the user, and `enabled = true` under `[hooks]` when the file does not say it. The hooks file of a project, `.codewhale/hooks.toml`, and `~/.deepseek/config.toml`, which Codewhale reads only while `~/.codewhale/config.toml` does not exist, are never touched. `CODEWHALE_HOME` is not followed |
| Hermes Agent | `~/.hermes/config.yaml` | The entries under `hooks:` of the template of the `hermes` package, `adapters/hermes/hooks.yaml` in this repository, each after the last entry of the user in its event. `hooks_auto_accept` and the allowlist of Hermes, `~/.hermes/shell-hooks-allowlist.json`, are never read or written. `HERMES_HOME` and the profiles of Hermes are not followed |
| Trae | `~/.trae/hooks.json` | The `hooks` of the template of the `trae` package, `adapters/trae/hooks.json` in this repository, merged after the user's as for Claude Code; the `version` of the file is kept, and a file Blossom creates has none, which Trae reads as 1. The hooks of a project, `.trae/hooks.json` in its folder, and the settings of Claude Code that Trae can import are never touched |
| QoderWork | `~/.qoderwork/settings.json` | The `hooks` of the template of the `qoderwork` package, `adapters/qoderwork/settings.json` in this repository, merged after the user's as for Claude Code. QoderWork documents no other file of hooks |
| QwenWork | `~/.qwenwork/settings.json` | The `hooks` of the template of the `qwenwork` package, `adapters/qwenwork/settings.json` in this repository, merged after the user's as for Claude Code. QwenWork documents no other file of hooks |
| OpenCode | Nothing | The adapter connects to the service of OpenCode as one more client |
| GitHub Actions | Nothing | The repositories the user picks become the arguments of the adapter |

The extension of the file gives its format: `.json` is strict JSON, `.toml` is TOML and `.yaml` or `.yml` is YAML, see [Files in TOML and YAML](#files-in-toml-and-yaml). A file with another extension is refused as a missing template.

Connecting also adds the adapter to Blossom's own configuration, as `{ "package": "<name>" }`, and starts it. It is added only once its hooks are in place. The file each template goes into, the template itself and the program looked for come from the package, through the port of [../architecture/adapters.md](../architecture/adapters.md); Blossom also refuses a target that is absolute or leaves the home folder.

### What is Blossom's

A hook is Blossom's when its `command` contains `--unix-socket "$HOME/Library/Application Support/Blossom/<name>/socket"`, where `<name>` is `claude`, `codex`, `gemini`, `cursor`, `copilot`, `antigravity`, `grok`, `kiro`, `kimi`, `vibe`, `qoder`, `qwen`, `zcode`, `devin`, `codebuddy`, `droid`, `codewhale`, `hermes`, `trae`, `qoderwork` or `qwenwork`: the way every hook of the adapter posts to its socket. A hook of the user that only mentions the socket, such as one that tests whether it exists, is the user's.

- **Grouped shape** (Claude Code, Codex, Gemini CLI, Grok Build, Qoder CLI, Qwen Code, Devin CLI, CodeBuddy Code, Droid, Trae, QoderWork, QwenWork): an event holds groups, each with a list of hooks. A group whose hooks are all Blossom's is Blossom's. A hook of Blossom's inside a group of the user is taken out on its own, and the group stays with the user's hooks in it.
- **Nested shape** (ZCode): the grouped shape, under `hooks.events` in place of `hooks`, beside the switch `hooks.enabled`. Blossom adds `"enabled": true` when it is missing; Disconnect takes it out only when its own hooks were the last of `events` and nothing but the switch is left in `hooks`, so a file without `hooks` comes back as it was.
- **Flat shape** (Cursor CLI, Copilot CLI): an event holds hooks; each one is Blossom's or not.
- **Named shape** (Antigravity CLI): the events are under the key `blossom` of the root, not under `hooks`, and every other key of the root is a hook of the user, kept whole. An item of an event that holds `hooks` is a group, as in the grouped shape, and any other item a hook, as in the flat shape. What the user adds inside `blossom`, `"enabled": false` among it, stays theirs.
- **Listed shape** (Kiro CLI): `hooks` is a list of hooks, each naming its event in `trigger` and its command in `action.command`; each one is Blossom's or not. What the other shapes do for each event, this one does for the list.
- **In TOML** (Kimi Code, Mistral Vibe, Codewhale): the shape is the template's, see [Files in TOML and YAML](#files-in-toml-and-yaml). Kimi Code and Mistral Vibe keep their hooks in one array of tables at the root, `[[hooks]]`, and Codewhale in `[[hooks.hooks]]`, beside its switch `enabled` under `[hooks]`; each entry names its command in `command`.
- **In YAML** (Hermes Agent): the shape is the template's too: `hooks:` holds the events, each a list of entries naming their command in `command`. `hooks:` may also hold `outbound` and `output_spill`, which Blossom leaves as they are.

So Disconnect removes Blossom's entries also after the user edited one, as long as it still names the socket.

### What it refuses

The file is left exactly as it was, and the row of the agent in Settings says why in one sentence, when:

- it is not strict JSON: comments, a trailing comma, a key given twice or a byte order mark. Gemini CLI and the Cursor CLI accept comments; Blossom does not keep them, so it does not touch such a file;
- its root is not an object, `hooks`, or `blossom` for Antigravity, is not an object, or `hooks` is not a list for Kiro CLI, or an event Blossom uses is not a list;
- it is larger than 8 MiB, has other hard links (a rename would leave them with the old content), is not a regular file, is a link to nothing or a folder, belongs to another user, is read-only (the owner may not write it), cannot be read, or is not UTF-8. A file of nothing but the whitespace of JSON is blank; any other content that is not JSON is refused.
- for Qwen Code, its root sets `"disableAllHooks": true`: the user turned the hooks of Qwen Code off, and Blossom does not turn them on. The row says that its configuration turns its hooks off, as for a file in TOML below. The same holds for CodeBuddy Code, whose root sets `"disableAllHooks": true`, for ZCode, whose `hooks.enabled` is `false`, and for Droid, whose `hooks` set `"hooksDisabled": true`. For Codewhale it is `enabled = false` under `[hooks]`, below.

### Connecting, which is also repairing

Connecting makes Blossom's hooks equal to the template of the adapter.

- When they already are, nothing is written.
- Otherwise Blossom's entries are taken out and the template's are appended after the user's in each event. An event the file lacks is added at the end of `hooks`, and `hooks` at the end of the root.
- Every byte of the user's own entries is kept, in its place: the edit replaces text between positions of the file, it does not serialize the file again. The text between two kept entries is the text the file had before the second of them, blank lines included, so Disconnect after Connect gives the file back as it was, apart from the case of an empty list below. The indentation unit of the file and its line endings, `\r\n` included, are followed for what is added.
- A missing or blank file is created with the template alone, with the mode `0600`; a missing folder is created with `0700`.

### Copy and atomic write

- **Backup.** Before any write over a file that exists, its bytes are copied to `~/Library/Application Support/Blossom/backups/<name>/<stamp>.<extension>`, the extension being `json`, `toml` or `yaml` after the format of the file, where the stamp is the moment in UTC, such as `20261201T214530Z`. The copy has the mode `0600` in a folder of `0700`, is never overwritten, and is not deleted by Blossom unless the user removes Blossom with `--remove-backups`, see [removal.md](removal.md). When `backups`, its folder or the folder of the agent is a symbolic link, nothing is created and nothing is written; when the copy fails, nothing is written.
- **Atomic.** The new content goes to a temporary file, `.<file>.blossom-<pid>`, next to the real file, created only if no file has that name, with the same mode, and flushed to disk. Before the rename the original is read again; if it changed meanwhile, the temporary file is removed and nothing is written. A file that did not exist is put in place with a link that fails if a file appeared meanwhile, so it never replaces one. A symbolic link is resolved: the file it leads to is replaced, and the link stays a link.

### Disconnecting

Disconnect removes the adapter from Blossom's configuration at once, then takes Blossom's entries out of the file, with the same copy and the same atomic write. Events and `hooks`, or `blossom`, that this leaves empty are removed, so an event that held an empty list before connecting comes back without its key; the agents read both the same way. The file of Copilot CLI, which holds only Blossom's hooks, keeps `{"version": 1}` and is not deleted; that Copilot CLI reads such a file as one without hooks is supposed, not tried. The file of Grok Build keeps `{}` and is not deleted; Grok Build reads a file without `hooks` as one with no hooks, as its source says. The file of Kiro CLI keeps its `version` and an empty list, `{"version": "v1", "hooks": []}`, since its schema requires `hooks`; that Kiro CLI loads it without a complaint is supposed, not tried. The files of Kimi Code and Mistral Vibe come back as they were before connecting; one Blossom created comes back empty and stays, which both agents read as a file without hooks, as their source says, not tried.

Undoing a connection is Disconnect. The backups hold every version Blossom replaced.

### Files in TOML and YAML

Kimi Code, Mistral Vibe and Codewhale keep their hooks in TOML, and Hermes Agent in YAML. The core connects one, with the guarantees above: the copy before each write, the atomic write, the links, the owner, the size and the refusals of the file, and Disconnect that gives back the bytes of before. An agent is added by naming its file, whose extension gives the format, and by shipping a template in that format: the entries of the template, in the places the template puts them, are the shape of the agent.

- **TOML** is read with `toml_edit`, which keeps where each table, key and value is in the text. An entry is a table of an array of tables, such as `[[hooks]]` or `[[hooks.hooks]]`, and it is Blossom's when its `command` holds the socket of the adapter. The template holds only such entries, each one Blossom's, and the key and values of the tables above them that the hooks need to run, such as `enabled = true` under `[hooks]`; nothing at the root.
- **YAML** is read with `saphyr-parser`, which gives where each node starts and ends. An entry is an item of a list in block style, and it is Blossom's when it is a mapping whose `command` holds the socket. The template is a mapping of mappings whose leaves are lists of entries, all of them Blossom's, such as `hooks:` with events under it.
- **Kept as written.** Neither file is written again from what was read. Blossom takes out the lines of its own entries, from the line of the table or of the dash to the end of the last line of the entry, with the blank lines just before it, and adds the lines of the template after the last entry of the user in the same list. A list, an event, a table or `hooks` that the file lacks is added after the last line of what holds it, at the indentation of its siblings in YAML; the lines come from the template as they are written there. Comments, order, spaces, quotes, the byte order mark and the line endings of the user, `\r\n` included, stay; a comment written inside an entry of Blossom's goes with it.
- **Checked before and after.** The result is read again before it is written: it must be valid, hold the entries of the template, and mean what the file meant once the entries of Blossom, the keys the template needs and what is left empty without them are set aside on both sides. If not, nothing is written and the row says the shape is not one Blossom knows.
- **Needed keys.** A key the template needs and the file lacks is added under the header of its table, or with the header when the table has none. A file that gives it another value, such as `enabled = false`, has its hooks turned off by the user: Blossom leaves it alone and the row says so. Disconnect takes the key out with the last entry of that table, and the header when nothing else is under it; while entries of the user remain, it stays.

Refused as well, with the file left as it was:

- a file that is not valid TOML, a key or a table given twice included, or not valid YAML;
- in TOML: entries written as an inline array, `hooks = [{ ... }]`, where Blossom would add or take out one; a place of the template that the file holds as something else, such as `[hooks]` where `[[hooks]]` is expected, or a table made of dotted keys or written inline where a key must be added;
- in YAML: a root that is not a mapping, more than one document, a key given twice in any mapping, nesting deeper than 64; where Blossom would add or take out an entry, a list or mapping in flow style, `[ ]` or `{ }`, one with an anchor or a tag, a merge key `<<`, or an empty value written `~` or `null`; an entry of Blossom's that an alias elsewhere points to.

### What cannot be automated

It is said in the row of the agent in Settings, never in the introduction:

- Claude Code and Gemini CLI run hooks only in folders the user trusted.
- Codex runs hooks once the user trusts them in `/hooks`.
- The Cursor CLI may read hooks only from the `.cursor/hooks.json` of a project: a user reported that release 2026.11.05 on macOS never loads the user file, see [../roadmap/cursor.md](../roadmap/cursor.md). Blossom writes the user file, which the bundle that was read does load, and the row says how to put the hooks in a project.
- Copilot CLI skips every hook but those of its policy in a repository whose settings set `disableAllHooks`, and managed settings can allow managed hooks only. Whether it loads the hooks folder of the user in a folder it was not told to trust is not documented. The row says nothing of it until a check by hand does, see [../roadmap/copilot.md](../roadmap/copilot.md).
- Antigravity CLI writes no requirement in its documentation. Whether its hooks run inside its terminal sandbox, where the socket may be out of reach, is not documented; the row says nothing of it until a check by hand does, see [../roadmap/antigravity.md](../roadmap/antigravity.md).
- Grok Build runs the hooks of `~/.grok/hooks` in every folder, and skips them where an organization sets `allow_managed_hooks_only`. It also runs the hooks Blossom writes for Claude Code and the Cursor CLI, see [../roadmap/grok.md](../roadmap/grok.md). The row says nothing of it.
- Kiro CLI reads `~/.kiro/hooks` only in its V3 sessions, the default since 3.0.0, and asks the permission hook only from 3.4.0. The row says nothing of it until a check by hand does, see [../roadmap/kiro.md](../roadmap/kiro.md).
- Kimi Code and Mistral Vibe read their hooks when a session starts, so a session open while Blossom connects reports from its next start. Kimi Code skips them where a managed policy allows managed hooks only. The row says nothing of it, see [../roadmap/kimi.md](../roadmap/kimi.md) and [../roadmap/vibe.md](../roadmap/vibe.md).
- Qoder CLI says a change of its settings takes effect at once, and that it blocks hooks in a folder that is not trusted; whether that holds for the hooks of the user is not said. Qwen Code runs the hooks of the user in every folder and reads them when a session starts. The row says nothing of either, see [../roadmap/qoder.md](../roadmap/qoder.md) and [../roadmap/qwen.md](../roadmap/qwen.md).
- ZCode reads its hooks when a session starts, or at `/reload`. Devin CLI also runs the hooks of Claude Code, whose guard ends them. Droid reloads its hooks when a file changes and runs none in a folder that is not trusted. The row says nothing of these, see [../roadmap/zcode.md](../roadmap/zcode.md), [../roadmap/devin.md](../roadmap/devin.md) and [../roadmap/droid.md](../roadmap/droid.md).
- CodeBuddy Code applies changed hooks only after the user reviews them in `/hooks`, and its row says so, see [../roadmap/codebuddy.md](../roadmap/codebuddy.md).
- Codewhale reads its hooks when it starts, runs them in its terminal interface only, and in `codewhale exec` only with `--hooks`. The row says nothing of it, see [../roadmap/codewhale.md](../roadmap/codewhale.md).
- Hermes Agent runs a hook only once the user allowed that event and that exact command, which only a `hermes chat` in the foreground of a terminal asks; its row says to allow them there, see [../roadmap/hermes.md](../roadmap/hermes.md).
- Trae runs a hook in its sandbox or outside it, as the user chose in its Settings > Hooks, and the sandbox may keep a hook from the socket; its global hooks also have a switch there. Its row says to turn them on and to choose Run Automatically Locally, see [../roadmap/trae.md](../roadmap/trae.md).
- QoderWork and QwenWork read their hooks only when they start. Their rows say to quit and open them again, see [../roadmap/qoderwork.md](../roadmap/qoderwork.md) and [../roadmap/qwenwork.md](../roadmap/qwenwork.md).

### Finding the agents

The core looks for each agent when it starts and whenever the Agents pane opens.

- **The path of the user.** The login shell, `$SHELL -l -c`, or `/bin/zsh` without one, is asked for its `PATH` once per launch, with `HOME` and the path of the system, for 3 seconds at most; one that takes longer is killed with its process group and gives nothing.
- **Usual folders.** `~/.local/bin`, `~/.bun/bin`, `~/.npm-global/bin`, `/opt/homebrew/bin` and `/usr/local/bin`, and for Claude Code `~/.claude/local`, for OpenCode `~/.opencode/bin`, for Grok Build `~/.grok/bin`, for Kimi Code `~/.kimi-code/bin`. Qoder CLI, Qwen Code, ZCode, Devin CLI, CodeBuddy Code, Droid, Codewhale and Hermes Agent are looked for in the usual folders, where their install scripts, npm and Homebrew put them.
- **Applications.** Trae, QoderWork and QwenWork are apps with no program in the `PATH`: their packages name `Trae.app`, `QoderWork.app` and `QwenWork.app`, and an agent is found when `~/Applications` or `/Applications` holds a folder by that name. Only that the folder exists is read; nothing inside it, and nothing is opened.
- **Commands.** `claude`, `codex`, `gemini`, `cursor-agent`, `opencode`, `copilot`, `agy`, `grok`, `kiro-cli`, `kimi`, `vibe`, `qoder`, `qwen`, `zcode`, `devin`, `codebuddy`, `droid`, `codewhale`, `hermes` and, for GitHub Actions, `gh`. An agent is found when one of the folders holds an executable file by that name. Nothing found is ever run, except `gh repo list` when the user asks for the repositories.

## Consequences

- A fresh install connects its agents from the introduction, without a file edited by hand.
- A user who keeps comments in the settings of Gemini CLI or in `hooks.json` of Cursor connects by hand, as the adapter README says, or takes the comments out.
- A user who sets `CODEX_HOME`, `GEMINI_CLI_HOME`, `COPILOT_HOME`, `GROK_HOME`, `KIRO_HOME`, `KIMI_CODE_HOME`, `VIBE_HOME`, `QODER_CONFIG_DIR`, `QWEN_HOME`, `CODEWHALE_HOME` or `HERMES_HOME` connects by hand: Blossom writes the default folder, which the agent then does not read.
- Formatting outside Blossom's entries is kept. Blossom's entries are appended with the separator that came before the last entry of the list.
- A write of the agent itself between the second reading and the rename is lost. The window is the time of one rename; the backup holds the version before.
- The file Blossom puts in place is a new file: its extended attributes, its access control list and flags such as hidden are not carried over, and its group is the one of its folder.
- Repair of an agent keeps the entry of Blossom's configuration as it is, arguments included; only GitHub Actions takes new arguments, the repositories chosen.
- The backups grow with each write and are the user's to delete.
- The temporary file lives next to the agent's file for the time of the write.
- In TOML, Blossom's entries go after the last entry of the user in the same array of tables and before the tables that follow it, so the array stays in one piece. A comment between the user's last entry and the next table ends up after Blossom's entries; Disconnect puts the bytes back as they were.
- In TOML and YAML, Disconnect after Connect gives back the bytes of before, except that a `hooks`, an event, a table or a list the user had left empty and Blossom filled comes back without its key, and a file that held only Blossom's entries comes back empty. The agents read both the same way.
- A key a template needs, such as `enabled = true`, also turns on the hooks of the user under the same table. `Blossom --uninstall`, which does not read the templates, takes out the entries and leaves such a key. The templates of Kimi Code and Mistral Vibe need no such key, so `--uninstall` leaves nothing of Blossom's in their files, as a test of the uninstaller checks. The template of Codewhale needs `enabled = true`: `--uninstall` leaves `[hooks]` and `enabled = true` in its file, as a test of the uninstaller checks, and Disconnect, which reads the template, takes them out with the last entry of Blossom's. Nothing tells a key Blossom added from the same key the user wrote, so Disconnect also takes out an `enabled = true` the user wrote with no entry of their own under it.
- Rejected: showing what is written, as a diff or a confirmation, in the introduction. The maintainer rejected it: users do not want to review files. The documentation says what is written and where.
- Rejected: reading the file into a JSON value and writing it again. It changes the formatting, the order of keys and the text of numbers and escapes of the user's own entries.
- Rejected: editing TOML through the document of `toml_edit`, which keeps most of the formatting but ties the comments before a table to it and places new tables by its own rules; and for YAML, every library that writes YAML again, since none keeps comments. Both formats are edited by lines at the positions their parsers give, and checked by reading the result again.
- Rejected: a block of Blossom's own between two marker comments in YAML. The hooks of an event must be in its one list, and a key given twice is read differently by different parsers.
- Rejected: backups next to the file. That writes outside the file of the agent.
- Rejected: asking the login shell at every start of an adapter; [commands.md](commands.md) stands for adapters.
