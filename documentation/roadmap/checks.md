# Manual checks

The checks that tests cannot make: they need a real pointer, keyboard, trackpad, VoiceOver, display or agent. They are gathered from the guides of the adapters and the files of the phases; where a file of the repository already holds a script whole, this page links to it instead of copying it. Anyone can run them. What a check finds that differs from what it expects belongs in a pull request or under "Known gaps" of [README.md](README.md).

The checks are grouped by surface, with the surfaces in order of value and the checks of each surface in order of value too.

## Before anything

| Word | Means |
|---|---|
| dev | `bun run dev`: the mock with two agents. It starts from a copy of `adapters/mock/configuration.json`, `adapters/mock/local.json`, which git ignores and which it writes when a setting changes; delete it to start over. |
| the app | `apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom`, after `bun run build`, run from the root of the clone. |
| five agents | `BLOSSOM_CONFIGURATION=adapters/mock/overflow.json` before the app. |
| pipeline | `BLOSSOM_CONFIGURATION=adapters/mock/pipeline.json` before the app. |

The times of the mock count from its start: the first session completes at 4 seconds, asks which database to use at 6, and the request arrives at 8, then at 10, 12, 14, 20 and 24 seconds with five agents, as [../contributing.md](../contributing.md) says. Expect each a second or more later, the time the app takes to start the adapter.

Only one Blossom can hold the socket of each adapter: quit any other running Blossom, from another clone or worktree too, before you start.

Some surfaces need more than the repository: a signed-in Claude Code, Codex, Gemini CLI, `cursor-agent`, `copilot`, `agy`, `grok` or `kiro-cli`; OpenCode 2 with a provider; `gh` signed in, with a repository where Actions run and an environment that requires a review; a MacBook trackpad; a display without a notch; and, for the oldest systems Blossom supports, macOS 14 and 15.

## By surface

### Summary

| Order | Surface | Value | Checks |
|---|---|---|---|
| 1 | Requests and the keyboard | high | The focus rule, a click on the top edge, `⌘Q` over a panel, the keyboard lent back to settings, a question of an agent |
| 2 | Claude Code | high | The checks of its guide, the name of a session in a worktree and after a change of branch, the tool in use in live |
| 3 | First launch and connecting | high | The three steps with a pointer and keys, the shortcut recognized, connecting and disconnecting each agent, files Blossom leaves alone |
| 4 | Peek, detail and the context menu | high | Opening, keys, dismissing, the menu, a request never cancelled by a dismissal |
| 5 | Command bar and global shortcut | high | The shortcut over any app, recording it, the keyboard of the bar |
| 6 | Starting from Finder | high | An adapter found outside the path of the shell |
| 7 | Codex | high | The thirteen checks of its guide |
| 8 | Gemini CLI | high | The thirteen checks of its guide |
| 9 | Cursor CLI | high | The thirteen checks of its guide, starting with the order of the fields of a payload |
| 10 | OpenCode | high | The twenty-five checks of its guide: the service it finds, a permission and a question answered from Blossom, and from 14 a session started from the notch and what it asks, a reply to a session open in the terminal, the queue, Stop and Interrupt, no service, a close over standard input, and the sessions Blossom started interrupted when it quits |
| 11 | GitHub Copilot CLI | high | The fifteen checks of its guide, starting with the payload on standard input and the process of a hook; nobody has run them yet |
| 12 | VoiceOver | high | The pass of [../quality.md](../quality.md) |
| 13 | Adapters from the catalog | high | Checking, an update tried and kept, one that does not start and goes back, other hooks and Repair, a revocation, keyboard and VoiceOver, a package written by hand |
| 14 | Settings | medium | Agents, Plugins, the diagnostic, the appearance preview, plugins by permission, "Not saved", the shortcuts of the system, a refused login item |
| 15 | Plugins in the notch | medium | The chip in peek, the plugin panel, the group in the command bar, the plugins of use, choosing a folder and a setting |
| 16 | Plugins in JavaScript | medium | Adding a `.js`, its chip and panel, a script that runs away or throws, the engine compiled once, Coins, Clocks and Countdown in dev with their network and settings |
| 17 | The catalog | medium | Browsing, adding off, a revocation, a failure, keyboard and VoiceOver, with a catalog served from the Mac |
| 18 | Login item and opening again | medium | A release build that reconciles, opening Blossom again opens settings |
| 19 | Toast, sound and tap | medium | The cues, the taps of approving and of peek, the time of each toast, the pointer that holds one, Reduce Motion |
| 20 | GitHub Actions and the mock pipeline | medium | The six checks of its guide, the stage bar, a project opened and closed with `↩`, with a click and with VoiceOver |
| 21 | Full screen and displays | medium | Hiding behind a full screen app, a display without a notch, macOS 14 and 15 |
| 22 | The window and the system | medium | A tiling window manager, displays that change, sleep, lock and the lid, Mission Control, swiping between Spaces, the first click, apps that fill the screen, the swipe |
| 23 | Removing Blossom | medium | `--uninstall` of a Debug build: the plan, `no`, then `yes`, and what it leaves |
| 24 | Live | low | The motion between live and the ear, the count of the other sessions that work, a long activity |
| 25 | Motion | low | The starting values of the motion, tuned by eye, each with the token to change |
| 26 | The first release | high, once | The workflow on a tag, the first launch from the archive, a disk image and a folder that cannot be written, the runtime, no request until asked, Homebrew, and an update between two releases |
| 27 | Plugins that keep time | medium | A timer that moves without asking, the Alerts switch, a toast of a plugin next to one of a session, under a request and while hiding, a wake after sleep and after a restart, the kept text removed with the plugin |
| 28 | Antigravity CLI | high | The seventeen checks of its guide, starting with the payloads, an empty answer of a hook and the process of a hook; nobody has run them yet |
| 29 | Grok Build | high | The seventeen checks of its guide, starting with the raw payloads and the process of a hook; nobody has run them yet |
| 30 | Acting on sessions | low, until a screen sends it | The mock answered by hand over its standard input, the setting written in the configuration, and the twenty checks of the study with real agents |
| 31 | Kiro CLI | high | The fifteen checks of its guide, starting with the payloads, the process of a hook and what the terminal shows while a permission waits; nobody has run them yet |
| 32 | Plan limits | high | Codex's from a real transcript, Claude Code's `get_usage` run for the first time, the switch off starting nothing, the toast once per window |
| 33 | What a request would do | medium, until a screen draws it | The requests of the mock, nothing of them outside the request panel, the switch, About, and Claude Code's plans, questions and terminals |
| 34 | Peek by project and names by hand | medium | Both groupings, a folded project, the line of limits, `G`, and `R` with a name saved, cancelled and emptied; peek was not seen in a running app |
| 35 | Kimi Code | high | The sixteen checks of its guide, starting with the payloads, the process of a hook and the order of the ends of a subagent; and its `config.toml` kept byte for byte; nobody has run them yet |
| 36 | Mistral Vibe | high | The sixteen checks of its guide, starting with the payloads, the process of a hook and the identifiers of a subagent; and its `hooks.toml` kept byte for byte; nobody has run them yet |
| 37 | Going to the terminal | high | Each terminal by hand, with Automation allowed and refused; nobody has done any of it yet |
| 38 | The request panel | medium | The diff, the command, the plan, a note, several questions and a typed answer, with a hand, a trackpad and VoiceOver; not seen with a real agent |
| 39 | Qoder CLI | high | The seven checks of its guide, starting with a permission answered from Blossom and the IDE of Qoder; nobody has run them yet |
| 40 | Qwen Code | high | The eight checks of its guide, starting with a permission and an edit answered from Blossom, and a file that turns hooks off; nobody has run them yet |
| 41 | The inbox | medium | Opening by itself with several things waiting, answering in a row, `⌫`, `↩` to the request panel and back, a row arriving above the selection, with a hand, a trackpad and VoiceOver; seen only in captures of the mock |
| 42 | Replying and steering | medium | The switch, the toast and detail that open it, the field and its keys, the queue, Interrupt and Stop asked twice, Borealis refusing, with a hand and VoiceOver; the panel was seen only in the window of a test |
| 43 | ZCode | high | The five checks of its guide, starting with a permission answered from Blossom and the end of a session; nobody has run them yet |
| 44 | Devin CLI | high | The six checks of its guide, starting with a permission answered from Blossom and a session counted once with Claude Code connected; nobody has run them yet |
| 45 | CodeBuddy Code | high | The five checks of its guide, starting with a permission prompt shown as needing you; nobody has run them yet |
| 46 | Droid | high | The five checks of its guide, starting with a permission prompt shown as needing you and a subagent; nobody has run them yet |
| 47 | Codewhale | high | The thirteen checks of its guide, starting with the variables and the payloads, the process of a hook and the switch of the hooks; and its `config.toml` kept byte for byte; nobody has run them yet |
| 48 | Hermes Agent | high | The twelve checks of its guide, starting with the payloads, the process of the gateway, the prompts of approval and the nine approvals of the hooks; and its `config.yaml` kept byte for byte; nobody has run them yet |
| 49 | A new session | medium | The command bar and `N` in peek, the field and its keys, the folder panel of macOS opened from the notch, a refusal, the remembered folders, with a hand and VoiceOver; the panel was seen only in the window of a test |
| 50 | Trae | high | The six checks of its guide, starting with the sandbox, a confirmation shown as needing you and the imported hooks of Claude Code; nobody has run them yet |
| 51 | QoderWork | high | The five checks of its guide, starting with a permission shown as needing you and never held, a subagent and the restart; nobody has run them yet |
| 52 | QwenWork | high | The five checks of its guide, the same as those of QoderWork; nobody has run them yet |
| 53 | Pi | high | The nine checks of its guide, starting with the module loaded without an error, a dialog of an extension, a reload and Pi without Blossom; nobody has run them yet |
| 54 | Oh My Pi | high | The nine checks of its guide, starting with the module loaded, an approval, a plan approved and sent back from the notch, and Oh My Pi without Blossom; nobody has run them yet |
| 55 | Gajae-Code | high | The eight checks of its guide, starting with the module loaded, `ask` shown as needing you, a turn that compacts its context and Gajae-Code without Blossom; nobody has run them yet |
| 56 | Amp | high | The seven checks of its guide, starting with the plugin listed, a turn with no step, two threads and Amp without Blossom; nobody has run them yet |
| 57 | MiMoCode | high | The eight checks of its guide, starting with the plugin loaded, a step shown once, a permission shown as needing you, a subagent and MiMoCode without Blossom; nobody has run them yet |
| 58 | Acting on Claude Code | high, when Claude Code or the adapter changes | Checks 23 to 37 of its guide: the switch, no reply to a session of the terminal, a session started with each approval and its requests in the notch, a reply, the queue, Stop and Interrupt, a question and a plan, what is refused, the settings of the folder kept out, the account, a process that dies, closing over standard input, quitting, a protected folder, four at most; the maintainer tried acting by hand against a real Claude Code, and it worked |
| 59 | T3 Code and Orca | medium | A thread of Claude Code and one of Codex in T3 Code, an agent in a terminal of Orca and a chat of Orca: each shows once, detail says where it runs, the jump brings the app forward, and what a permission request does in a thread that asks; nobody has run them yet |
| 60 | What a session changed | high | Claude Code and Codex in a repository of their own: the files after a turn, a new file without a count, a commit, a clean tree, the preference off, a hostile repository; nobody has run them yet |
| 61 | A new worktree | high | In dev with the mock, in scratch repositories only: Works in drawn only for a repository, the proposed name and the one typed, what does not travel, the worktree made next to the repository on `blossom/<name>`, the session stacked under its repository, each reason a worktree is kept, Remove on a second press, a worktree removed by hand, a post-checkout hook and Git LFS, keyboard and VoiceOver; the panel was seen only in the window of a test |

### 1. Requests and the keyboard

**The keys go only to who asked.** With five agents. The first request to open is a question, at 6 seconds, which answers to `1`, `2` and `3` and not to `A`; answer it first with its key, or read "its key" for `A` below:

1. Park the pointer on the ear before a request opens by itself. `A` does nothing. Move out and back in and wait, or click the panel: after half a second `A` answers.
2. Arm a request with the pointer and let the mock withdraw it, the fifth agent at 20 seconds. The next request shows, and `A` does nothing until you click it or the pointer enters again.
3. Right click the ear over a request, press `esc` and at once `A`: nothing is answered.
4. The same, with `Tab` at once: the next request does not show.
5. Answer a request with `A` after the pointer armed it: the next request keeps the keys and answers after the pause.
6. Right click the ear over a request while a second one waits. Let the first be withdrawn under the menu and close the menu: the second opens.
7. Control click a control of the settings window, away from the notch: it behaves as usual.

**A click on the top edge.** With dev, the pointer pushed against the top of the screen:

1. With the pointer against the top edge on the ear, click: peek opens as after any click, and nothing of the menu bar under it reacts more than it does today. Note what the menu bar does.
2. Open the command bar with `⌥ Space`, open a request from it, push the pointer against the top edge over the panel and click: the bar's keyboard stays, and `esc` still puts the request off.
3. With the pointer against the top edge over a request panel, press, drag along the edge and release inside the panel: it stays armed. Press again and drag down and out of the panel: it disarms.

**`⌘Q` never quits over an armed panel.** With dev:

1. Wait for the request and rest on it until its keys answer. Press `⌘Q`: Blossom keeps running and the app in front does not quit. Note whether an alert sound plays.
2. Press `⌘,`, then `⌘Q`: Blossom quits, and the mock with it.
3. Open settings again and arm a request panel: `⌘Q` does nothing. Move away and press it again: Blossom quits.
4. With settings closed and another app in front, `⌘Q` quits that app.

**The keyboard goes back to the settings window.** With dev and a request pending:

1. Arm the panel and press `⌘,`. In Agents click "Add agent" and type `abc`.
2. Rest the pointer on the request panel for half a second without clicking, move it down onto the settings window without clicking, and type `def`. Expect `abcdef` in the field and the request not answered.
3. Arm the panel again and answer the request with its key. When the panel closes, type `ghi`: the letters land in the field.
4. Click another app, with settings behind. Arm the panel and leave: typing goes to that app and settings stays behind.
5. Click settings, arm the panel, `⌘Tab` to the other app without moving the pointer, and type: the letters go there.

The command bar lends the keyboard the same way, so closing the bar should give it back to settings; that has no script of its own.

**A question of an agent.** With dev:

1. Wait for the question, at 6 seconds. Type in another app: nothing reaches the panel, and the letters stay in that app.
2. Press `1` without touching the panel: nothing is answered.
3. Move the pointer across the panel quickly and out: nothing arms. Rest it inside for half a second and press `2`: the session of Aurora works, "Setting up SQLite", and at 8 seconds the permission of Borealis is shown; pressing `2` again during the next half second answers nothing.
4. Start again; when the question shows, hover and press `esc`: the panel closes and the badge stays amber. Hover the ear: the question is back. Click "Keep the JSON files": it answers.
5. With VoiceOver on, the question is announced as "Aurora Code asks. Which database should I use?" when it appears, and each option is read by its name.
6. With the French layout, the AZERTY one, the key printed `1` and `&` answers the first option without `⇧` and with it; `Q`, where the US layout has `A`, answers nothing on a permission, and the key printed `A` allows.
7. With the Russian layout, the key printed `Ф` and `A` allows and the one printed `В` and `D` rejects; with `⌘` held they answer nothing. With Caps Lock on, `A` allows once and is not Always allow.

With Claude Code, check 15 of its guide: a question asked with `AskUserQuestion` opens the request panel with its options and keycaps while the terminal shows it too; `2` after half a second answers it there, and a question answered in the terminal leaves the panel.

**Which adapter asks.** With dev, then with the mock twice:

1. With dev, the permission of Borealis says "From adapter 1 in Agents settings, “Mock”" under its header, with no chip, and VoiceOver, when on, says "Borealis needs permission. From adapter 1 in Agents settings, “Mock”. Run the test suite".
2. Quit. Write `adapters/mock/twice.json` with the two adapters `{ "command": "bun", "arguments": ["run", "source/main.ts"] }` and `{ "command": "bun", "arguments": ["source/main.ts"] }`, and start the app with `BLOSSOM_CONFIGURATION=adapters/mock/twice.json`. Both mocks announce the same agents: every request carries the "Look-alike" chip and says "adapter 1" or "adapter 2", the order of the rows in the Agents pane of settings.
3. Turn the second mock off in the Agents pane: the next request of the first carries no chip. Start it again: the chip is back.
4. With Codex, Cursor CLI or OpenCode set up next to the mock, their requests carry no chip, although the three share their colors.
5. Delete `adapters/mock/twice.json` afterwards.

**What is approved is seen.** With Claude Code, as in check 2 below, ask for one `echo` of about 1500 characters followed by `&& ls`:

1. The request opens with a block that scrolls and "More below. Allow waits until you scroll to the end." under it; Allow is at half strength, has no keycap and is not drawn as the primary button.
2. Arm the panel and press `A`: nothing is answered, and the letter does not reach the app in front. `D` would reject.
3. Scroll the block to its end, with the trackpad or the wheel: the line goes, the keycap comes back, and `A` allows after the pause.
4. Ask again and click Allow without scrolling: nothing is answered. Turn VoiceOver on and click it again: it allows.
5. Ask for `printf 'a‮b'` written with the real character and for `cat /etc/pаsswd` with a Cyrillic `а`: the override shows shaded as a code, the `а` underlined, and the line about shading and underlines shows under the block. Claude Code escapes the override itself before it sends it, so expect plain text there, a known gap.

### 2. Claude Code

**The guide.** "Checks by hand" in [`../../adapters/claude/README.md`](../../adapters/claude/README.md#checks-by-hand), nineteen steps, run as it says from a scratch folder with `--permission-mode default`: who shows the request, allow, reject, always, answering and denying in the terminal, answering nowhere for more than a minute, a slow command, quitting Blossom, a failed turn, the desktop app and the IDE extensions, a session killed with `kill -9`, two identical calls, the subagents and the steps in detail, a question answered from the notch, a turn interrupted with `esc`, and another agent that runs these hooks. Step 11 settles how the desktop app and the IDE report themselves, and step 14 how subagents are counted; both are known gaps until then.

**Another agent that runs these hooks.** Step 19 of the guide, with a real Devin CLI or Grok Build, which nobody has done: the hooks of the adapter in the `.claude/settings.json` of a scratch folder, a command asked of that agent, no tile and no request in Blossom, the agent asking in its own terminal at once, and a log of the variables the guard reads. With Trae, the same once its import of Claude Code hooks is on, in the mode that runs hooks locally: no tile shows, and `TRAE_PROJECT_DIR` has a value in the log. The guard and its sources are in [adapter.md](adapter.md#other-agents-that-run-these-hooks).

**The tool in use in live.** Run the app with `BLOSSOM_CONFIGURATION=adapters/claude/configuration.json` and a session started with `claude --settings <absolute path of adapters/claude/settings.json> --permission-mode default`. Ask for a command: live says the description Claude Code wrote for it, or `Running a command`, never the command. Reject it in Blossom: live goes back to the name of the session. Watch whether quick tools make live flicker, and whether a rejection in the terminal leaves the name of the tool.

**The name of a session.** Checks 17 and 18 of the guide: the first prompt as the title and the repository as the project, two sessions of one clone stacked, a session in a worktree stacked with them, and a branch switched in the middle of a session shown beside the title within seconds of the next event, the title unchanged. The same with Codex and Copilot CLI, which give the prompt, and with Gemini CLI, the Cursor CLI and OpenCode, which do not and show the branch as the title. A clone in Documents: whether macOS asks for that folder, and what the session shows when the answer is no.

**What the research left.** "Not verified" in [adapter.md](adapter.md#not-verified), with a logger of raw hooks rather than the adapter: the race of the permission dialog, `idle_prompt` after an interrupted turn, hooks installed while a session runs, the identifiers of the desktop app and the IDE.

**`/clear` does not say done.** Checked with tests, not by hand, and nothing needed to change: the adapter closes a session on `SessionEnd` whatever its reason, with no status before it, and starts the next one only with its first prompt, the tests `a cleared session closes and the next one starts with its first prompt` and `a session cleared while it works closes without a completion` of `adapters/claude/tests/tracker.ts`; and the core raises no toast for a session that closes. A turn that ended before `/clear` said done when it ended, not when it was cleared. By hand: type `/clear` while a turn works, and again after one is done: the tile leaves at once, with no toast, no sound and no tap.

Two questions have no script: whether a local slash command such as `/help` fires `UserPromptSubmit`, which would leave the tile of a fresh session working; and a turn with a foreground subagent, or two subagents that end in one turn.

### 3. First launch and connecting

Not tried by hand with a pointer, a key or a real agent. These steps write the files of the agents in your home folder: run them as a user of the Mac made for it, or keep a copy of each file first, such as `cp -p ~/.claude/settings.json ~/claude-settings.copy.json`. Each run of the introduction needs a configuration that does not exist yet:

```sh
dir="$(mktemp -d)"
BLOSSOM_CONFIGURATION="$dir/configuration.json" apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom
```

**The three steps.**

1. Type in another app without touching Blossom: the letters go there, and `↩` and `esc` do nothing in Blossom.
2. Rest on the panel for half a second, then `↩`: step 2, "Agents · 2 of 3", the five agents, each "Found on this Mac" or "Not installed"; what is found is checked and its tile stacks in the strip. A second `↩` at once does nothing for half a second.
3. Click a found agent: its check and its tile in the strip go. Click it again. A row that says "Not installed" does not change.
4. Click "Bring your own agent": settings opens on Agents, with the row to type a command.
5. `↩` on step 2: step 3, "Press ⌥ Space", the field with the accent border and the turning ring. With Reduce Motion on, the ring stands still.
6. Press `⌥ Space`: the introduction ends and the command bar opens. With a new folder, "Use another shortcut" opens the Shortcuts pane recording, and "Skip" ends the introduction.
7. With a new folder, hover and press `esc` on step 1: it closes. Start again with the same path: no introduction.
8. With a new folder, continue to step 2 and quit Blossom from the context menu or with `kill`: the file says `"introduction": "agents"`. Start again with the same path: step 2 comes back. Continue to step 3, note `ls -l ~/.claude/settings.json` and the backups under `backups/claude/`, and quit. Start again: step 3, "Press ⌥ Space", with the connected agents in the strip; the agent's file and the backups did not change and the Agents pane lists each adapter once. Press `⌥ Space`: the file has no `introduction`, and the next start shows nothing.
9. With the five agents as the configuration of a new folder, a request opens over step 2. `esc`, which is later, gives step 2 back.
10. `⌥ Space` on step 1: the command bar opens over it, and `esc` gives step 1 back.
11. With VoiceOver on, each step is said: "Welcome · 1 of 3. Blossom lives up here", "Agents · 2 of 3. Choose the agents Blossom connects", "Keyboard · 3 of 3. Press Option Space".

**Connecting, per agent.** For each, connect it from step 2 of the introduction or with its switch in Settings > Agents, and then:

1. **Claude Code.** `~/.claude/settings.json` holds your settings as before, byte for byte, with the twelve hooks of `adapters/claude/settings.json` after yours. `~/Library/Application Support/Blossom/backups/claude/` holds the file as it was. Run "Checks by hand" of [`../../adapters/claude/README.md`](../../adapters/claude/README.md#checks-by-hand) without `--settings`, in a folder you trust. The row says that Claude Code runs hooks only in trusted folders while it is Idle. Turn it off and click "Disconnect": the file is the backup again, `cmp` says so, unless an event held an empty list before.
2. **Codex.** `~/.codex/hooks.json` as above, with the eleven hooks of `adapters/codex/hooks.json`. Codex warns that hooks need review: trust them in `/hooks`, as the row says. Run "Checks by hand" of [`../../adapters/codex/README.md`](../../adapters/codex/README.md#checks-by-hand). Disconnect, and compare with the backup under `backups/codex/`.
3. **Gemini CLI.** `~/.gemini/settings.json`, with the six hooks named `blossom`. Run the thirteenth check of [`../../adapters/gemini/README.md`](../../adapters/gemini/README.md#checks-by-hand) without `GEMINI_CLI_SYSTEM_DEFAULTS_PATH`, in a trusted folder. Disconnect, and compare with `backups/gemini/`.
4. **Cursor CLI.** `~/.cursor/hooks.json`, with the six hooks of `adapters/cursor/hooks.json`. Start `agent` in a new folder and ask `hi`. *Does the tile appear?* If not, copy the hooks into `.cursor/hooks.json` of that folder, as the row says, and write down the release of `cursor-agent`. Disconnect, and compare with `backups/cursor/`.
5. **OpenCode.** Nothing in your home folder changes and `backups/opencode/` does not exist. Run "Checks by hand" of [`../../adapters/opencode/README.md`](../../adapters/opencode/README.md#checks-by-hand). Disconnect: the adapter leaves the list.
6. **Copilot CLI.** `~/.copilot/hooks/blossom.json` is created with the ten hooks of `adapters/copilot/hooks.json` alone, and nothing else under `~/.copilot` changes. Start `copilot` in a new folder and ask `hi`. *Does the tile appear?* Write down whether Copilot CLI asked to trust the folder. Disconnect: the file holds `{"version": 1}`, `backups/copilot/` holds it as it was, and *does `copilot` start without a complaint about the file?*
7. **Antigravity CLI.** `~/.gemini/config/hooks.json` holds your hooks as before, byte for byte, with the key `blossom` of `adapters/antigravity/hooks.json` after them, `~/.gemini/settings.json` does not change, and `backups/antigravity/` holds the file as it was. Start `agy` in a new folder and ask `hi`. *Does the tile appear?* Disconnect, and compare with the backup: `cmp` says they are the same.
8. **Grok Build.** `~/.grok/hooks/blossom.json` is created with the twelve hooks of `adapters/grok/hooks.json` alone, and nothing else under `~/.grok` changes. Start `grok` in a new folder and ask `hi`. *Does the tile appear?* Disconnect: the file holds `{}`, `backups/grok/` holds it as it was, and *does `/hooks` in `grok` show no error about the file?*
9. **GitHub Actions.** With `gh` signed in, turn on its row in Settings > Agents: your repositories are listed. Check one and click "Watch": the adapter starts with it, and "Checks by hand" of [`../../adapters/actions/README.md`](../../adapters/actions/README.md#checks-by-hand) applies. With `GH_CONFIG_DIR` set to an empty folder before the app, the row says that `gh` is not signed in.
10. **Kimi Code.** `~/.kimi-code/config.toml` holds your settings as before, byte for byte, comments included, with the twelve entries of `adapters/kimi/hooks.toml` after your last `[[hooks]]`, and `backups/kimi/` holds the file as it was. Start `kimi` in a new folder and ask `hi`. *Does the tile appear?* Sign out and in again in `kimi`, which writes the file, and open the Agents pane. *Does the row still say the hooks are in place?* Disconnect, and compare with the backup: `cmp` says they are the same.
11. **Mistral Vibe.** `~/.vibe/hooks.toml` holds your hooks as before, byte for byte, with the seven entries of `adapters/vibe/hooks.toml` after them, and `backups/vibe/` holds the file as it was; without a file before, it holds the seven entries alone. Start `vibe` in a new folder and ask `hi`. *Does the tile appear, with no warning about a hook?* Open `/hooks` in `vibe`. *Does it list the entries named `blossom-` without a problem?* Disconnect, and compare with the backup.

**Files Blossom leaves alone.** On a copy, never on your only file:

1. Add a comment line, `// mine`, at the top of `~/.gemini/settings.json` and connect Gemini CLI: nothing changes in the file, and the row says it is not plain JSON, with "Try again".
2. `chmod a-w ~/.cursor/hooks.json` and connect Cursor: the row says the file is read-only. `chmod u+w` it afterwards.
3. Make `~/.claude/settings.json` a symbolic link to a file elsewhere and connect: the file the link leads to gets the hooks and the link stays a link. A link to nothing is left alone.
4. Change one hook of Blossom's in `~/.claude/settings.json` by hand, keeping the socket in its command: the row offers "Repair", and Repair puts the hook of the template back and leaves yours where they were.

Afterwards delete the folders and the backups you made, and put back the copies you kept.

**Files in TOML and YAML.** No included agent keeps its hooks in one yet, so the tests of `crates/infrastructure/src/connection/hooks/toml`, `hooks/yaml` and `connection/tests.rs` stand for these steps. When the first one is added, on a copy of its file with comments and hooks of yours:

1. Connect: your lines are as they were, `diff` against the copy in `backups/<name>/` shows only lines added, and the agent shows its sessions.
2. Change a value in one entry of Blossom's: the row offers "Repair", and Repair puts the entry back after yours.
3. Disconnect: `cmp` against the first copy in `backups/<name>/` finds no difference.
4. For an agent whose template turns its hooks on, such as `enabled = true`, set it to `false`: the row says the hooks are turned off, and connecting writes nothing.

### 4. Peek, detail and the context menu

**Peek.** See "Peek" in [modes.md](modes.md). With dev:

1. Move the pointer across the ear on the way to the menu bar: nothing opens.
2. Rest on the ear: peek opens with Aurora Code and Borealis, each with its session and title.
3. Hover a row: it takes the raised fill. A click opens its detail, or its request when it has one.
4. Wait a moment, then press `↓` and `↑`: the accent border moves and stops at the ends. `↩` opens the row.
5. Move away: peek closes after a moment. Coming straight back keeps it open.
6. Rest on the ear: as peek opens, the stack of agents and its badge slide to the right end of the first strip, 12 from its edge. Move away: while peek closes, no gap shows between the ear and the panel; they shrink as one shape. The same with the command bar, and with right clicking peek into the menu and closing it.

**Detail.** With dev, after the first session completed. From 6 seconds that session asks a question, which keeps it from being dismissed and opens in place of its detail and of peek; answer it first, then it works two more seconds and completes:

1. Rest on the ear and click the last row. Detail opens and stays, although it is shorter than peek, while the pointer stays where peek was.
2. Press `←`: peek comes back with that row selected. Open the row again and click "all sessions": the same.
3. Open the row and press `⌫` at once: nothing for half a second. Press it again: the session leaves and peek shows the other one.
4. Open the row of a working session: nothing offers to dismiss it.
5. Before 4 seconds, open Aurora Code: chips of context, the steps scrolled to the one in progress and counting, and the output at its newest line. Scroll steps and output with the trackpad: nothing draws outside its block. At about 10 seconds open it again: one step, the last lines of six thousand, then "the review asks for one more test".
6. In the first seconds, rest on the ear: Borealis shows "2 subagents", then "1 subagent", then none at about 7.5 seconds.

**The context menu.** See "Context menu" in [modes.md](modes.md). With dev, after the first session completed and its question, at 6 seconds, was answered:

1. Rest on the ear until peek opens, then right click without moving: the menu takes the place of peek. A control click does the same.
2. Hover the items: they take the raised fill. Click "Dismiss finished sessions": the done session leaves the ear and the menu closes.
3. Right click and choose "Hide until something needs you": the ear goes until the request arrives. Open the menu later: the item has a check.
4. Right click, wait, press `↓` and `↩`: settings opens. The same on "Quit Blossom" quits.
5. Right click, then `esc` or move away: the menu closes.

**`esc` in every panel goes back or closes, and never beeps.** With dev, with the alert sound audible in the Sound pane of System Settings. Nothing below may beep:

1. Click inside peek and press `←`: nothing happens. Press `esc`: peek closes.
2. Click a row: detail opens. `esc` and `←` at once, before it settles: peek is back with that row selected.
3. Click the last row of a long peek, whose detail is shorter, and press `←` without moving: peek is back. Click the row again and press `⌫` or `↩` without moving: nothing happens and nothing beeps; move into detail and they answer. Click the row again, move the pointer out of where peek was and press `←`: it goes to the app in front.
4. Right click, wait, and press `←`, then `esc`: the menu closes.
5. Hover a request and press `esc` at once, within the pause: it is put off and the badge stays amber, also with a second request pending. `←` on a request does nothing.
6. `⌥ Space`, type `aur` and press `←`: the caret moves. `esc`: the bar closes. `⌥ Space`, open a session with `↓` and `↩`, and press `←` and `esc`: peek, then nothing open.
7. In first launch and in the panel of a plugin, from peek and from the bar: `←` does nothing and `esc` closes.

**A key that does nothing makes no sound.** With dev and the alert sound audible. Arm each panel and press `X`, `→` and `Tab` where nothing waits: peek, detail, a request with nothing else pending, the context menu, a plugin panel without buttons, first launch. Nothing beeps and nothing happens. In the command bar `⌘A`, `⌘C`, `⌘V`, `←` and `→` still edit the query, and an input method composes as usual. On a request whose description scrolls, press `A` before scrolling to the end: no sound, the line "More below" turns primary for a moment, and with VoiceOver on it is said.

**Dismissing never cancels a request.** With five agents, let the first session complete and dismiss it from the context menu. In the log of the mock, in the terminal, the session whose request comes later is not answered `cancelled`.

### 5. Command bar and global shortcut

**The shortcut.** See [command.md](command.md). With dev:

1. With TextEdit in front, `⌥ Space` opens the bar with the keyboard. Press it again: the bar closes and typing goes on in TextEdit.
2. Put Safari in native full screen, `⌃⌘F`, and press `⌥ Space`: the bar opens over it. `esc` closes it and the notch hides again.
3. In the Shortcuts pane click the keycaps and press `⌃⌥K`: the keycaps show it, `⌥ Space` does nothing and `⌃⌥K` opens the bar. Record `⌥ Space` again afterwards.
4. While recording, press `⌥ Space`: it is recorded and the bar does not open.
5. With an app that holds `⌃⌥ Space` as a hot key, such as Raycast or Alfred, record `⌃⌥ Space`. Either the press never reaches Blossom and nothing is recorded, or the note "Another app uses that shortcut" shows and the old shortcut stays. Note which.

**The keyboard of the bar.**

1. In TextEdit, type a few letters and press `⌥ Space`: the caret is in the field of the bar, and TextEdit keeps its menu bar.
2. Type `aur`: the list filters. `↓ ↓ ↑` moves the accent and stops at the ends.
3. `esc`: the bar closes and typing goes on in TextEdit without a click. The same with `⌥ Space` twice, and with a click on TextEdit.
4. Wait for the requests, the question at 6 seconds and the permission at 8, then `⌥ Space`, `↓`, `↩`: the request panel opens on the first, the question. After half a second `1` answers it, and the keyboard is back in TextEdit.
5. Open the bar, type `set`, `↓`, `↩`: settings opens.

### 6. Starting from Finder

Write `~/Library/Application Support/Blossom Development/configuration.json`, the folder of a Debug build, as "From Finder" in [`../../adapters/claude/README.md`](../../adapters/claude/README.md#from-finder) says, with `"command": "bun"`. Open `apps/macos/build/Build/Products/Debug/Blossom.app` from Finder. Blossom stays open, and `pgrep -fl "bun run"` shows the adapter.

### 7. Codex

"Checks by hand" in [`../../adapters/codex/README.md`](../../adapters/codex/README.md#checks-by-hand), fifteen steps, the last two for what an approval would do and the terminal of a session, after Repair and a new review in `/hooks` of hooks connected before, after the hooks are installed and trusted in `/hooks`, which was not tried by hand. The adapter has not been run against a real Codex. The steps write files in your home folder, such as `~/blossom-probe.txt`; delete them afterwards. What the research could not see is "Not verified" in [codex.md](codex.md#not-verified).

### 8. Gemini CLI

"Checks by hand" in [`../../adapters/gemini/README.md`](../../adapters/gemini/README.md#checks-by-hand), fourteen steps, the last for the terminal of a session, after Repair of hooks connected before. The adapter has not been run against a real Gemini CLI. The twelve checks of raw hooks in "Not verified" of [gemini.md](gemini.md#not-verified) are another script, with a logger in place of the adapter.

### 9. Cursor CLI

"Checks by hand" in [`../../adapters/cursor/README.md`](../../adapters/cursor/README.md#checks-by-hand), fourteen steps, the last for the terminal of a session, after Repair of hooks connected before. The adapter has not been run against a real `cursor-agent`. The first two log the raw payloads of a session with a logger in place of the adapter; if their fields are not in the order the hooks expect, the hooks send nothing and the other checks show nothing.

### 10. OpenCode

"Checks by hand" in [`../../adapters/opencode/README.md`](../../adapters/opencode/README.md#checks-by-hand), twenty-five steps. The adapter was tested against a server that speaks what the source of OpenCode 2.4.3 says, and the maintainer tried it by hand against a real OpenCode on 3 December 2026, and it worked. Steps 14 to 25 act on OpenCode, whose adapter declares `start`, `prompt` and `cancel`; run them again when OpenCode or the adapter changes, as "Acting on sessions" below asks of every adapter. All but 24 use the app: the switch of Settings > Agents, the new session panel, the reply panel and the steering form; 24 drives the adapter over its standard input, since no screen closes a session. They cover checks 12 and 13 of [acting.md](acting.md#not-verified).

### 11. GitHub Copilot CLI

"Checks by hand" in [`../../adapters/copilot/README.md`](../../adapters/copilot/README.md#checks-by-hand), sixteen steps, the last for the terminal of a session, with and without the session sandbox, after Repair of hooks connected before. The adapter was written from the documentation of Copilot CLI and has not been run against a real one. The first six log the raw payloads of a session with a logger in place of the adapter; if the payload does not arrive on standard input, the hooks of the adapter send nothing, and the rest waits for a change. Write down the release of `copilot`.

### 12. VoiceOver

The pass of "Manual checks" in [../quality.md](../quality.md#manual-checks), nine steps: the toast and the request said without focus, the request panel through the window chooser, peek, the ear as one element, the command bar, every pane of settings, Reduce Motion and Increase Contrast. Not tried with VoiceOver. Steps 5 and 7 check the announcement of the selection.

Also left: Full Keyboard Access in settings, Bold Text, and a logo tile in the ear read by the name of its agent like a tile of initials, check 2 of "Manual checks" in [logos.md](logos.md#manual-checks).

### 13. Adapters from the catalog

Not tried by hand: the section was rendered off screen in both themes and its rules have tests. With the scratch checkout and the server of 16, a configuration folder of your own and no real tool connected:

1. **Checking.** Open the Agents pane: "From the catalog" reads nothing until "Check the catalog" is pressed; the server prints no request before.
2. **An update.** Give `adapters/claude` a higher `version` in the scratch checkout, build and sign again, and press "Refresh": Claude Code shows "Update", the version it replaces, whether its hooks change, that it runs as you outside the sandbox, and the file its hooks go into. Press it: "Installing…", then "Starting <version>…", then the row goes away once it introduced itself, and `~/Library/Application Support/Blossom/previous/claude` of your folder is gone.
3. **An update that does not start.** Publish a version whose `main.js` exits at once: after "Update", the pane says it did not start and that Blossom went back to the version before, and the adapter runs again on it.
4. **Hooks.** Publish a version with another template of hooks: the row says that its hooks change before the update, and after it that Repair in the row of the agent puts them right; the file of the tool is not touched until you press Repair, which then writes the hooks of the new version and the note goes away.
5. **A revocation.** Revoke the digest of the version that runs, sign and serve again, and press "Refresh": the adapter stops, its row says "Withdrawn" with the reason, and "Start again" stops it again; restart Blossom, and it is still withdrawn.
6. **Keyboard and VoiceOver.** Reach "Check the catalog", "Update", "Install" and "README" with `Tab`; VoiceOver reads "From the catalog" as a heading, "Update Claude Code to <version>" and "Install <name>, which runs as you, outside the sandbox".
7. **A package written by hand.** Put a copy of `adapters/claude` with a higher `version` and another hook command in `adapters/claude` of your folder, without the catalog: Claude Code keeps running the version that came with Blossom, and "Repair" or "Continue" in the introduction write the hooks of that version, never those of the copy.

### 14. Settings

**Agents.** See "Agents" in [settings.md](settings.md#agents). With dev, rest on the request panel until armed, press `⌘,` and open Agents:

1. Mock is one row. Turn it off: "Off", the tile at half strength, "Remove", and the ear leaves. Turn it on: it starts.
2. "Add agent": the row opens and the field has the keyboard. Type `blossom-nothing` and Return: a stopped row says "Blossom could not find its command in the folders it searches." with "Start again".
3. Turn it off and remove it: the row leaves.
4. "Add agent", then `esc`: the row closes. Note where the keyboard goes after "Add" and after "Cancel".
5. Click near the top edge of "Add agent": it answers, although the title bar is close.
6. "Edit the configuration file": Finder shows `adapters/mock/local.json`.
7. With a long list, it scrolls. With VoiceOver, a row reads as one element, then "Remove", then the switch with the name and the command.

**Plugins.** "Installing and managing" in [plugins.md](plugins.md#installing-and-managing) holds the script: build the sample with `cargo build --package blossom-tally --target wasm32-unknown-unknown --release`, start with a configuration of your own, add `target/wasm32-unknown-unknown/release/blossom_tally.wasm` with "Add plugin", turn it off and remove it, add the probe of `crates/infrastructure/fixtures/probe` and grant and revoke its network while watching `grants` in the file, add a text file renamed `.wasm`, and reach everything with `Tab` and VoiceOver.

**"Not saved" and a refused login item.** See "What settings could not do" in [settings.md](settings.md#what-settings-could-not-do):

1. Copy `adapters/mock/configuration.json` into a folder of its own and remove the write permission of the copy and of its folder with `chmod a-w`, since the store writes a temporary file and renames it. Start with `BLOSSOM_CONFIGURATION` naming the copy and change the accent: the accent changes and "Not saved" shows in the sidebar.
2. Give the write permission back with `chmod u+w` and change the accent again: the notice leaves and the file holds the last accent.
3. Turn "Open Blossom at login" on in a development run. If macOS asks or refuses, a note shows under the Notch group. Turn it off afterwards.

**Done for work of at least.** With dev and "Play a sound when an agent is done" on, in the General pane choose "30 sec": `adapters/mock/local.json` says `"doneThreshold": 30`. The first session of the mock completes about 4 seconds after it starts working: no toast, no Pop and no tap, and its badge in the ear turns green. Choose "Any" and start again: the toast and the Pop are back. Reach the five choices with `Tab` and the arrows, and VoiceOver reads "Done for work of at least" with the one chosen.

**The shortcuts of the system while recording.** See "Shortcuts and About" in [settings.md](settings.md#shortcuts-and-about). Open the Shortcuts pane, click the keycaps and press `⌘Space`. Expected today: Spotlight opens and nothing is recorded. A system shortcut whose press reaches Blossom is refused with a sentence; find one and see the sentence.

**The diagnostic, the appearance preview and plugins by permission.** With dev and a plugin or two added:

1. Open About: the diagnostic names the version, the commit, "Blossom Development" as the identity, macOS, the Mac, each adapter with its origin, version and state, and each plugin; "Copy Diagnostics" puts the same text on the clipboard, and it holds no path of your home and no token.
2. Open General: the Appearance group starts with a preview of the notch. Change the accent: the ring of the selected row follows. Change the theme: the window around the preview follows, the notch stays dark.
3. Open Plugins: under the list, "By permission" names each permission you granted, its host, file or folder, and the plugins that hold it, with ", off" after one that is off; revoke one in its row and it leaves the list.

**The Licenses link.** Check 1 of "Manual checks" in [logos.md](logos.md#manual-checks): About, then Licenses opens [../licenses.md](../licenses.md) in the browser.

### 15. Plugins in the notch

Add the sample and turn it on as under Settings above. The scripts are in "Drawing the contributions" of [plugins.md](plugins.md#drawing-the-contributions); in short:

1. **The chip.** Run "Add one" once. Hover the ear: a chip "Tally 1" under the sessions. Click it: the panel of Tally opens. Within a minute peek does not ask again; after a minute it does.
2. **The panel.** Click a button. A double click on the chip that opened it does not also press a button. Once the pointer armed it, `↓` selects a button, `↩` runs it and `esc` closes the panel. Leaving with the pointer closes it.
3. **The command bar.** `⌥ Space`: a group "Tally" after the requests. Type "tally add" and `↩`: the bar closes. Open it again and choose "Open its panel" with the arrows: the panel opens with the count gone up. `↓` and `↩` run "Add one" without the pointer. `esc` closes it and the keyboard goes back to the app in front.

**The five plugins.** Each has "Build, test and install" in its README under `plugins/`. Build each with `cargo build --package blossom-<name> --target wasm32-unknown-unknown --release` and add `target/wasm32-unknown-unknown/release/blossom_<name>.wasm` with "Add plugin" in the Plugins pane.

1. **Status**. Before turning on its network, open peek: the chip says "Needs the network". Turn on its network, pick Refresh from the command bar and open peek again: the chip says "All operational" or what is wrong, and "Open its panel" shows the three rows.
2. **Branch**. Open peek: "Choose a repository". In the Plugins pane, under Branch, press "Choose…": the panel of the system opens on the home folder over the settings window. Pick a repository: the path shows under "Repository" as `~/…`, and peek shows its branch when it opens again, since a choice asks again. `git switch` to another branch and look again a minute later.
3. **Todos**. Choose a project under Todos and open peek, then its panel from the command bar; add a `// TODO` to a file and open the panel again.
4. **Usage**, not checked against real logs. Open peek: "Not granted". Turn on its files and open peek again: "Usage" and the total of today. With a second configuration folder of Claude Code, choose its `projects` folder under Usage and open peek again: the total grows by what was used there; choose `~/.claude/projects` itself and it does not change. Open its panel: your projects and today's date. Compare with the row of today in `bunx ccusage daily`; the totals should be close. If they are far apart, the format differs from what `ccusage` documents. Output a little above `ccusage` is expected from a version of it that keeps the first line of a response; the plugin keeps the largest count of each kind any line gives, see its README. Its panel shows a cost and "Anthropic prices of 2 December 2026": compare it with the cost `ccusage` gives for the day, which comes from another list and should be close, not equal; a model shown with "No price" is one the list does not name. Press "Last 7 days" and "This month": one meter per day, each close to its row in `bunx ccusage daily`; a `+` on a day means part of its logs was not read, which a heavy month shows.
5. **Codex usage**, `plugins/rollouts`, not checked against real logs. Open peek: "Not granted". Turn on its files, which name `~/.codex/sessions` and `~/.codex/archived_sessions` and never `~/.codex`, and use Codex once: the chip says the total of today and, after a response, the most used limit, such as "42% of 5 hours". Open its panel: the limits with the time they were read, which `/status` in Codex should agree with, the models and the projects of today. If the tokens are far from what the usage page of the account says for the day, the format differs from what the code of Codex says, see its README. Archive a session in Codex and look again: the total does not change. Fork a session with `/fork` and send a prompt: the total grows by that prompt only. A month with a session older than seven days left untouched shows `+`, since Codex compressed it.

**The plugins after them.** Each has "Trying it by hand" in its README under `plugins/`, and builds and installs like the five above.

- **Manifest.** `ln -s <a project> ~/.config/blossom/manifest`. Open peek: "Not granted". Turn on its files and open peek again: the kind as the label, and the name and version of the project.
- **Releases.** Open peek: "Needs the network". Turn on its network and pick Refresh: three rows with a version and a date that match the releases pages on GitHub; the chip names the newest.
- **News.** Turn on its network and pick Refresh three times: the five headlines of `news.ycombinator.com` with their points; the chip shows the top one, cut.
- **Outdated.** `ln -s <a project with a package.json> ~/.config/blossom/outdated`. Turn on its files: "7 direct, needs the network" or its own count. Turn on its network and pick Check again, three names a look: the dependencies a major version behind, which `bun outdated` in the project should agree with. Settings names one file and one host and says it could send what it reads.

**States, meters and links.** With Status, Usage and Releases added and granted:

1. **A state.** Open the panel of Status: each service that works has the green check before its name, one with an incident the red cross, and none has the amber dot of a request. With VoiceOver, a row reads its state first: "Done, GitHub, www.githubstatus.com, Operational".
2. **A meter.** Open the panel of Usage: one meter per project, the bar filled in the text color as far as its share of the day, never in a state color. VoiceOver reads its name, its amount and its percent. With Reduce Motion on and off, nothing in it moves.
3. **A link.** Open the panel of Releases after Refresh: one raised line per repository with "The latest release of …" and, under it, the whole address in Geist Mono. Click one: the release opens in the default browser, and nothing opened before the click. Open the panel again from a command, so it opens by itself, and press `↓` and `↩` before the pointer entered it: nothing opens. Move the pointer in, wait, press `↓` until the link is selected and `↩`: it opens. A double click on the chip that opened the panel does not open a link under it. VoiceOver reads the label and "Opens https://github.com/… in your browser". Turn its network off: the links are gone from the panel.
4. **Not a request.** Compare a plugin panel with links and states next to a request of the mock: the plugin panel has the gray tile, "Described by a plugin" in its footer, no keycap of a letter, no light button and no amber.

**Choosing a folder.** With Branch added: press "Choose…" with the pointer and again with `Tab` and `space`, and check that VoiceOver reads "Choose the folder Repository for Branch" and its hint. Pick the home folder itself: the pane says to choose a folder inside it, not the home folder, and the path kept does not change. Pick a folder outside the home folder, such as `/Applications`: the pane says to choose one inside it. Make a link in the home folder to a repository elsewhere on the disk and pick the link: it is refused as outside; make one to a repository inside the home folder and pick it: the path shown is where it leads. Press "Forget": "No folder chosen", the chip says "Choose a repository" when peek opens again, and `grants.folders` of the configuration file is empty. Remove the plugin: its entry leaves the configuration file.

**A setting.** With Releases added: its Repositories field shows the three defaults as its placeholder. Reach it with `Tab`, check that VoiceOver reads "Repositories of Releases" and the hint, type `openai/codex` and press return: open peek, and the chip names Codex alone. Type a repository with a tab pasted inside, or a reordering character: "Not saved" shows under the field and the chip does not change. Empty the field and leave it with `Tab`: the three defaults are back.

**Removing keeps the settings.** With Releases added, on, granted the network and set to `openai/codex`: turn it off and remove it. The configuration file keeps `releases` with `"enabled": false`, its setting and empty `grants`. Quit and start again: still there. Add Releases again from the catalog or its file: it arrives off, the network not granted, and its Repositories field says `openai/codex`. With Linear, keep a token, remove it and look in Keychain Access: the item of Blossom for it is gone.

**A token.** Follow "Trying it by hand" in `plugins/linear/README.md` with a personal key of Linear that only reads: keep it, see the chip say "Needs its token" until "Sending with its token" is on, then the count; reach the field, Keep, Delete and the switch with `Tab`, and check that VoiceOver reads "Token of Linear for api.linear.app" and announces a token that was not kept. Type a token with a space: "Not kept" shows. Lock the Mac and wake it with the plugin on: no dialog. Delete it, remove the plugin, and check in Keychain Access that no item of the service `Blossom plugin credential` is left. A development build that is not signed may be refused by the data protection keychain; the pane then says the token was not kept.

**Reviews.** Pending, and only in a signed build, since the Keychain refuses an unsigned development build: follow "Trying it by hand" in `plugins/reviews/README.md` with a fine-grained token of GitHub that only reads pull requests and commit statuses. Check that the two groups match the searches `is:pr is:open review-requested:@me` and `is:pr is:open author:@me` on GitHub, that a pull request with failing checks adds `1 failing` to the chip and the red cross to its row, that the links open the pull requests, that "Only within" narrows both groups, and that the pane offers no field of a token for `github.com`. Write down what GitHub answers without a token and whether the checks show with a fine-grained token, which its README lists as not verified.

**A token of Vercel.** Pending, and only in a build signed with a team, since the development build cannot keep a token: follow "Trying it by hand" in `plugins/vercel/README.md` with a token scoped to one team or one project. Keep the token for `api.vercel.com`, the one field of a token it has; `vercel.com` has none. See the chip say "Needs the network", then "Needs its token", then what is building, queued or failed; compare the panel with the Deployments tab of the dashboard and open a link; fill Team for a token of the whole account; push a commit and see "1 building"; revoke the token in Vercel and see "Token refused"; delete it, remove the plugin, and check in Keychain Access that no item of the service `Blossom plugin credential` is left for `api.vercel.com`. Its fixtures were written by hand from the documentation, never read from the real API, so note any field, state or order that differs.

**In AssemblyScript.** Run `bun run build` in `sdks/assemblyscript/examples/status` and in `sdks/assemblyscript/examples/manifest`, remove Status and Manifest if they are added, and add `build/status.wasm` and `build/manifest.wasm` of those folders: each must behave exactly as its Rust above, chip, panel, Refresh and grants. Then `bun run plugin tides assemblyscript`, `bun install`, `bun run build` in `plugins/tides` and add `plugins/tides/build/tides.wasm`: a chip "Tides Ready"; delete `plugins/tides` afterwards.

Remove the links under `~/.config/blossom` that the manifest and outdated checks made afterwards.

### 16. Plugins in JavaScript

1. `cd sdks/javascript/examples/status && bun run build`. In the Plugins pane, "Add plugin": the panel of the system offers `.wasm` and `.js` files. Pick `build/status.js`: Status is added and on, and its network switch is off.
2. Hover the ear: the chip says `Status` and `Needs the network`. Turn on its network: the next look says how the three services are, and its panel lists them with their links and "Refresh", as the plugin in Rust does.
3. Quit and start Blossom: the first plugin in JavaScript is described within about a second of the others, the time to compile the engine once; Activity Monitor shows no thread of Blossom left busy once peek has closed.
4. In a folder of your own, write `endless.js`: `export function describe() { return JSON.stringify({ contractVersion: 1, displayName: "Endless", contributions: { indicator: true } }); } export function indicator() { for (;;) {} }`. Add it and hover the ear: after two seconds Endless says it ran out of time in the Plugins pane, the other chips are there, and Blossom stays responsive.
5. Replace the loop with `throw new Error("broken")`, add it again: the pane says the plugin could not be read, with `its indicator threw Error: broken` under it.
6. Add `endless.js` renamed `status.js` over Status: it takes its place, off, and `status.wasm` of a plugin in Rust with that name, if there was one, is gone from the folder.

Remove both plugins afterwards.

**Coins**, the first plugin of the repository in JavaScript. It needs no token and no Keychain, so dev is enough; it reaches `api.coingecko.com`, so the Mac needs the internet.

1. `cd plugins/coins && bun run build`, then start dev. Open settings with `⌘,`, choose Plugins, then "Add plugin", and pick `plugins/coins/build/coins.js`: Coins is added and on, with one switch of the network naming `api.coingecko.com` and off, and two settings, Coins with `bitcoin, ethereum, solana` as its placeholder and Currency with `usd`. The pane says that with the network it could send what is typed in its settings.
2. Hover the ear: the chip says `Coins` and `Needs the network`. Open the command bar, type `coins` and pick "Open its panel": it says to turn on its network.
3. Turn on its network, close peek and hover the ear again: the chip says `BTC`, a price such as `97.2k` and its change with `▲` or `▼`, close to what `coingecko.com/en/coins/bitcoin` shows. With VoiceOver, the chip reads the arrow.
4. Open its panel: `Data provided by CoinGecko, in USD, with the change over 24 hours`, and three rows, Bitcoin, Ethereum and Solana, each with its price in dollars with commas, its change with an arrow and, for a rise, the green check, for a fall, the red cross; a change of `0.0%` has no icon. VoiceOver reads the state first, then the symbol, the name and the value.
5. Within a minute, open the panel again: the same figures, kept from the last reading. After a minute it reads again and they may move.
6. Type `solana, nocoin, Solana, bit coin` in Coins and `eur` in Currency, and open the panel: Solana in EUR, a row `nocoin` that says `Not found on CoinGecko` with the gray icon of a skipped stage, and a chip that says `bit coin` was ignored. Type `xyz` in Currency: a chip says the prices are shown in USD. Empty both fields: the defaults are back.
7. Turn its network off: the chip says `Needs the network` again at the next look.

Remove Coins afterwards.

**Weather**, in JavaScript too. It needs no token and no Keychain, so dev is enough; it reaches `geocoding-api.open-meteo.com` and `api.open-meteo.com`, so the Mac needs the internet.

1. `cd plugins/weather && bun run build`, then start dev. In the Plugins pane, "Add plugin", and pick `plugins/weather/build/weather.js`: Weather is added and on, with one switch of the network naming `api.open-meteo.com`, `geocoding-api.open-meteo.com` and `open-meteo.com`, off, and two settings, City, empty, and Unit with `celsius` as its placeholder.
2. Hover the ear: the chip says `Weather` and `Choose a city`. Open its panel from the command bar: `Type a city in its settings`.
3. Type `Berlin` in City and hover the ear: `Needs the network`. Turn on its network, close peek and hover again: the temperature in Berlin in whole degrees and a word, such as `4° Rain`, close to what the page of Berlin on `open-meteo.com` shows.
4. Open its panel: `Berlin, Germany`; rows Now with the state in words and the temperature in `°C`, Feels like, Wind in km/h, and Today with its high and low; a meter of the chance of precipitation today; chips of sunrise and sunset in the time of Berlin; three rows named after the next three days; the link `Weather data by Open-Meteo.com`, which opens `https://open-meteo.com/`; and a chip `Location data by GeoNames`. VoiceOver reads each row, the meter with its percentage, and the link.
5. Open the panel again within ten minutes: the same figures, kept. With Little Snitch or the log of a proxy, if you have one, see one request to `geocoding-api.open-meteo.com` for the city and one to `api.open-meteo.com` at most every ten minutes.
6. Type `fahrenheit` in Unit: `°F` and mph. Type `kelvin`: a chip says it is shown in celsius. Type `Zürich` in City: `Zurich, Switzerland`, the English name Open-Meteo gives. Type `Zzqxv`: `City not found`. Type `<b>`: `Not a city name`, with nothing sent.
7. Empty City: `Choose a city` again, with nothing sent though the network is on. Type `Berlin` again and turn its network off: `Needs the network` at the next look.

Remove Weather afterwards.
**Clocks**, the time in other cities. It needs no token, so dev is enough; it reaches Open-Meteo, so the Mac needs the internet. Keep a page such as `time.is` open to compare.

1. `cd plugins/clocks && bun run build`, then start dev. Add `plugins/clocks/build/clocks.js` from the Plugins pane: Clocks is added and on, with one switch of the network naming `geocoding-api.open-meteo.com`, `api.open-meteo.com` and `open-meteo.com`, off, and one setting, Cities, with `Tokyo, London, New York` as its placeholder.
2. Hover the ear: the chip says `Clocks` and `Needs the network`. Open its panel from the command bar: it says to turn on its network, and no row has a time.
3. Turn on its network, close peek and hover the ear again: the chip says `Tokyo` and the time in Tokyo, to the minute, as `time.is/Tokyo` shows it. Leave peek open across a change of minute and open it again a minute later: the minute moved, and no second is ever shown.
4. Open its panel: `Here`, the time of the Mac and its offset from UTC, then Tokyo, London and New York, each with its country, its zone, how many hours ahead or behind the Mac it is, its time, and `+1 day` or `-1 day` where its date differs from the Mac. Check each against `time.is`. The two links at the foot open `open-meteo.com` and its licence page in the browser. VoiceOver reads each row, its time and its difference.
5. Type `Kathmandu, Qwxzv, x, kathmandu, Adelaide` in Cities and open the panel twice: Kathmandu with a difference that ends in 45 minutes, Adelaide with one that ends in 30, and chips that say `Qwxzv` was not found and `x` was ignored; Kathmandu shows once.
6. Type seven cities: a chip says only the first six are shown. Empty the field: the default is back.
7. Turn its network off and open the panel: it says to turn it on, and no row has a time.

Summer time can only be checked on a day it changes in one of the cities: set Cities to a city whose clocks change that day, open the panel before the change and again more than three hours after it, and see its time and difference move by an hour.

Remove Clocks afterwards.

**Countdown**, how long until a date. It asks for nothing, so dev is enough and no internet is needed.

1. `cd plugins/countdown && bun run build`, then start dev. Add `plugins/countdown/build/countdown.js` from the Plugins pane: Countdown is added and on, with no switch of a capability and two settings, Name with `Launch` as its placeholder and Date with none.
2. Hover the ear: the chip says `Launch` and `No date set`. Open its panel from the command bar: it says how to write a date.
3. Type a date about two weeks ahead in Date, such as `2026-12-20`, and hover the ear again: the chip reads `Launch in` and the days left as a calendar counts them from today. Its panel writes the date whole with its weekday, says `From the start of the day, local time of this Mac` and the offset of the Mac, `Ahead` with the pending icon, and the days, hours and minutes left. VoiceOver reads the state and `Ahead`.
4. Type a time five minutes ahead today, such as `2026-12-02T16:05`: the chip says `in 5 min`, then a minute less at each look a minute apart, then `is now` and `was 1 min ago`; it never shows seconds. The panel then says `Reached` with the completed icon and `Since`.
5. Type `2026-12-20T15:00Z`: the panel says `UTC, as written`. Type `2026-02-30`, `tomorrow` and a long line: the chip says `Date unreadable` and the panel shows what was typed, made plain. Type `Product launch` in Name: the chip takes that label. Empty both fields: the defaults are back.

Remove Countdown afterwards.

### 17. The catalog

Without the catalog published, try it with a catalog of your own on the Mac, signed with a key of the test: Blossom must trust that key, so this needs a build of your own with its public half in `KEYS` of `crates/infrastructure/src/catalog/keys.rs`, never committed.

1. In a scratch checkout: `bun run catalog key --private <a folder outside it>/test.key`, paste the public half in `KEYS`, commit it there, and `bun run catalog build`; then sign it as the workflow does, from `apps/catalog/public`, with an OpenSSL 3 or later first in `PATH` and `CATALOG_KEY="$(base64 < <that file>)"` exported: the lines of the step `Sign the index` of `.github/workflows/catalog.yml`.
2. Serve the folder: `cd apps/catalog/public && python3 -m http.server 8137 --bind 127.0.0.1`, and start that build of Blossom with `BLOSSOM_CONFIGURATION` naming a file in a folder of your own and `BLOSSOM_CATALOG=http://127.0.0.1:8137/`.
3. **Browsing.** Open the Plugins pane: nothing is read until "Browse the catalog" is pressed; the server prints no request before. Press it: the plugins of the repository, each with what it asks for, "Passed the checks every plugin passes", its size and "README".
4. **Adding.** "Add" on Status: "Adding…", then Status in the list above, off, with its network switch off. "Added" in the catalog.
5. **A failure.** Stop the server and press "Refresh": "Blossom could not reach the catalog." with the detail, and nothing changed. Serve an `index.json` edited by hand: "The catalog is not signed by a key this Blossom trusts".
6. **A revocation.** Revoke Status in `revoked.json` of the scratch checkout, build, sign and serve again, then "Refresh": Status shows "Withdrawn", no switch, and the reason; restart Blossom, and it is still withdrawn.
7. **Keyboard and VoiceOver.** Reach "Browse the catalog", "Add", "Replace" and "README" with `Tab`; VoiceOver reads "Catalog" as a heading, "Add Status", "Replace Outdated with this version" and "Read the README of Status".

Delete the scratch checkout, its key and the folder of the configuration afterwards.

### 18. Login item and opening again

**A release build reconciles.** See "Release builds" in [distribution.md](distribution.md#release-builds). Build Release and start it with `opensAtLogin` set to `true`: Blossom shows in the login items of System Settings. Take it out there and start it again: it is back. Turn the switch off in settings: it leaves and stays out after the next start. Note which status the system reports for an app signed ad hoc.

**Opening Blossom again opens settings.** See the longer script in "Release builds" of [distribution.md](distribution.md#release-builds):

1. With "Hide until something needs you" on, open Blossom from Spotlight and from Finder: settings opens.
2. `⌘W`: the app in front before has the keyboard. `⌘Q` then quits that app, not Blossom.
3. With settings open, switch app, open Blossom again and `⌘W`: the other app gets the keyboard.
4. Log in with "Open Blossom at login" on: settings does not open by itself.

### 19. Toast, sound and tap

1. **The cues.** With dev and "Play a sound when an agent is done" on: a Pop and a tap at about 4 seconds with the toast, a Tink and a tap at about 6 with the question; the permission at 8 may play nothing, since it falls inside the two seconds a cue holds.
2. **One cue for several things.** Three sessions that complete within a second play one sound; a failure two seconds after a completion plays its own.
3. **The tap on approving.** On a MacBook trackpad, with a finger resting on it, approve with a click: one tap. Approve with `A` and note whether it is felt. Approve right after a failure toast: the sound of the failure still plays.
4. **The tap of peek.** With a finger resting on the trackpad, move the pointer to the ear and stop: peek opens with one tap, the same as on approving. Move away and back: one more. Swipe down with two fingers on the ear: peek opens with the same tap. Turn off "Trackpad tap on alerts, peek and approvals" in General: peek opens without a tap, and so do toasts and approvals. With "Hide until something needs you" on, nothing taps.
5. **The time of each toast.** With five agents: the toast of the first session that completes leaves about 2 seconds after it grows; the one of the session that waits for the user, at about 12 seconds, stays about 2 as well. With two sessions of a real agent that complete within a few seconds of each other, the second toast takes the place of the first when its time is over without the shape shrinking or growing again: only the words change, the second is held its whole 2 seconds, and VoiceOver says it.
6. **How long it worked.** With dev, the toast of the first session says "is done · 4 sec" or close, after the name of its agent, on one line; VoiceOver says it with the rest. With Claude Code, a turn of about twelve minutes says "· 12 min", and a turn of twelve minutes that asked a question near its end still says "· 12 min". A failure says none.
7. **The pointer holds a toast.** With dev, a Finder window under the notch, and the pointer away from the top of the screen: when the first toast grows, move the pointer onto it and keep it there for ten seconds. The toast stays. Click it: the Finder window under it takes the click, and Blossom takes no key. Move off: the toast leaves about 4 seconds later. Park the pointer where the toast will grow before it does, and do not move: it leaves after its time.
8. **Motion.** "Motion" in [design.md](design.md#motion), six steps: the springs, Reduce Motion turned on while running and at start, `Tab` twice within a third of a second while a request fades in, and a blink on macOS 14 and 15. Its first step does not account for the toast, which shows at 4 seconds.

### 20. GitHub Actions and the mock pipeline

**GitHub Actions.** "Checks by hand" in [`../../adapters/actions/README.md`](../../adapters/actions/README.md#checks-by-hand), six steps, with a workflow of two jobs started by `workflow_dispatch` and an environment that requires a review. Not tried by hand.

**No toast for what ended before Blossom watched.** Checked with tests, not by hand, and nothing needed to change: the adapter does not start a session for a run that had finished when it first listed the runs, the test `runs that finished before the adapter watched are not shown` of `adapters/actions/tests/watcher.ts`, and the core raises no toast for a session that any adapter announces already done or failed, `a_session_an_adapter_announces_already_finished_raises_no_toast_and_no_cue` of the reducer; only a status that changes while Blossom runs raises one. By hand: with a run that finished a minute ago, start Blossom watching its repository: no toast and no sound. Start a run and let it finish: one toast.

**The stage bar.** With the pipeline:

1. Rest on the notch while the first run works: peek shows "blossom · CI main", the bar and `Test · 2 of 4`.
2. Click the row: detail lists Build, Test, Package and Deploy, "waiting" on the stages that have not started. `↩` after the dwell opens `https://example.com/nimbus/nimbus-main`. A quick `↩ ↩` on a row of peek opens detail and not the browser.
3. When the second run of `blossom` fails, open its project: "CI feature/stages", three full segments and one dim, "Stopped at Package" and the chip Failed.
4. VoiceOver reads "Stage 2 of 4". With Reduce Motion on, nothing new moves.

**A project.** With the pipeline, once the three later runs started, about 22 seconds in:

1. Rest on the notch: under Nimbus CI, one row "blossom · 3 runs" with a chevron to the right and the position of its run furthest along at the trailing edge, and "website · Deploy main" alone. Once the second run failed the trailing edge says "1 failed" in the Failed chip.
2. Click "blossom · 3 runs": the chevron turns down and "CI main", "CI feature/stages" and "Lint feature/stages" follow it, indented. Peek grows with them; click "Lint": its detail opens, so the last row of the open project takes the click. `←`: peek is back with the project open and "Lint" selected.
3. Click the row of the project: it closes and the selection is on it. Press `↓` until the accent is on it, `↩`: it opens; `↓` walks its three runs, then "website"; `↑` back to the project and `↩`: it closes.
4. Move away and rest again: the project is closed.
5. `⌥ Space`: under Sessions, "blossom · 3 runs" and "website · Deploy". `↓ ↩` opens the project in place and the bar stays; `↩` again closes it. Type `lint`: one result, "blossom · Lint feature/stages", not stacked.
6. With VoiceOver, move to the row of the project: "blossom, 3 runs. 1 failed. Closed, button". VO-Space opens it, and it then says Open. In the bar, `↓` to it is announced the same way.

### 21. Full screen and displays

1. **Full screen.** With dev and an app in native full screen: the ear is gone while that app is active and back when another app or the desktop is. A request still opens its panel. Swiping between two full screen spaces does not flash the ear.
2. **A display without a notch.** The ear and live end where the menu bar ends, with the menu bar shown and set to hide.
3. **macOS 14 and 15.** Check 3 of "Manual checks" in [logos.md](logos.md#manual-checks): with five agents, the first tile shows a logo of the catalog, the second the mark the mock sends, the third initials. The blink of step 6 of Motion above too.
4. **Starting on macOS 14.** CI builds with the oldest Xcode Blossom supports but has no macOS 14 to run on, see [../architecture/pipeline.md](../architecture/pipeline.md#continuous-integration). On macOS 14, the app built on another Mac and copied over passes `--selftest`, then starts with dev and draws the ear; a crash at launch names a symbol newer than macOS 14.

### 22. The window and the system

**A tiling window manager.** With yabai or AeroSpace running and dev:

1. Wait for the ear and for the request: neither the ear nor the panel is moved, resized or tiled, and no other window makes room for them.
2. With VoiceOver, step 3 of "Manual checks" in [../quality.md](../quality.md): the window chooser lists the panel, and the request is said when it opens.

**Displays that change.** With dev and a display without a notch:

1. Connect it, set "Show on" to Main display and make it the main one: the notch moves there once, without a frame drawn stretched between the two displays.
2. Change the resolution of either display in System Settings: the notch lands where the new notch or menu bar is, once.
3. Close the lid with the display connected, and open it again: the notch follows each time.

**Sleep, lock and the lid.** With dev and one session working in live:

1. Lock the screen with `⌃⌘Q`, wait a minute and unlock: live is where it was, its time is right, and resting on it opens peek.
2. Put the displays to sleep with `pmset displaysleepnow` and wake them: the same.
3. Close the lid without an external display, wait, and open it: the same, and the ear is on the notch, not stretched or shifted.
4. Switch to another user and back: the same.
5. The cost, as "While the window cannot be seen" in [../quality.md](../quality.md) says.

**Mission Control.** Not tried by hand: write what is seen here. With dev and live or peek shown:

1. Open Mission Control with `⌃↑` or three fingers up, slowly with the trackpad: watch the notch while the overview opens, stays and closes. Expect it drawn as before, not stretched, squeezed or moved with the windows.
2. The same with a request panel open, and with the ear alone.
3. Close the overview and rest on the ear: peek opens as before.

If the notch deforms, write it under "Known gaps" of [README.md](README.md). The fix may use only public calls, such as hiding the window while the overview shows; a window kept off screen and asked every moment whether the overview is open is not one of them.

**Swiping between Spaces.** Not tried by hand: write what is seen here. With dev, live shown, two desktops and an app in native full screen:

1. Swipe slowly with three or four fingers from one desktop to the other, and stop halfway: the notch stays where it is, on the notch, and does not slide with the desktop.
2. The same between a desktop and the app in full screen, where the notch hides as "Full screen and displays" says: it does not slide out with the desktop before it hides.
3. The same with `⌃→` and `⌃←`.

The window asks to be on every Space and to stay put while they change, `canJoinAllSpaces` and `stationary`. If it slides anyway, it stays a known gap: the ways around it are private calls of the window server, which Blossom does not use. Write it under "Known gaps" of [README.md](README.md).

**The first click.** The view that hosts the notch accepts the first click on a control although the panel does not have the keyboard: a throwaway test asked it, for a click on a button, and it said yes, and no for a click on empty space. So nothing was changed. With dev, typing in another app:

1. Rest on the ear until peek opens, move into it and click a row at once, without waiting: detail opens with that one click.
2. Click a chip at the foot of peek: its plugin panel opens with that one click.
3. With a request open by itself, move into it and click an answer after the pause: it answers with that one click, and the app you typed in keeps its keyboard until then.

**Apps that fill the screen.** With dev, live shown, and a game or a video player such as VLC in its own full screen, not the green button:

1. With "Hide over apps that fill the screen" off, the default: the notch stays over it. Activity Monitor shows Blossom idle.
2. Turn it on: within a second the notch hides; leaving the app, or its full screen, brings it back within a second. A request still opens its panel.
3. Turn "Hide in full screen apps" off: the row below is dimmed and the notch stays over the app.
4. A window zoomed to fill the space under the menu bar, not the whole display, does not hide the notch.

**The swipe.** With dev, a MacBook trackpad, and typing in another app:

1. Move onto the ear and at once swipe two fingers down: peek opens without the hover delay. Type a letter: it goes to the other app. Wait half a second without moving and press `↓`: the first row is selected.
2. Swipe two fingers up on the strip of peek: peek closes and does not open again while the pointer stays. Swipe down: it opens.
3. One long swipe down and up again without lifting: only the first direction acts.
4. Swipe sideways on the ear, and scroll the list of a long peek: nothing opens or closes, and the list scrolls.
5. With "Natural scrolling" off in the trackpad settings: down still opens and up still closes.
6. With a request put off: swiping down on the ear opens nothing new over the request panel the pointer brings, and a swipe on the request panel answers nothing.
7. A mouse wheel on the ear does nothing.

### 23. Removing Blossom

Only with a Debug build, which removes only what is its own; see [../decisions/removal.md](../decisions/removal.md). Quit every Blossom first.

1. Run `apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom --uninstall`: it lists the entries of `~/Library/Application Support/Blossom Development`, `state.json` among them, says that the hooks in the files of your tools and `~/Library/Application Support/Blossom` belong to the installed Blossom and stay, counts the tokens of "Blossom Development plugin credential" and asks. Answer `no`: nothing changes.
2. With the Debug build running, from dev or Finder, run it again: it asks you to quit first and removes nothing. A release Blossom that runs does not stop it.
3. Run it again and answer `yes`: the folder of Blossom Development is gone, its tokens are gone from Keychain Access, the files of your tools are as they were, and the Debug app is in the Trash. Build again afterwards.


### 24. Live

With dev: in the first two seconds the notch is wide on both sides; when the second session starts it stays wide, with the tile of the first agent and `+1` beside it, and the activity and the time of the first session; when that one completes, the second is live and the count goes; with five agents, the count rolls up and down as sessions start and end, and VoiceOver reads it as "2 more sessions working". Resting on live, also far from the notch, opens peek. A long activity is cut with an ellipsis in live and in a row of peek, never wrapped.

**Digits that roll.** With dev, and a session working without a progress:

1. Watch the time in live: its seconds change in place, and when a minute passes the digits roll once, over about 300 ms, without a flash. The activity and the badge beside it do not move.
2. Open peek and detail: the time of a working row, of the header of detail and of a working step rolls every second, and the `+N` of the ear, the count of a group, `118 / 240` and the position of a stage roll when they change. None of them grows or shrinks while the number of its digits stays the same.
3. Turn on Reduce Motion: every one of them changes in place, with no roll.

### 25. Motion

The values of the motion are starting points for the maintainer to tune by eye. Each step says what to look at and which token of `ThemeMotion`, in `apps/macos/sources/presentation/theme/motion.swift`, to change when it does not convince; [../design/tokens.md](../design/tokens.md#motion) lists them. With dev and Reduce Motion off:

1. **Arriving and leaving.** Rest on the ear: peek grows with a light bounce, its height in place a little before its width; move away and it closes sooner, without a bounce. The same with the request panel at 8 s, the command bar with `⌥ Space` and the toast at 4 s. Too bouncy or too slow on the way in: `opening`, or the arrival of one surface, such as `peekArrival`; too abrupt or too slow on the way out: `closing`, or a departure such as `peekDeparture`.
2. **The shape first.** As peek opens, its rows appear a moment after the shape starts to grow, growing a little into place from the top; as it closes they go at once, and the tiles of the ear come back near the end. Content too early or too late: `contentHiddenShare`; its growth too visible or not enough: `contentEntryScale`.
3. **Changing course.** Rest on the ear and leave before peek has finished opening, then come back at once; open the command bar and, while it grows, rest on the ear. The shape never stops halfway, a reversal starts from where the shape is drawn, and nothing shoots far past its place. If a shape still passes its place by too much, lower the bounce of `opening` before `overshootLimit`, which only cuts what passes it.
4. **The ear answers the pointer.** Move the pointer onto the ear and keep it still: before peek opens, the ear grows a little away from the notch and below it; cross the ear quickly and it grows and shrinks back; on live it grows on both sides. With Reduce Motion nothing grows. Too much or too little: `pointedEarGrowth` in `theme/sizes.swift`.
5. **Two paces to compare.** Rest on the ear, leave and come back, several times, first as it is, with `pointerPace` at `.prompt`, 150 ms to open and 300 ms to close, then with `.patient`, 250 ms and 180 ms. With `.patient` the ear has finished growing when peek opens and peek closes sooner after the pointer leaves; with `.prompt` peek opens sooner and forgives a pointer that slips out for a moment. Keep the one that feels better; both are in `theme/pace.swift`.
6. **Peek does not open again under the pointer.** Rest on the ear, click inside peek and press `esc` with the pointer still on the ear: peek closes and stays closed while the pointer stays; move away for a moment and back, and it opens. A click does not close peek: on a row it opens its detail, elsewhere it does nothing. Built this way already; the test `peekClosedUnderThePointerDoesNotOpenAgainUntilThePointerLeavesAndComesBack` follows the pointer through it.
7. **Buttons.** In the request panel at 8 s, put the pointer on an answer without pressing: it grows very slightly; press and hold: it shrinks a little and dims; release outside it: it comes back. The same on the buttons of the settings window. Growth too visible or invisible: `pointedScale`; press too strong or too weak: `pressedScale` and `pressed` in `theme/opacity.swift`.
8. **The ring that turns.** Open peek while a session works: the arc of its ring turns once a second, and a ring that shows a progress shrinks a little, dims and comes back, slowly; the done check and the amber dot stay still, and so does the ring with Reduce Motion. Too fast or too slow: `breathingHalfCycle`; too deep or too faint: `breathingScale` and `breathing` in `theme/opacity.swift`.
9. **Loops out of sight.** With peek open on a working session, lock the screen with `⌃⌘Q` for twenty seconds and unlock; the time shows the right value at once and the ring turns again. The rate of every loop is `loopFrameInterval`.
10. **Live never empty.** With dev, watch live when a session ends and its toast comes, and when live gives way to the ear: the activity and the time stay drawn, cut by the shrinking shape, until the toast or the tiles appear; there is no black band without text in between. How long it stays: `contentHiddenShare`, which sets when it starts to fade.
11. **Live on a narrow screen.** Nothing to see: a side of live is a third of the space beside the notch, never less than about 100 points on the narrowest screens macOS offers, 800 wide without a notch and 1024 with one, where the tile and the whole time fit. Live never has to drop its tile or its text. The test `aSideOfLiveHoldsTheTileAndTheWholeTimeOnEveryScreen` holds it on three screens.

### 26. The first release

Only the maintainer can run these, with a release and the draft it leaves; the steps that lead there are "What only the maintainer does" in [distribution.md](distribution.md#what-only-the-maintainer-does). Use a Mac with Apple silicon where no Blossom was installed, or a new user account.

1. **The workflow.** In the run of the release, `check`, `test` and `build` pass and `notarize` waits for approval in the environment `release`; once approved it signs, the notary accepts and it staples; `verify` passes, `spctl` printing `source=Notarized Developer ID`; `sign` waits for approval too, signs, and `publish` leaves a draft with `Blossom-<version>.zip` and `appcast.xml`. No step prints a key, the certificate or its password: search the logs for their first characters. Then run the workflow from another branch, and once more with `0.1.0` after it is published: `check` stops both times.
2. **First launch from the archive.** Download the archive of the draft, open it in Downloads and open the app: macOS asks once whether to open an app downloaded from the internet, and nothing in System Settings. `spctl --assess --type execute -vv` on it says `source=Notarized Developer ID`. Add a plugin and a plugin in JavaScript: both run. Paste a token in a plugin that asks for one: the pane says it is kept. Settings > About says it cannot update itself from where it is. Quit it, move it to Applications with Finder and open it again: About offers Check for Updates….
3. **From a disk image.** `hdiutil create -srcfolder Blossom.app -volname Blossom blossom.dmg`, open the image and the app inside: About says it cannot update itself from where it is.
4. **A folder that cannot be written.** Copy the app into a folder, `chmod a-w` the folder, open the app: About says it cannot update itself in this folder. `chmod u+w` the folder after.
5. **The runtime.** With no Bun installed, connect an agent: its tile appears, so the adapters run with the runtime inside the app. `codesign --verify --deep --strict /Applications/Blossom.app` passes after.
6. **Nothing until asked.** With "Check for updates automatically" off, watch the connections of Blossom for a minute, in Little Snitch or `nettop -p <pid>`: none to github.com. Press Check for Updates…: one request, and Sparkle says Blossom is up to date.
7. **Homebrew.** Publish the draft and update the cask. `brew install galfrevn/blossom/blossom` on a Mac without Blossom: the caveats show, the app is in Applications, and its first launch asks the one question of 2. Note whether it ran translocated at that first launch: About says so if it did. `brew uninstall --zap galfrevn/blossom/blossom` after `Blossom --uninstall`: the four paths of the `zap` are in the Trash.
8. **The second release.** With the next release published, an installed build finds it, shows its notes as the changelog section, downloads, verifies and installs it, and starts again in the new version with its settings and with the token pasted in 2, which the plugin still reads. Write down whether Sparkle refused the update for its code signature; see "Updates" in [distribution.md](distribution.md#updates). Then, with the older build installed again, serve from the Mac a copy of the feed with one character of `sparkle:edSignature` changed, point Sparkle at it with `defaults write dev.blossom.macos SUFeedURL http://localhost:<port>/appcast.xml`, which Sparkle still reads for tests, and check: Sparkle refuses the update. `defaults delete dev.blossom.macos SUFeedURL` after.
9. **Release builds.** The checks of the login items, of opening Blossom again and of the virtual notch in "Release builds" of [distribution.md](distribution.md#release-builds), and 17 above.

### 27. Plugins that keep time

Build Focus and Breaks with `bun run build` in `plugins/focus` and `plugins/breaks`, start dev with a configuration of your own, and add `build/focus.js` and `build/breaks.js` with "Add plugin". Set Focus to 1 minute of focus and 1 of break in its settings so a segment ends while you watch; an alarm needs a minute at least, so nothing shorter is possible.

1. **A timer.** Start Focus from the command bar and open peek: the chip says `Focus` and a time that counts down every second, with its digits rolling, and stops at `0:00`. Move the pointer away and back: it shows the right time again at once. With Activity Monitor open, the Blossom process takes no CPU while peek is closed.
2. **The switch.** In the Plugins pane Focus has "Alerts", off. With it off the chip says it cannot alert; the timer still moves. Turn it on with the pointer, then with `Tab` and `space`; VoiceOver reads "Alerts for Focus". "By permission" lists Alerts with Focus. `grants.alerts` of the configuration file is `true`.
3. **The toast of a plugin.** With Alerts on, let a segment end: a toast shows the tile and the name of Focus with "Plugin", the title and the detail, and no badge; it does not take the keys of the app in front, and a click on it reaches the app below. With the sound of done on it plays Pop, and nothing with it off. Let a session of the mock finish at the same time: the two toasts come one after the other, and the one of the session has its agent and its badge.
4. **Under a request and hiding.** With a request of the mock open, let a segment end: the toast waits and shows when the request is answered. Turn on "Hide until something needs you" and let one end: nothing shows and nothing plays.
5. **Waking late.** With an alarm set, put the Mac to sleep past its time and wake it: the toast comes within a minute. Quit Blossom with an alarm set and open it after its time: Focus is woken once at start and catches up on what ended.
6. **The kept text.** After a segment, quit and open Blossom: the chip goes on from where it was. The pane says how many bytes Focus keeps; `state.json` holds `plugins.focus`. Remove Focus: the entry leaves `state.json`.
7. **Breaks.** Set its hours to the next few minutes and its interval to 1: an alert comes within the hours and none outside them; "Snooze" and "Skip the next" change the time on its chip.
8. **An older Blossom.** Add `build/focus.js` to a build from before version 2: it stays under the list as "It speaks version 2 of the plugin contract, which this Blossom does not."

### 28. Antigravity CLI

"Checks by hand" in [`../../adapters/antigravity/README.md`](../../adapters/antigravity/README.md#checks-by-hand), eighteen steps, the last for the terminal of a conversation and whether a resumed one fires `SessionStart`, after Repair of hooks connected before. The adapter was written from the documentation of Antigravity and has not been run against a real one. The first seven log the raw payloads of a session with a logger in place of the adapter; if a hook that prints nothing makes Antigravity warn or refuse a tool, the hooks of the adapter need an answer, and the rest waits for a change. Write down the release of `agy`.

### 29. Grok Build

"Checks by hand" in [`../../adapters/grok/README.md`](../../adapters/grok/README.md#checks-by-hand), eighteen steps, the last for the terminal of a session and no failed hook in the scrollback, after Repair of hooks connected before. The adapter was written from the source of Grok Build 1.0.45 and has not been run against a real one. The first seven log the raw payloads of a session with a logger in place of the adapter: the identifiers of a turn, of a call and of a subagent, the process of a hook and the names of the fields of the tools. Check 14 looks at whether a session also shows as Claude Code. Write down the release of `grok`.

### 30. Acting on sessions

No screen sends these intents yet, so the checks are of the protocol and of the mock. The checks with real agents are "Not verified" in [acting.md](acting.md#not-verified); run them before the adapter of that agent declares a capability.

1. **The mock by hand.** From the root of the clone, `bun run adapters/mock/source/main.ts 1`, then type one line at a time: `{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":1}}`; the manifest names `"capabilities":{"start":true,"prompt":true,"cancel":true}` for Aurora. Then `{"jsonrpc":"2.0","id":1,"method":"session/new","params":{"agentId":"aurora","cwd":"/tmp","approval":"ask_before_edits"}}`: a `session/started` for `aurora-owned-1` comes before the answer with its `sessionId`. Then `{"jsonrpc":"2.0","id":2,"method":"session/prompt","params":{"sessionId":"aurora-owned-1","prompt":[{"type":"text","text":"Write the tests"}]}}`: the turn works and asks `Edit README.md`; answer its request with `{"jsonrpc":"2.0","id":<its id>,"result":{"outcome":{"outcome":"selected","optionId":"allow"}}}` and the answer to `2` is `end_turn`. Send another prompt and, while it works, `{"jsonrpc":"2.0","method":"session/cancel","params":{"sessionId":"aurora-owned-1"}}`: its answer is `cancelled`. A prompt to `borealis-session` is refused with `-32010`. End with `ctrl-D`.
2. **The setting in the file.** With dev, quit, add `"acting": ["aurora"]` to the entry of the mock in `adapters/mock/local.json` and start again; turning an adapter off and on in the Agents pane keeps the line, and the file has no `acting` for an adapter where it is off.
3. **Nothing without the setting.** Covered by the tests of `crates/application/src/acting`; with a screen, try a reply to an agent where acting is off and see that nothing leaves.

### 31. Kiro CLI

"Checks by hand" in [`../../adapters/kiro/README.md`](../../adapters/kiro/README.md#checks-by-hand), sixteen steps, the last for the terminal of a session, after Repair of hooks connected before, with Kiro CLI 3.4.0 or later. The adapter was written from the documentation of Kiro and has not been run against a real Kiro CLI. The first six log the raw payloads of a session with a logger in place of the adapter: the shell and the process of a hook, the input of each tool, and whether the terminal waits for the permission hook. Write down the release of `kiro-cli`. What the research could not see is "Not verified" in [kiro.md](kiro.md#not-verified).

### 32. Plan limits

Start with the mock, which plays both kinds of limits, see [`../../adapters/mock/README.md`](../../adapters/mock/README.md#plan-limits):

1. **The line.** Run `bun run dev`, answer the question and the permission of the mock, and open peek: under Aurora Code, `5 h 74% · week 31%`; under Borealis, nothing. Keep peek open for three minutes: the 5 h share of Aurora goes to 75 % and then 76 %, never more often than once a minute. Open the detail of the session of Aurora: each window with "resets in", 2 hr and some minutes, and 3 days.
2. **The switch.** Turn on "Start command lines to read limits" in Settings > General and open peek again: within a minute Borealis shows `5 h 38% · week 12%`. Turn it off: Borealis is not asked again; its line stays until the adapter starts again.
3. **The toast.** Delete `adapters/mock/local.json`, run dev again, set "Warn when a plan limit passes" to 75 % at once, and answer what the mock asks. Open peek a minute and a half after the start and close it: one toast, "Aurora Code used 75% of its 5 h limit", "It resets in 2 hr …", with the badge of "needs you" and Tink while that sound is on. Open and close peek again a minute later: no second toast. The 5 h share of Aurora is drawn as a chip of "needs you" in peek from then on.
4. **Hidden.** With "Hide until something needs you" on, nothing of step 3 shows.

Then the real tools. Nobody has run these. The Codex adapter was tested only against transcripts written by hand, and the Claude Code probe only against a script that answers what the study read in the program: **the request `get_usage` was never sent to a real `claude`**. See [limits.md](limits.md).

1. **Codex.** With Codex connected, signed in with ChatGPT, run one turn. Open peek: under Codex, `5 h N% · week M%`, the same shares as `/status` in Codex. Open the detail of the session: each window says when it resets, as Codex does. Signed in with a key of the API instead: no line.
2. **The switch off starts nothing.** With "Start command lines to read limits" off, run a Claude Code session and keep peek open for two minutes: `pgrep -fl 'claude --print'` finds nothing, and Claude Code shows no line.
3. **Claude Code, for the first time.** Turn it on, with Claude Code signed in to Pro or Max, and open peek on a Claude Code session. Within a few seconds `pgrep -fl 'claude --print --verbose'` finds one process and the line shows `5 h N% · week M%`, the shares of `/usage` in Claude Code. If nothing shows, run by hand `printf '%s\n' '{"type":"control_request","request_id":"1","request":{"subtype":"initialize"}}' '{"type":"control_request","request_id":"2","request":{"subtype":"get_usage","skip_behaviors":true}}' | claude --print --verbose --input-format stream-json --output-format stream-json --no-session-persistence --tools "" --strict-mcp-config --settings '{"disableAllHooks":true}'` and note what it answers: whether it needs `--verbose`, whether it answers before a message, and the shape of `rate_limits`. Write the version of Claude Code next to the result.
4. **What the probe leaves.** After step 3: no new session in `claude --resume`, no file new under `~/.claude/projects`, no hook of yours ran, and no session of Blossom appeared for the probe. Close peek: the process ends within two minutes.
5. **The account.** Start Blossom from Finder, not from a terminal: the shares are those of the account of your terminal sessions.
6. **The toast.** Set "Warn when a plan limit passes" below a share you already used: after the next read, one toast, "Claude Code used N% of its 5 h limit". Another turn raises no second one. With "Hide until something needs you" on, nothing shows. With the sound of "needs you" on it plays Tink, off it plays nothing.
7. **Failures.** Rename `claude` out of the path for a minute while peek is open: the line stays, and the adapter tries again after five minutes, not every minute.

### 33. What a request would do

Claude Code was not run against the adapter. These check what reaches the notch and what does not; how the panel draws it is 37.

1. **The mock.** Run `bun run dev`. At sixteen seconds Aurora asks to "Leave plan mode and follow this plan", at eighteen Borealis asks to edit two files, at twenty-six Aurora asks two questions at once. *Does each open the request panel with its title, and does Settings > General have "Show what a request would do", on?*
2. **Nothing elsewhere.** While those requests wait, open peek, the command bar and the detail of each session. *Does any of them show a line of the plan, of a file or of the command?* None should.
3. **The switch.** Turn "Show what a request would do" off, quit and run dev again without deleting anything: the requests arrive the same, and Blossom drops what they would do. *Does `adapters/mock/local.json` say `"showsWhatRequestsWouldDo": false` among its preferences, and does `adapters/mock/state.json` hold nothing of a request?*
4. **About.** Copy the text of Settings > About while a request waits. *Does it hold nothing of the plan, the files, the command or a terminal?*
5. **Claude Code, a plan.** With Claude Code connected, start it in plan mode with `claude --permission-mode plan` and ask it to plan a small change. *Does the request panel open on "Leave plan mode and start on this plan" while the terminal shows its own dialog?* Answer in the terminal and note what Claude Code does. Ask again and answer Approve in Blossom: *does Claude Code leave plan mode and start, and in which mode?* Ask a third time and answer Keep planning in Blossom: *does Claude Code stay in plan mode and say that the plan was not approved?*
6. **Claude Code, two questions.** Ask `use the AskUserQuestion tool to ask me two questions at once: which database, Postgres or SQLite, and which cache, Redis or none`. *Does one request hold both?* Answer the first in Blossom and type the second: *does Claude Code go on with both answers?*
7. **Claude Code, the terminal.** Send a prompt from Terminal, then one from iTerm, inside and outside tmux. The jump itself is checked in section 37. *Does the first prompt of each session take about 50 ms longer than before, and no more?*
8. **Grok Build.** With Grok Build installed, run a session in a folder with Claude Code's hooks. *Does Grok Build note no failed hook of Claude Code in its scrollback?*

### 34. Peek by project and names by hand

The tests mount peek in a real window and click and type in it, but nobody has opened peek by project or renamed a session with the pointer on a real notch. Start with `bun run dev`.

1. **The switch.** Open peek, click it, and press `G`. *Does the caption read `N projects`, and does "Grouped by" show Project selected?* Click Agent in the control: *does it go back?* Quit and run dev again: *does peek open in the grouping you left, and does `adapters/mock/local.json` say `"peekGrouping"`?*
2. **The order.** Grouped by project, while the mock asks its question: *is the project that needs you first, with that row first in it, each row led by the tile of its agent?* Wait until a session is done and none of its project works: *does the project fold into one row, `<project> · 1 session, done 2 min ago`, last but "No project"?*
3. **The fold.** Select the folded row with the arrows and press `↩`, then click it: *does it open and close in place, its chevron turning?* Close peek and open it again: *is it folded again?*
4. **Long lists.** With `overflow.json`, grouped by project: *does the list scroll past 320 points and follow the selection, the control and the footer staying in place?*
5. **Plan limits.** Grouped by project, while Aurora offers its limits: *is there one line, the tile of Aurora, its name and `5 h 74% · week 31%`, above the first project?*
6. **Renaming.** Select a session row and press `R`. *Does its title become a field holding the title alone, the footer showing `↩ save` and `esc cancel`?* Type a name and press `↩`: *does the row, detail, the command bar and live use it, `<project> · <name>`?* Press `R`, empty the field and press `↩`: *does the title of the adapter come back?* Press `R`, type, press `esc`: *is nothing changed and peek still open?*
7. **Typing with the pointer away.** Press `R`, move the pointer off peek and keep typing: *do the letters go to the field and not to the app in front, and does peek stay open?* Press `↩`: *does peek close, the name saved?* Again, then click in another app instead: *is the name saved and does the click reach that app?*
8. **A non-Latin layout.** With a Cyrillic or Greek layout, `G` and `R` by the keys of the Latin letters: *do they switch and rename?*

### 35. Kimi Code

"Checks by hand" in [`../../adapters/kimi/README.md`](../../adapters/kimi/README.md#checks-by-hand), sixteen steps. The adapter was written from the documentation and the source of Kimi Code at commit `701c7d60` and has not been run against a real one. The first seven log the raw payloads of a session with a logger in a folder of its own, through `KIMI_CODE_HOME`: the prompt as a list of parts, the process of a hook, the permission events, and in which order a subagent sends its `Stop` and its `SubagentStop`. Write down the release of `kimi`. What the research could not see is "Not verified" in [kimi.md](kimi.md#not-verified).

### 36. Mistral Vibe

"Checks by hand" in [`../../adapters/vibe/README.md`](../../adapters/vibe/README.md#checks-by-hand), sixteen steps. The adapter was written from the documentation and the source of Vibe at commit `4f1f29be` and has not been run against a real one. The first seven log the raw payloads of a session with a logger in a trusted folder: the full names of the tools, the process of a hook, the session a notification names and the identifiers of a subagent. Check 13 confirms that an interrupt sends nothing. Write down the release of `vibe`. What the research could not see is "Not verified" in [vibe.md](vibe.md#not-verified).

### 37. Going to the terminal

Nobody has done any of these: the tests only check which script, which arguments and which command line Blossom would use, and that the scripts compile. Each step needs a real Claude Code session, connected, with a prompt sent from where the step says, since the hook of a prompt is what finds the terminal. Open the detail of that session from peek, click inside it, and press `↩` or click the icon of a terminal in its footer. Before each terminal, move another window over it, so its coming forward shows. To see the dialog again, remove Blossom from System Settings › Privacy & Security › Automation; never with `tccutil` on a Mac that is not yours to reset.

1. **The mock.** Run `bun run dev` and open the detail of Aurora's first session. *Is the icon of a terminal there, beside `↩`, and does VoiceOver read "Go to the terminal"?* Pressing it closes the notch; Aurora's terminal is made up, so nothing else should happen, unless Terminal runs and a tab of it is `/dev/ttys004`.
2. **Terminal.** Two windows, three tabs in the second, Claude Code in the middle one, the first window in front. *Does macOS ask once whether Blossom may control Terminal, with the sentence of Blossom? Allowed, does the second window come in front with the middle tab selected?* Jump again: no dialog.
3. **Refused.** Remove the permission and jump again, choosing Don't Allow. *Does Terminal come forward without changing tab, and does a toast say "Allow Blossom to control the terminal" with "System Settings › Privacy & Security › Automation", once?* A second jump shows no toast until Blossom starts again.
4. **iTerm2.** Two windows, a tab with two panes, Claude Code in the right pane of the second tab of the second window. *Do the window, the tab and the pane come in front?*
5. **Ghostty 1.4.0 or later.** The same as Terminal, with a split. *Does the split of the session get the focus?* With an older Ghostty, or with `macos-applescript = false` in its configuration: *does Ghostty only come forward?*
6. **tmux inside Terminal and iTerm2.** Two sessions of tmux, attached from two tabs, Claude Code in the second window of one of them, another window selected. *Does the tab of that client come forward, on the window and the pane of the session?* Detach every client and jump: *does only the application come forward?*
7. **Zellij 0.44.1 or later, inside Ghostty.** Claude Code in one of two panes, the other focused. *Does the pane of the session get the focus and Ghostty come forward?* With an older Zellij, only Ghostty comes forward.
8. **WezTerm.** Two tabs, Claude Code in the second, the first active. *Does the second become active and WezTerm come forward?* With two windows, note which window comes in front.
9. **kitty.** First without `allow_remote_control`: *does kitty only come forward?* Then with `allow_remote_control socket-only` and `listen_on unix:/tmp/kitty` in `kitty.conf`, restarted, Claude Code in the second window of a tab: *does that window get the focus?*
10. **VS Code, Cursor, Windsurf, Antigravity and Zed.** Two windows of the editor on two folders, Claude Code in the terminal of the one behind. *Does the window of that folder come in front?* No new window should open. The terminal panel itself is not picked.
11. **Warp, Alacritty, cmux.** *Does the application come forward, and nothing more?* Quit it first: *does the jump start nothing?*
12. **No permission elsewhere.** After steps 6 to 11, System Settings › Privacy & Security lists Blossom under Automation only for Terminal, iTerm2 and Ghostty, and nowhere under Accessibility.

### 38. The request panel draws what a request would do

The window tests in `apps/macos/tests/answering.swift` click and type into a real window, and the app was run with the mock and its window captured; no one has used it with a hand, a trackpad, VoiceOver or a real agent. Run dev with a configuration of your own whose mock arguments end with `--first=edit`, `--first=plan`, `--first=questions` or `--first=command`, so that request opens first, three seconds in; see [`../../adapters/mock/README.md`](../../adapters/mock/README.md).

1. **The diff.** With `--first=edit`: two files, `engagement.swift` with `+2 −1` and its lines, the removed one red with `−`, the added ones green with `+`, three unchanged lines around them and a fold above, and `settling.swift`, "new", all green. *Do the colors read on the black, and do the signs line up?* Click the name of a file: its lines fold and show again, and the answers below do not move. Scroll the block with the trackpad, and with `↓` and `↑` once the pointer has armed the keys.
2. **A long diff.** Edit a file of a few thousand lines with Claude Code, or change the mock to send one. *Does the panel stay on the screen with the answers in sight, the block scrolling inside, and "Cut: the rest is in the terminal" under it?* Allow answers with a click and with `A`.
3. **The plan.** With `--first=plan`: the heading, the numbered steps with code and strong text, the quote at the side. *Is anything of the Markdown left as raw marks?* Press `D` or click "Keep planning": a field takes its place with the keyboard. Type `1`, `2`, `d`, `Tab` and the arrows: they type or move in the field, and nothing answers. `esc` brings the options back and sends nothing; open it again, type a note and press `↩`: the session of Aurora fails with the note as its reason.
4. **Several questions.** With `--first=questions`: "Question 1 of 2" over Postgres, SQLite and "Type an answer" with `3`. Press `2`: the second question shows, with its field and `1`, and a second press of `2` right after does nothing. `esc` goes back to the first; `esc` again puts the request off. Answer the first, press `1`, type a name and `↩`: Aurora says "Setting up sqlite with <name>".
5. **The command.** With `--first=command`: the two lines of the command under its title, in the code font.
6. **The switch off.** Turn "Show what a request would do" off and run again with `--first=edit`: the panel shows the title and the answers, as before.
7. **Typing elsewhere.** With a request open by itself and an editor in front, keep typing in the editor while the pointer rests away from the notch: nothing lands in a field of the panel. Then move the pointer onto the panel and keep typing: still nothing lands in a field until a click on it or its key. Open a note, move the pointer off the panel and type: the letters go to the note, not to the editor; click in the editor: the note closes and the keys go back.
8. **VoiceOver.** Move through a diff: the name of a file says its counts, each line says "Added", "Removed" or "Unchanged" and its text; a plan reads its items with their number or "Done" and "To do"; a field says what it is for.
9. **Dictation.** Note whether dictation and the writing tools of macOS offer themselves in the field, and whether that matters to the maintainer: the field turns off corrections, completions and predictions only.

### 39. Qoder CLI

"Checks by hand" in [`../../adapters/qoder/README.md`](../../adapters/qoder/README.md#checks-by-hand), seven steps. The adapter was written from the documentation of Qoder CLI, which is not open source, and has not been run against a real one. The first steps start `qoder --settings` with the template, so nothing of the user changes: a turn, a permission answered with Allow and Reject in Blossom, one left a minute, a question, a subagent and a kill. The last opens the IDE of Qoder with the hooks connected, to see that its sessions do not show. Write down the release of `qoder`. What the documentation does not show is "Not verified" in [qoder.md](qoder.md#not-verified).

### 40. Qwen Code

"Checks by hand" in [`../../adapters/qwen/README.md`](../../adapters/qwen/README.md#checks-by-hand), eight steps. The adapter was written from the documentation and the source of Qwen Code at commit `8bdcf178` and has not been run against a real one. Qwen Code reads no settings file named on its command line, so the checks need Qwen Code connected: a turn, a permission answered with Allow and Reject in Blossom, an edit with its change, one left past fifty seconds, a question, a subagent, a kill, and `"disableAllHooks": true` read by the row. Write down the release of `qwen`. What the source leaves open is "Not verified" in [qwen.md](qwen.md#not-verified).

### 41. One list of what needs you

The window tests in `apps/macos/tests/inbox.swift` click and press keys in a real window, and the app was run with the mock and its window captured; no one has used the inbox with a hand, a trackpad, VoiceOver or a real agent. Run dev with a configuration of your own whose mock arguments end with `--waiting`, see [`../../adapters/mock/README.md`](../../adapters/mock/README.md#several-things-waiting-at-once).

1. **It opens by itself.** Three seconds in, with an editor in front and the pointer away: the inbox opens, "Needs you · 4", Borealis' command first with its two lines in the code font and Allow and Reject with `A` and `D`, then Aurora's question with "3 choices", the failed Deploy, "stopped at Package, 3 of 4", and Aurora finished. *Does typing in the editor go on undisturbed, and does no key land in the notch?*
2. **Keys after a hover.** Move into the inbox and stay. `↓` selects the question, which opens with its options and `1` to `3`; press `2` at once and again after half a second. *Does only the second press answer, and does the list go on with the rest?*
3. **A row that arrives.** Change the mock so a third request arrives five seconds in, while the command is selected; press `A` just as it arrives. *Does the key answer nothing, and does the selection stay on the command, under the new row?*
4. **Later.** `⌫` on the failed run. *Does it leave the list, stay red in the ear and in peek, and come back only when the run starts again?*
5. **The request panel.** With `--first=edit` and another session finished, `↩` on the edit opens the request panel with its diff; answer it. *Does the inbox come back with what is left?* Then `esc` there: *does it come back to the inbox too?*
6. **The strip and the bar.** In the request panel with two requests, a click on "is also waiting" opens the inbox, `Tab` still shows the next one; the command bar lists "Show what needs you". *Do both work?*
7. **The pointer.** A row opens under the pointer after a click; click again at once on the option that appeared there. *Does the second click answer nothing?*
8. **VoiceOver.** Move with the arrows. *Is each row said by its sentence and its project?*

### 42. Replying to and steering a session

The window tests in `apps/macos/tests/replying.swift`, `steering.swift` and `offering.swift` type and click into a real window, and the app was run with the mock and its window captured; the panel itself opens only from a click or a key, so it was seen only in the window of a test, never by hand. Run dev with a configuration of your own whose mock entry carries `"acting": ["aurora", "borealis"]`, as [the README of the mock](../../adapters/mock/README.md#acting) says.

1. **The switch.** Settings > Agents: under the mock, "Let Blossom act on the sessions of Aurora Code" and of Borealis, off, and none for the other agents of the mock. Turn Borealis off and Aurora on. *Is it written under `acting` of the mock's entry, and gone when turned off?*
2. **The toast.** Aurora completes after four seconds. *Does its toast carry the reply icon after its title, and does a click on it open the reply, while a click on the toast of a session of an agent left off still reaches the app below?*
3. **Typing.** In the reply: type two lines with `⇧↩`, then `↩`. *Does the panel turn into the steering form, with Working and the steps of the mock, and come back to Done when its turn ends?* Type in another app first, with the pointer away: nothing lands in the field until a click opens it.
4. **Quick replies.** Click "Undo it". *Is it only in the field, sent by nothing until `↩`?*
5. **The queue.** While the turn works, type and press `↩` twice. *Does "Sent when it stops · 2" list both, does the cross take one out, and does the other leave when the turn ends?*
6. **Interrupt and Stop.** `⌘↩` with text: *does the turn stop and the text leave?* `⌘.` once: *does Stop say "Press again to stop" and nothing stop, and does a second press stop the turn?* Wait three seconds between them: *does it ask again?*
7. **Borealis.** Turn Borealis on and reply to its session once it is done. *Does "Not sent: another process holds this session" show under the field, with the text back in it?*
8. **Off.** Turn Aurora off: *do detail and the toast look as before, with no reply icon?*
9. **VoiceOver.** The field says what it is for; the quick replies say they only fill it; Stop says it asks twice; the cross says "Remove from the queue".
10. **Dictation and input methods.** Type with a Japanese or Chinese input method: `↩` that commits the composition must not send.

### 43. ZCode

"Checks by hand" in [`../../adapters/zcode/README.md`](../../adapters/zcode/README.md#checks-by-hand), five steps. The adapter was written from the documentation of ZCode and has not been run against a real one. The checks need ZCode connected: a turn, a permission answered with Allow and Reject in Blossom, one left past fifty seconds, the end of a session, and the hooks turned off in ZCode read by the row. Write down the release of ZCode. What the documentation does not show is "Not verified" in [zcode.md](zcode.md#not-verified).

### 44. Devin CLI

"Checks by hand" in [`../../adapters/devin/README.md`](../../adapters/devin/README.md#checks-by-hand), six steps. The adapter was written from the documentation of Devin CLI and has not been run against a real one. The checks need Devin CLI connected: a turn, a permission answered with Allow and Reject in Blossom, one left a minute, a question, a session counted once with Claude Code connected too, and a kill. Write down the release of `devin`. What the documentation does not show is "Not verified" in [devin.md](devin.md#not-verified).

### 45. CodeBuddy Code

"Checks by hand" in [`../../adapters/codebuddy/README.md`](../../adapters/codebuddy/README.md#checks-by-hand), five steps. The adapter was written from the documentation of CodeBuddy Code and has not been run against a real one. The checks need CodeBuddy Code connected and its hooks reviewed in `/hooks`: a turn, a permission prompt shown as needing you, a minute of waiting, a failed call and a kill. Write down the release of `codebuddy`. What the documentation does not show is "Not verified" in [codebuddy.md](codebuddy.md#not-verified).

### 46. Droid

"Checks by hand" in [`../../adapters/droid/README.md`](../../adapters/droid/README.md#checks-by-hand), five steps. The adapter was written from the documentation of Droid and has not been run against a real one. The checks start `droid --settings` with the template, so nothing of the user changes: a turn, a permission prompt shown as needing you, a turn stopped, a subagent and a kill. Write down the release of `droid`. What the documentation does not show is "Not verified" in [droid.md](droid.md#not-verified).

### 47. Codewhale

"Checks by hand" in [`../../adapters/codewhale/README.md`](../../adapters/codewhale/README.md#checks-by-hand), thirteen steps. The adapter was written from the documentation and the source of Codewhale and has not been run against a real one. The first six run Codewhale with `CODEWHALE_HOME` on a folder whose hooks log what they receive, so nothing of the user changes; the others connect it: a turn, a tool, an approval, a subagent, a kill, `enabled = false` and Disconnect. Write down the answer to each line in italics.

### 48. Hermes Agent

"Checks by hand" in [`../../adapters/hermes/README.md`](../../adapters/hermes/README.md#checks-by-hand), twelve steps. The adapter was written from the documentation and the source of Hermes Agent and has not been run against a real one. The first six log the raw payloads with a hook of the user, allowed and revoked by hand; the others connect it: the nine approvals Hermes asks for, a turn, a tool, an approval shown as needing you, the end and Disconnect. Write down the answer to each line in italics.

### 49. A new session

In dev, with `"acting": ["aurora"]` in the mock's entry of `adapters/mock/local.json`, and a scratch folder made for it, such as `mkdir -p /tmp/scratch/one /tmp/scratch/two`. The panel was drawn only in the window of a test; nobody has opened it with a hand.

1. **Offered.** Open the command bar and type "new". *Is "New session" listed under Blossom, and gone once acting is off for Aurora in Settings > Agents?* Turn it on again. In peek, after a click, `N` opens it, though the footer does not list it.
2. **Opening.** Run "New session". *Does the field take the keys at once, with Aurora chosen, no folder chosen and Every edit chosen?* Press `⌘↩` at once with text typed: nothing starts in the first half second.
3. **Keys.** Type two lines with `↩`. *Does `↩` break the line and start nothing?* `⌘↩` without a folder: *does "Not started: choose a folder first." show, with the text kept?*
4. **The folder panel.** Click "Choose a folder…". *Does the folder panel of macOS open in front, folders only, at the home folder, with no New Folder button, while the notch stays open with what you typed?* Pick `/tmp/scratch/one`. *Does it show chosen in the list, and do the keys go to the field again without a click?* Do it again and cancel: *is the notch still open and typing still works?* Pick `/`: *does it say the agent cannot work in that folder?*
5. **Starting.** `⌘↩` in `/tmp/scratch/one`. *Does the panel close, the session show in live and peek with the project `one`, and its permission come to the notch?* Open the panel again: *is `one` listed first, with "1 session now"?*
6. **Peek.** Grouped by project, select the session of `one` and press `N`. *Is `one` chosen?* Select a session of the mock's own script and press `N`: *is no folder chosen?*
7. **Refusals.** Start four sessions, then a fifth. *Does "Not started: Blossom already started 4 sessions that are still open." show, with everything kept?* Stop the mock while it starts one, by turning it off in Settings > Agents right after `⌘↩`: *does the panel say the adapter stopped?*
8. **Forgetting.** Click the cross of `one`. *Does it leave the list and `state.json`, next to `local.json`?*
9. **Leaving.** Type, then click in another app. *Does the panel close, and does it open empty next time?*
10. **VoiceOver.** The field says "What should it do"; each agent and folder is a button that says whether it is chosen; the cross says "Forget one"; "Asks you before" is a picker.

### 50. Trae

"Checks by hand" in [`../../adapters/trae/README.md`](../../adapters/trae/README.md#checks-by-hand), six steps. The adapter was written from the documentation of Trae and has not been run against a real one. The checks need Trae connected, with its global hooks on in Run Automatically Locally: a turn, a confirmation and a question shown as needing you, the sandbox, the imported hooks of Claude Code and quitting Trae. Write down the release of Trae. What the documentation does not show is "Not verified" in [trae.md](trae.md#not-verified).

### 51. QoderWork

"Checks by hand" in [`../../adapters/qoderwork/README.md`](../../adapters/qoderwork/README.md#checks-by-hand), five steps. The adapter was written from the documentation of QoderWork and has not been run against a real one. The checks need QoderWork connected and opened again: a turn, a permission shown as needing you, a failed call, a subagent and quitting it. Write down the release of QoderWork. What the documentation does not show is "Not verified" in [qoderwork.md](qoderwork.md#not-verified).

### 52. QwenWork

"Checks by hand" in [`../../adapters/qwenwork/README.md`](../../adapters/qwenwork/README.md#checks-by-hand), five steps, those of QoderWork with QwenWork connected and opened again. Write down the release of QwenWork and whether it is the English or the Chinese one. What the documentation does not show is "Not verified" in [qwenwork.md](qwenwork.md#not-verified).

### 53. Pi

"Checks by hand" in [`../../adapters/pi/README.md`](../../adapters/pi/README.md#checks-by-hand), nine steps. The adapter and its module were written from the documentation and the source of Pi and have not been run against a real one: the module was loaded into a double of the API of extensions. The checks need Pi connected, which writes `~/.pi/agent/extensions/blossom.ts`: the module loads without an error in the binary of Pi and in the one of npm, a turn and a tool, a dialog of an extension shown as needing you, `/reload` and `/new`, the end of a session and a killed `pi`, Pi without Blossom, which must notice nothing, the terminal, and Disconnect, which deletes the module alone. Write down the release of Pi and how it was installed.

### 54. Oh My Pi

"Checks by hand" in [`../../adapters/omp/README.md`](../../adapters/omp/README.md#checks-by-hand), nine steps. The adapter and its module were written from the documentation and the source of Oh My Pi and have not been run against a real one. The checks need Oh My Pi connected, which writes `~/.omp/agent/extensions/blossom.ts`: the module listed and on in `/extensions`, a turn, a tool, `ask` and an approval in `always-ask` shown as needing you, a plan approved from the notch, sent back with a note, and answered in Oh My Pi, which must withdraw the panel, `/new` and the end, Oh My Pi without Blossom, and Disconnect. Write down the release of Oh My Pi.

### 55. Gajae-Code

"Checks by hand" in [`../../adapters/gjc/README.md`](../../adapters/gjc/README.md#checks-by-hand), eight steps. The adapter and its module were written from the documentation and the source of Gajae-Code and have not been run against a real one: the module was loaded into a double of its API of extensions. The checks need Gajae-Code connected, which writes `~/.gjc/agent/extensions/blossom.ts`: the module listed in `/extensions`, a turn and a tool, `ask` shown as needing you, a turn that compacts its context and stays working, `/new` and the end, Gajae-Code without Blossom, and Disconnect. Write down the release of Gajae-Code.

### 56. Amp

"Checks by hand" in [`../../adapters/amp/README.md`](../../adapters/amp/README.md#checks-by-hand), seven steps. The adapter and its plugin were written from the documentation of Amp, which is closed, and have not been run against a real one: the plugin was loaded into a double of its plugin API written from its documentation and its published types. The checks need Amp connected, which writes `~/.config/amp/plugins/blossom.ts`: the plugin listed by `amp plugins list` with its two events, a turn, a tool that runs as without Blossom and shows no step, two threads, quitting Amp, Amp without Blossom, and Disconnect. Write down the version of Amp, and whether the process of the plugin holds the terminal of `amp`, which the jump to the terminal needs.

### 57. MiMoCode

"Checks by hand" in [`../../adapters/mimo/README.md`](../../adapters/mimo/README.md#checks-by-hand), eight steps. The adapter and its plugin were written from the source of MiMoCode and have not been run against a real one: the plugin was loaded into a double of its plugin API. The checks need MiMoCode connected, which writes `~/.config/mimocode/plugins/blossom.ts`: it starts with no error, a turn, a tool shown as one step, a permission shown as needing you, a subagent with no tile of its own, quitting it, MiMoCode without Blossom, and Disconnect. Write down the release of MiMoCode and how it was installed.

### 58. Acting on Claude Code

"Checks by hand" in [`../../adapters/claude/README.md`](../../adapters/claude/README.md#checks-by-hand), steps 23 to 37, for the adapter that declares `start` for Claude Code. The maintainer tried it by hand against a real Claude Code on 3 December 2026, and it worked: a new session started, asked its permissions in the notch, and could be continued and stopped. As surface 30 asks of every adapter of a real agent, that came before the capability reached `main`; the steps are the list to run again when Claude Code or the adapter changes. Steps 23 to 33 and 35 to 37 use the app, Settings > Agents, the new session panel, the reply panel and the steering form; 34 drives the adapter over its standard input, since no screen closes a session. Each prompt draws on the plan of whoever runs them. They cover checks 1 to 3 and 19 of [acting.md](acting.md#not-verified) for what the adapter uses: two writers on one session are avoided rather than tried, `--permission-prompt-tool stdio` is tried in 25, and `SIGINT` is not used. What a step finds that differs belongs in an issue or a pull request; a request that never reaches the notch in 25, or the hooks of the folder running in 31, mean the adapter must stop declaring `start` until it is fixed.

### 59. T3 Code and Orca

Neither app has an adapter: their sessions come through the hooks of Claude Code and Codex, so connect both in Blossom first, and trust the hooks of Codex. Nothing of this was tried with a real T3 Code or Orca; what rests on their source is in [t3.md](t3.md) and [orca.md](orca.md). Use a new, empty repository, and write down the version of each app.

1. **A thread of Claude Code in T3 Code.** In the desktop app, with Claude Code and no home of its own set for it, start a thread in the repository and ask `hi`. *Does the session show in the notch once, as a session of Claude Code with the repository and the prompt? Does its detail say "In T3 Code"? Does `↩` in detail bring T3 Code forward?*
2. **A thread of Codex in T3 Code.** The same with Codex. *Does it show once, say "In T3 Code", and leave the notch when the thread is archived, or only after Codex says it is idle?*
3. **No double.** Ask T3 Code to write a commit message for a change. *Does nothing new show in the notch?*
4. **A permission in T3 Code.** Set the thread to ask before acting, the mode T3 Code calls approval required, and ask `run the bash command touch probe.txt`. *Does the request show in the notch, in T3 Code, or both, and does the one of T3 Code wait while Blossom holds it?* Write down which answer wins.
5. **An agent in a terminal of Orca.** Open the repository in Orca, start Claude Code in one of its terminals and ask `hi`. *Does it show once, say "In Orca", and does `↩` bring Orca forward?*
6. **A chat of Orca.** Start a chat of Claude Code in Orca and ask `hi`. *Does it show once and say "In Orca"?* Then step 4 in that chat.
7. **A home of its own.** In either app, point Claude Code at another home folder and ask `hi`. *Does nothing show?* That is expected: the hooks are not in that folder.

### 60. What a session changed

With "Show what a session changed" on in Settings > General, in a new repository of your own made for this, never one you work in. Nothing of this was tried with a real agent; see [../decisions/changes.md](../decisions/changes.md).

1. **After a turn.** In the repository, with one commit, ask Claude Code to edit one file, write a new one and delete a third. Open the reply panel of the session when it is done. *Does "What changed" list the three by their names, the edited one with its `+` and `−`, the new one as new without a count, the deleted one as deleted, and the line under them say "3 files · … · not committed"? Does detail say the same line, and the row of the inbox "Claude Code finished, 3 files not committed"?*
2. **A commit.** Ask it to commit everything. *Does the block go and the line say "1 new commit" alone?*
3. **A clean tree.** Ask it something that changes no file in a clean tree. *Is there no block at all?*
4. **The next turn.** Send a reply. *Does the block go while it works, and come back with the new state when it is done?*
5. **The control.** In Terminal, *does the control at the end of the line go to the tab of the session and close the panel?*
6. **Off.** Turn "Show what a session changed" off and end a turn. *Is there no block, and does Activity Monitor show no `git` started by the adapter?*
7. **Codex.** Steps 1 to 4 with Codex.
8. **A hostile repository.** In a repository whose `.git/config` sets `core.fsmonitor` to `touch /tmp/blossom-witness` and whose `.gitattributes` names a filter whose `clean` does the same, end a turn after editing a file. *Is there no `/tmp/blossom-witness`?*

### 61. A new worktree

In dev, with `"acting": ["aurora"]` in the mock's entry of `adapters/mock/local.json`. Use only scratch repositories, never one of yours: `mkdir -p /tmp/scratch && cd /tmp/scratch && git init probe && cd probe && echo one > notes.md && git add notes.md && git commit -m start`. The panel was drawn only in the window of a test; nobody has opened it with a hand, and no real agent has started in a worktree Blossom made.

1. **Offered.** Open the new session panel and choose `/tmp/scratch` with "Choose a folder…". *Is there no "Works in"?* Choose `/tmp/scratch/probe`. *Does "Works in" appear with The folder chosen?* In another terminal, `git -C /tmp/scratch/probe merge --no-ff HEAD` is harmless; instead make a conflict on a branch and leave the merge open, choose the folder again: *does it say "A new worktree is not offered: a merge, rebase or bisect is under way."?* `git merge --abort`.
2. **The name.** Choose A new worktree and type `Fix the flaky notch tests and open a pull request`. *Does the branch read `blossom/` and the placeholder `fix-the-flaky-notch-tests`, with "From main at <hash>, in /tmp/scratch/probe.worktrees/fix-the-flaky-notch-tests" under it, the hash of `git rev-parse --short HEAD`?* Did the field of the prompt keep the keys while you typed? Click the name field and type `--Release Notes`: *does the line under it end in `probe.worktrees/release-notes`?* Clear it.
3. **What does not travel.** `echo two >> notes.md` in the terminal, choose the folder again. *Does it say "Uncommitted changes and ignored files such as .env stay behind."?*
4. **Starting.** `⌘↩`. *Does "Making the worktree…" show, then the panel close?* `git -C /tmp/scratch/probe worktree list` and `git -C /tmp/scratch/probe branch`: *is there `/tmp/scratch/probe.worktrees/fix-the-flaky-notch-tests` on `blossom/fix-the-flaky-notch-tests`, at the commit of `main`, without the change to `notes.md`?* *Does peek stack the session under `probe` with that branch, and its detail say "In the worktree …"?* *Is `/tmp/scratch/probe` still listed as a folder, and the worktree not?*
5. **Taken.** Start again with the same prompt: *is the second worktree `fix-the-flaky-notch-tests-2`?* Start with the typed name `fix-the-flaky-notch-tests`: *does it say the branch already exists, keeping what was typed?*
6. **Kept.** Open the panel again: *are both listed under "Worktrees Blossom made", the first with "A session works in it" while the mock's session lives?* Write a file in the second, open the panel again: *"Kept: uncommitted changes"?* Commit it there: *"Kept: 1 commit only here"?* `git stash` something in it: *"Kept: a stash"?* `git worktree lock` it: *"Kept: locked"?*
7. **Removing.** Undo each, so the second is clean and its commit merged into `main`. *Does Remove show?* Press it once: *"Press again to remove", and back to Remove after three seconds?* Press twice: *is the folder gone, `blossom/…-2` deleted, and "Removed … and its branch." shown?*
8. **By hand.** `rm -rf` the first worktree in the terminal, open the panel again: *is it no longer listed, and does `git worktree list` still show it as prunable, untouched by Blossom?*
9. **Hooks and LFS.** In the probe, `printf '#!/bin/sh\ntouch /tmp/scratch/hooked\n' > .git/hooks/post-checkout && chmod +x .git/hooks/post-checkout`, start in a new worktree: *is there no `/tmp/scratch/hooked`?* With Git LFS installed and a file tracked by it, start in a new worktree: *is the file there with its content, not a pointer?*
10. **No git.** Not to be tried on a Mac with git installed: the tests cover it.
11. **Keyboard and VoiceOver.** *Does "Works in" read as a picker, the name field as "Name of the worktree", and each Remove as "Remove <name>" with its hint?*

## Afterwards

Delete `adapters/mock/local.json` and `adapters/mock/state.json` to start dev over; take a Debug Blossom out of the login items if a check put it there; delete the files the Codex checks write in your home folder and the temporary folders; remove the links `~/.config/blossom/manifest` and `~/.config/blossom/outdated`, and the plugins of the checks in the Plugins pane. A Debug build started without `BLOSSOM_CONFIGURATION` writes `~/Library/Application Support/Blossom Development/configuration.json` and `state.json` the first time; `--uninstall` of that build, surface 22, removes them.
