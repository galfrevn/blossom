# The core introduces Blossom once in three steps, connects the agents the user marks, and writes the first configuration to know it did

**Status:** accepted

## Context

[launch.md](launch.md) puts first launch in the notch, in three panels: what Blossom is, which agents to turn on, and the global shortcut. The approved design draws them as "First launch" in [../design/panels.md](../design/panels.md). An earlier build showed what was configured in the second step, offered opening at login in the third and did not teach the shortcut; to see a real session the user had to start the app with a configuration file and merge hooks by hand.

The maintainer decided:

- It is shown only the first time Blossom starts without a configuration.
- It never takes the keyboard by itself. The user moves through it with the pointer, or with keys after a hover or a click, like the rest of the notch.
- It can be closed at any step, and it does not come back.
- The three steps are the ones of the design: welcome, agents and keyboard.
- **Continue on the agents step connects what is marked.** That is the click: it adds each adapter to the configuration, starts it and installs its hooks in the agent, see [connecting.md](connecting.md).
- Nothing about files is shown: no line about what is written and no confirmation.
- Opening at login is not offered here; it stays in the General pane of settings, see [login.md](login.md).
- Nothing is registered with the system while the tests run.

The rest is provisional, for the maintainer to confirm, and is listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

- **The rules are in the core.** The notch state holds the step of the introduction, or none, and which agents the user unmarked. The reducer moves the step and the marks, the snapshot carries the introduction as a form of panel, and the app draws it and sends intents.
- **A launch is the first when there is no configuration.** The configuration store says whether what it loaded is new, which for the file store means the file does not exist. A file that holds anything, also one written by hand with adapters and no preferences, is not new.
- **The first configuration is written when the notch starts.** The core saves the default preferences in the same step that starts the introduction. So the second launch finds a configuration and starts no introduction of its own, whatever happened in the first. When that write fails the settings window says "Not saved", the next change writes it, and until one does the next launch introduces Blossom again.
- **An introduction left halfway comes back at its step.** While it is shown, `state.json`, next to the configuration file, says its step, `"introduction": "agents"`, written each time the step changes, and the key leaves it when the introduction ends, finished or closed. The step is this Mac's, not a preference, so it never travels with a configuration kept in dotfiles; a configuration that holds the key from an earlier build is still read, and the key is taken out of it at the next write of the step. A launch that finds the key shows the introduction at that step, and does only what showing it does: it connects nothing, writes no hooks and adds no adapter, since that happens only when the user continues from the agents step. Coming back to the agents step, what is found is marked again, as at first, and what was connected before is listed as connected in the keyboard step. When the write of the step fails the settings window says "Not saved", like a preference.
- **Three steps:** welcome, agents and keyboard, captioned "Welcome · 1 of 3", "Agents · 2 of 3" and "Keyboard · 3 of 3". `ContinueIntroduction` goes to the next one and ends the introduction after the last. `CloseIntroduction` ends it at any step. Neither does anything unless the introduction is what the notch shows.
- **Welcome.** The mark, "Blossom lives up here", one paragraph, and "Find my agents" with the `↩` keycap, which continues.
- **Agents.** One row per agent Blossom includes an adapter for, in this order: Claude Code, Codex, Gemini CLI, Cursor, OpenCode, Copilot CLI, Antigravity CLI, Grok Build, Kiro CLI, Kimi Code, Mistral Vibe, Qoder CLI, Qwen Code, ZCode, Devin CLI, CodeBuddy Code, Droid, Codewhale, Hermes Agent, Trae, QoderWork and QwenWork. Each says "Found on this Mac", "Not installed", or "Looking on this Mac" until the core has looked, see "Finding the agents" in [connecting.md](connecting.md). A found agent is marked unless the user unmarked it; one that is not installed is drawn at half strength and cannot be marked. Marking is the intent `Mark` of the connections, and the core takes it only on this step. The strip shows the tiles of the marked agents where the ear's would be. "Continue", with the `↩` keycap, connects every marked agent, one connection task each, and moves on without waiting for them. "Bring your own agent" opens Settings on the Agents pane with the form that adds an adapter by its command.
- **Keyboard.** "Press" and the command shortcut of the preferences as large keycaps, `⌥` `Space` by default, one sentence, and a field with the accent border and a turning ring: "Waiting for you to press it". The strip shows the tiles of the agents that are connecting or connected. Pressing the global shortcut ends the introduction and opens the command bar, which is how Blossom recognizes it. "Use another shortcut" opens Settings on the Shortcuts pane and starts recording. "Skip" ends the introduction.
- **A request comes first.** The introduction is shown only while no other panel is open. A request that arrives opens its panel over it, and the introduction is back at the same step when that panel closes, answered or put off with `esc`. A request put off waits on the ear, as under any other panel: a hover or a click on the introduction does not open it again, and the ear does once the introduction ends. It is not shown while the notch hides, and comes back when it stops hiding. No peek and no context menu open over it.
- **Focus.** The panel opens by itself, always: the user does not ask for it. So it takes no key until the pointer hovers or clicks, and the app treats it as opened by itself without asking the core. A step that changes pauses answers like a request that changes: for half a second neither `↩` nor a click on the button continues, and no agent is marked. `esc` closes at any moment. VoiceOver activating a checkbox, "Find my agents", "Continue" or "Skip" is an explicit choice of that control, not a stray key, so it acts without the pointer having armed the panel; it still waits the pause of half a second after a step changes. The rule is in `mayAct(onIntroduction:)` of the model and `canBeChosen` of the panel. The panel opens without taking focus, so each step is announced to VoiceOver when it appears, its caption and a heading: "Welcome · 1 of 3. Blossom lives up here", "Agents · 2 of 3. Choose the agents Blossom connects", "Keyboard · 3 of 3. Press Option Space". The turning ring stands still under Reduce Motion.

## Consequences

- First launch never runs twice, because the file exists from the first second. A launch that quit halfway goes on where it was, which is the same introduction and not a second one.
- A fresh install reaches a notch that shows real sessions without a window and without a file edited by hand.
- Blossom writes a configuration file the first time it starts without one, also in a development run without `BLOSSOM_CONFIGURATION`. The file holds the defaults and, once the user continues from the agents step, the adapters connected.
- To see the introduction, start the app with `BLOSSOM_CONFIGURATION` naming a file that does not exist, in a folder that may be written. `bun run dev` names a file that exists and shows none.
- A user who wrote the configuration by hand before the first launch, as the adapter READMEs describe, is never introduced. The file is the user's. The Agents pane of settings connects the agents found later.
- A connection that fails, because the agent's file is left alone, shows its reason in the Agents pane and not in the introduction.
- A shortcut another app holds is not pressed into Blossom, so the waiting field waits; "Use another shortcut" and "Skip" are the ways on.
- Rejected: a flag in the configuration that says the introduction was seen. The file itself already says it, and a flag is one more thing a hand-written file can lack. The step of an introduction that has not ended is not that flag: a file without it, as a hand-written one is, means no introduction.
- Rejected: writing the configuration when the introduction ends. A user who quits at the first step would be introduced again, and "never runs twice" would depend on how the first launch ended.
- Rejected: keeping a request waiting under the introduction, as under the context menu. An agent would wait while the user reads a welcome.
- Rejected: offering opening at login in the introduction, as an earlier build did. The maintainer keeps it in the General pane only.
- Rejected: marks kept by the app. Which agents are connected on continue is a rule, so the core holds the marks.
