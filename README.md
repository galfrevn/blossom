<picture>
  <source media="(prefers-color-scheme: dark)" srcset="documentation/media/dark/banner.png">
  <img src="documentation/media/banner.png" width="880" alt="Blossom, a notch app for developers">
</picture>

Blossom turns the MacBook notch into a control center for your coding agents, your CI pipelines and your own plugins. Open source, MIT.

<img src="documentation/media/hero.gif" width="880" alt="The notch of a MacBook running Blossom: an agent works in the ear, a toast says it is done, then a panel asks which database to use, with three options and a second request waiting">

**Status: pre-release.** The installation below works from the first release on; until it is published, build it from source. Much of it was not tried by hand, and the [roadmap](documentation/roadmap/README.md) says what. Every image here comes from the mock adapter of this repository: the animations are recorded from the running app, and the stills are its own views drawn off screen.

## What it does

### Your agents, and what they ask

The agents that run sit as tiles next to the notch, with a badge for the most urgent state, and a toast says when a session is done, fails or needs you. A permission request or a question opens its panel without taking the keyboard: answer with a click, or with a key once the pointer has been there. A request can show what it would do: the diff of each file it changes, the command it would run or the plan to approve; the guide of each adapter says what it sends. When two or more things need you, one list opens instead: the requests and questions, the sessions that wait or failed, and the runs that failed, what needs you first.

Peek lists the sessions under the pointer, grouped by agent or by project, and beside Claude Code and Codex how much of the usage limits of their plan they used, Claude Code's only once you turn that on. Detail shows the steps of a turn and what the agent prints, and takes you to the terminal the session runs in: its tab in Terminal, iTerm2 or Ghostty, its pane in tmux, Zellij, WezTerm or kitty, or the window of its folder in an editor. The limits and the jump to the terminal were not tried with the real tools.

<img src="documentation/media/request.png" width="400" alt="A permission request in the notch: Borealis asks to run the test suite, with Allow and Reject, and a second agent waiting"> <img src="documentation/media/detail.png" width="400" alt="The detail of a session in the notch: its title, its context, four steps with their times and the last lines it printed">

### Pipelines

Runs of GitHub Actions appear next to the agents, with their jobs as stages. Live shows the stage that runs, and a toast says whether the run passed or where it stopped.

<img src="documentation/media/pipeline.gif" width="800" alt="A pipeline in the notch: the stage moves from Build to Deploy, a toast says the run is done, and a second run fails at Package">

### Plugins

A plugin is a WebAssembly module in a sandbox. It adds an indicator at the foot of peek, commands to the command bar and a panel of its own, and once you turn on its alerts it can say something in a toast at a time it sets: focus counts down pomodoros, and breaks reminds you to stand up or rest your eyes. It reaches the network or your files only once you turn that on in settings.

<img src="documentation/media/peek.png" width="400" alt="Peek in the notch: two agents and their sessions, and the indicator of the Releases plugin under them"> <picture><source media="(prefers-color-scheme: dark)" srcset="documentation/media/dark/plugins.png"><img src="documentation/media/plugins.png" width="400" alt="The Plugins pane of settings: Releases and Status with the hosts they may reach, and Tally, each with its switch"></picture>

### The keyboard

A global shortcut, `⌥ Space` by default, opens a command bar that searches the requests waiting for you, the sessions, the commands of your plugins and the actions of Blossom.

<img src="documentation/media/command.png" width="400" alt="The command bar in the notch: two requests waiting, the commands of the Tally plugin and two sessions">

## Agents

Each agent connects through an adapter, a small process that speaks JSON-RPC over stdio. Blossom includes the adapters below and connects them with a click, from its introduction or from Settings > Agents; each guide also says how to run it and how to install and remove its hooks by hand.

| Agent or service | Blossom shows | Answered from the notch | State |
|---|---|---|---|
| [Claude Code](adapters/claude/README.md) | Sessions, status, steps, subagents | Permission requests and questions of one choice | Tested with headless runs, not yet in an interactive session |
| [Codex](adapters/codex/README.md) | Sessions and status | Approvals | Not run against the real tool yet |
| [Gemini CLI](adapters/gemini/README.md) | Sessions, status, and when it waits for a confirmation | Nothing: confirmations are answered in Gemini CLI | Not run against the real tool yet |
| [Cursor CLI](adapters/cursor/README.md) | Sessions, status, the tool in use, steps, subagents | Nothing: approvals and questions stay in Cursor, unseen | Not run against the real tool yet |
| [GitHub Copilot CLI](adapters/copilot/README.md) | Sessions, status, the tool in use, steps, subagents, and when it waits for a permission or a question | Nothing: permissions and questions are answered in Copilot CLI | Written from its documentation; not run against the real tool yet |
| [Antigravity CLI](adapters/antigravity/README.md) | Sessions, status, the tool in use, steps, and when it asks a question | Nothing: questions and permissions are answered in Antigravity, and its permission prompts are not seen | Written from its documentation; not run against the real tool yet |
| [Grok Build](adapters/grok/README.md) | Sessions, status, the tool in use, steps, subagents, and when it waits for a permission or a question | Nothing: permissions and questions are answered in Grok Build | Written from its source; not run against the real tool yet |
| [Kiro CLI](adapters/kiro/README.md) | Sessions, status, the tool in use, steps, subagents | Permission requests | Written from its documentation; not run against the real tool yet |
| [Kimi Code](adapters/kimi/README.md) | Sessions, status, the tool in use, steps, subagents, and when it waits for a permission or a question | Nothing: permissions and questions are answered in Kimi Code | Written from its documentation and its source; not run against the real tool yet |
| [Mistral Vibe](adapters/vibe/README.md) | Sessions, status, the tool in use, steps, subagents, and when it waits for a permission or a question | Nothing: permissions and questions are answered in Vibe | Written from its documentation and its source; not run against the real tool yet |
| [Qoder CLI](adapters/qoder/README.md) | Sessions, status, the tool in use, steps, subagents, and when it waits for a question or a plan | Permission requests | Written from its documentation; not run against the real tool yet |
| [Qwen Code](adapters/qwen/README.md) | Sessions, status, the tool in use, steps, subagents, and when it waits for a question or a plan | Permission requests | Written from its documentation and its source; not run against the real tool yet |
| [ZCode](adapters/zcode/README.md) | Sessions, status, the tool in use, steps | Permission requests | Written from its documentation; not run against the real tool yet |
| [Devin CLI](adapters/devin/README.md) | Sessions, status, the tool in use, steps, and when it waits for a question or a plan | Permission requests | Written from its documentation; not run against the real tool yet |
| [CodeBuddy Code](adapters/codebuddy/README.md) | Sessions, status, the tool in use, steps, and when it waits for a permission | Nothing: permissions are answered in CodeBuddy Code | Written from its documentation; not run against the real tool yet |
| [Droid](adapters/droid/README.md) | Sessions, status, the tool in use, steps, and when it waits for a permission or for input | Nothing: permissions are answered in Droid | Written from its documentation; not run against the real tool yet |
| [Codewhale](adapters/codewhale/README.md) | Sessions, status, the tool in use, steps, subagents, and when it waits for an approval or an answer | Nothing: approvals and questions are answered in Codewhale | Written from its documentation and its source; not run against the real tool yet |
| [Hermes Agent](adapters/hermes/README.md) | Sessions, status, the tool in use, steps, subagents, and when it waits for an approval, an answer or a password | Nothing: they are answered in Hermes | Written from its documentation and its source; not run against the real tool yet |
| [Trae](adapters/trae/README.md) | Sessions, status, the tool in use, steps, and when it waits for a confirmation, an answer, a review or the browser | Nothing: confirmations are answered in Trae | Written from its documentation; not run against the real tool yet |
| [QoderWork](adapters/qoderwork/README.md) | Sessions, status, the tool in use, steps, subagents, and when it waits for a permission | Nothing: permissions are answered in QoderWork | Written from its documentation; not run against the real tool yet |
| [QwenWork](adapters/qwenwork/README.md) | Sessions, status, the tool in use, steps, subagents, and when it waits for a permission | Nothing: permissions are answered in QwenWork | Written from its documentation; not run against the real tool yet |
| [OpenCode 2](adapters/opencode/README.md) | Sessions, status, the tool in use, steps, subagents | Permission requests and questions of one choice | Not run against the real tool yet |
| [GitHub Actions](adapters/actions/README.md) | Runs of the repositories you name, jobs as stages | Nothing: a run waiting for a review raises a request that opens GitHub | Read from real repositories, not yet followed in the notch |
| Mock | Invented agents and a pipeline, to try Blossom without one | Its own requests and questions | Ships in `adapters/mock` |

The tile of each of these tools shows its logo, to identify it. The logos are trademarks of their holders, and Blossom is not affiliated with them, as [trademarks.md](documentation/trademarks.md) explains. Any other agent needs an adapter: [the protocol](documentation/architecture/protocol.md) is the contract, `sdks/adapter` the TypeScript SDK and `adapters/mock` a complete example.

## Plugins

The repository ships [status](plugins/status/README.md), [branch](plugins/branch/README.md), [todos](plugins/todos/README.md), [usage](plugins/usage/README.md), [manifest](plugins/manifest/README.md), [releases](plugins/releases/README.md), [news](plugins/news/README.md), [outdated](plugins/outdated/README.md), [linear](plugins/linear/README.md), [reviews](plugins/reviews/README.md), [vercel](plugins/vercel/README.md), [rollouts](plugins/rollouts/README.md), [coins](plugins/coins/README.md), [weather](plugins/weather/README.md), [clocks](plugins/clocks/README.md), [countdown](plugins/countdown/README.md), [focus](plugins/focus/README.md) and [breaks](plugins/breaks/README.md), with what each asks for in [plugins/README.md](plugins/README.md), and `plugins/tally` as the sample.

To write your own, `bun run plugin <name>` starts one in `plugins/<name>` from the template, and [the guide](documentation/plugins.md) goes from that command to a module added in settings. A plugin is a Rust crate built for `wasm32-unknown-unknown`, a package in AssemblyScript, the syntax of TypeScript compiled to WebAssembly, which `bun run plugin <name> assemblyscript` starts, or one file of JavaScript, written in TypeScript or JavaScript and run by the engine Blossom brings, which `bun run plugin <name> javascript` starts.

## Install

Blossom runs on a Mac with Apple silicon and macOS 14 or later. It is signed ad hoc and not notarized, so macOS blocks its first launch: open it once, then in System Settings > Privacy & Security, under Security, click Open Anyway next to the line about Blossom and confirm. Nothing else asks again.

```sh
brew install galfrevn/blossom/blossom
```

Or download `Blossom-<version>.zip` from the [latest release](https://github.com/galfrevn/blossom/releases/latest) and move `Blossom.app` to Applications before opening it. Blossom updates itself from Settings > About. Updating, the download and removing it are in [installation.md](documentation/installation.md).

## Try it

To build it from the source, you need macOS 14 or later, Xcode 16 or later, [Bun](https://bun.sh), [rustup](https://rustup.rs) and [Homebrew](https://brew.sh).

```sh
git clone https://github.com/galfrevn/blossom.git
cd blossom
bun install && bun run bootstrap && bun run dev
```

`bootstrap` installs the pinned Rust toolchain, xcodegen, periphery, cargo-machete and the git hooks. `dev` builds everything and runs the app with the mock adapter, which plays the scene above in the notch. Other configurations of the mock, such as five agents or a pipeline, are in [contributing.md](documentation/contributing.md).

To use it with your own agents, build and open the app without a configuration:

```sh
bun run build
open apps/macos/build/Build/Products/Debug/Blossom.app
```

The first time, Blossom introduces itself from the notch. Its second step lists Claude Code, Codex, Gemini CLI, Cursor, OpenCode, Copilot CLI, Antigravity CLI, Grok Build, Kiro CLI, Kimi Code, Mistral Vibe, Qoder CLI, Qwen Code, ZCode, Devin CLI, CodeBuddy Code, Droid, Codewhale, Hermes Agent, Trae, QoderWork and QwenWork and checks the ones found on your Mac; "Continue" connects them: Blossom starts their adapters and puts their hooks in the configuration of each agent, keeping a copy of what it replaces. Nothing to edit by hand. What it writes, where, and how to undo it is in [connecting.md](documentation/decisions/connecting.md). GitHub Actions, adapters of your own and those of the catalog are added in Settings > Agents.

For development, `BLOSSOM_CONFIGURATION` names another configuration file, as `dev` does; a path that does not exist yet shows the introduction again. A build from source is a Debug build named Blossom Development, with a bundle identifier, a folder of its data and a Keychain service of its own, so it runs next to an installed Blossom; see [contributing.md](documentation/contributing.md).

To remove Blossom and everything it put on the Mac, hooks included, quit it and run `Blossom.app/Contents/MacOS/Blossom --uninstall`; see [Removing it](documentation/privacy.md#removing-it).

## More

- [Documentation](documentation/README.md): vision, architecture, decisions and design.
- [Roadmap](documentation/roadmap/README.md): what is built, what was tried by hand and what is left.
- [Changelog](documentation/changelog.md): what each release changes, and what the next one brings.
- [Contributing](documentation/contributing.md): setup, the loop, commits and pull requests.
- [Privacy](documentation/privacy.md) and [permissions](documentation/permissions.md): what Blossom reads, keeps and sends, and what it asks of macOS and plugins ask of you. No telemetry.
- [License](LICENSE): MIT. The logos of other products are trademarks of their holders; see [trademarks.md](documentation/trademarks.md). A fork takes a name and an icon of its own; see [forks.md](documentation/forks.md).
