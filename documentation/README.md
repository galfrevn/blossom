# Documentation

Everything needed to continue Blossom without asking anyone. If you are an agent starting a task, read in this order.

## Reading order

1. [`../CLAUDE.md`](../CLAUDE.md): the rules. They are not repeated here.
2. [product/vision.md](product/vision.md): what Blossom is and where it ends up.
3. [product/glossary.md](product/glossary.md): the words the code uses.
4. [architecture/overview.md](architecture/overview.md): layers, data flow and where code goes.
5. [roadmap/README.md](roadmap/README.md): what exists, what is next, and how to pick a task.
6. [contributing.md](contributing.md): how to work, alone or in parallel with other agents.

Read the rest when the task touches it.

## Map

| Document | Answers |
|---|---|
| [product/vision.md](product/vision.md) | What is Blossom, for whom, and what is the end state? |
| [product/notch.md](product/notch.md) | How does the notch behave in each mode? |
| [product/design.md](product/design.md) | Which visual and interaction rules always hold? |
| [product/glossary.md](product/glossary.md) | What does each domain word mean? |
| [design/README.md](design/README.md) | What does each surface look like, and which values does it use? |
| [architecture/overview.md](architecture/overview.md) | Which layer owns what, and how does data flow? |
| [architecture/protocol.md](architecture/protocol.md) | How does an external adapter talk to Blossom? |
| [architecture/plugins.md](architecture/plugins.md) | How does a WASM plugin talk to Blossom? |
| [plugins.md](plugins.md) | How do I write, test and install a plugin? |
| [architecture/pipeline.md](architecture/pipeline.md) | How is everything generated, built, checked and tested? |
| [technologies.md](technologies.md) | Which tools are used, why, and where are they configured? |
| [decisions/README.md](decisions/README.md) | Why is it built this way, and what was rejected? |
| [roadmap/README.md](roadmap/README.md) | What is done, what is next, and what is undecided? |
| [roadmap/checks.md](roadmap/checks.md) | What is left to check by hand, and how? |
| [roadmap/platforms.md](roadmap/platforms.md) | What would Windows and Linux take, on the same core? |
| [roadmap/limits.md](roadmap/limits.md) | How does Blossom read the usage limits of the plans of Claude Code and Codex, and at what cost? Built: Codex from its logs, Claude Code through an experimental request, off by default, never run against the real tool |
| [roadmap/copilot.md](roadmap/copilot.md) | How does GitHub Copilot CLI connect through its hooks, and what of it rests on its documentation alone? Answered: built from its hooks, never from its session files, and not yet run against a real Copilot CLI |
| [roadmap/antigravity.md](roadmap/antigravity.md) | How does Antigravity CLI connect through its hooks, and what of it rests on its documentation alone? Answered: built from its hooks, seeing its questions and not its permission prompts, and not yet run against a real Antigravity CLI |
| [roadmap/grok.md](roadmap/grok.md) | How does Grok Build connect through its hooks, and what of it rests on its source alone? Answered: built from its hooks and its source, and not yet run against a real Grok Build |
| [roadmap/kiro.md](roadmap/kiro.md) | How does Kiro CLI connect through its hooks, how are its permission prompts answered from the notch, and what of it rests on its documentation alone? Answered: built from its hooks, not yet run against a real Kiro CLI |
| [roadmap/kimi.md](roadmap/kimi.md) | How does Kimi Code connect through its hooks in TOML, and what of it rests on its documentation and its source alone? Answered: built from its hooks, observing, and not yet run against a real Kimi Code |
| [roadmap/vibe.md](roadmap/vibe.md) | How does Mistral Vibe connect through its hooks in TOML, and what of it rests on its documentation and its source alone? Answered: built from its hooks, observing, and not yet run against a real Vibe |
| [roadmap/qoder.md](roadmap/qoder.md) | How does Qoder CLI connect through hooks in the format of Claude Code, how are its permission prompts answered from the notch, and what of it rests on its documentation alone? Answered: built from its hooks, not yet run against a real Qoder CLI |
| [roadmap/qwen.md](roadmap/qwen.md) | How does Qwen Code connect through hooks in the format of Claude Code, how are its permission prompts answered from the notch, and what of it rests on its documentation and its source alone? Answered: built from its hooks, not yet run against a real Qwen Code |
| [roadmap/zcode.md](roadmap/zcode.md) | How does ZCode connect through hooks in the format of Claude Code nested under `hooks.events`, how are its permission prompts answered from the notch, and what of it rests on its documentation alone? Answered: built from its hooks, not yet run against a real ZCode |
| [roadmap/devin.md](roadmap/devin.md) | How does Devin CLI connect through hooks with a payload and an answer of their own, how are its permission prompts answered from the notch, and what of it rests on its documentation alone? Answered: built from its hooks, not yet run against a real Devin CLI |
| [roadmap/codebuddy.md](roadmap/codebuddy.md) | How does CodeBuddy Code connect through hooks in the format of Claude Code, and why are its permissions answered in it, and what of it rests on its documentation alone? Answered: built from its hooks, observing, not yet run against a real CodeBuddy Code |
| [roadmap/droid.md](roadmap/droid.md) | How does Droid connect through hooks in the format of Claude Code, which of its files takes them, and why are its permissions answered in it, and what of it rests on its documentation alone? Answered: built from its hooks, observing, not yet run against a real Droid |
| [roadmap/codewhale.md](roadmap/codewhale.md) | How does Codewhale connect through its hooks in TOML, how does the context its variables carry reach Blossom without the shell reading it, and what of it rests on its documentation and its source alone? Answered: built from its hooks, observing, not yet run against a real Codewhale |
| [roadmap/hermes.md](roadmap/hermes.md) | How does Hermes Agent connect through its shell hooks in YAML, run without a shell and allowed by the user one by one, and what of it rests on its documentation and its source alone? Answered: built from its hooks, observing, not yet run against a real Hermes Agent |
| [roadmap/trae.md](roadmap/trae.md) | How does Trae connect through hooks in the format of Claude Code, why must its hooks run outside its sandbox, why are its permissions answered in it, and what of it rests on its documentation alone? Answered: built from its hooks, observing, not yet run against a real Trae |
| [roadmap/qoderwork.md](roadmap/qoderwork.md) | How does QoderWork connect through hooks in the format of Claude Code, why is its permission request observed and not answered, and what of it rests on its documentation alone? Answered: built from its hooks, observing, not yet run against a real QoderWork |
| [roadmap/qwenwork.md](roadmap/qwenwork.md) | How does QwenWork connect through the hooks QoderWork documents too, why does it have an adapter of its own, and what of it rests on its documentation alone? Answered: built from its hooks, observing, not yet run against a real QwenWork |
| [roadmap/signin.md](roadmap/signin.md) | Can a plugin sign in to GitHub, GitLab, Linear, Sentry, Vercel or Jira instead of taking a pasted token, and does the OAuth of their MCP servers help? |
| [roadmap/acting.md](roadmap/acting.md) | Can Blossom reply to, start, queue, interrupt and stop agent sessions from the notch, and what happens to a session the terminal still holds? |
| [roadmap/remote.md](roadmap/remote.md) | Can Blossom show and answer the sessions of agents on another machine reached with SSH, without a server of its own, and what could a hostile machine do through it? |
| [roadmap/waiting.md](roadmap/waiting.md) | Can the transcript of the Cursor CLI tell that a session waits for an approval or a question? |
| [roadmap/typescript.md](roadmap/typescript.md) | Can a plugin be written in TypeScript, and what would the host have to accept? Answered: in AssemblyScript, and in JavaScript run by an engine Blossom brings. |
| [contributing.md](contributing.md) | How do I set up, work, commit and hand off? |
| [changelog.md](changelog.md) | What changed for people who use Blossom, release by release? |
| [troubleshooting.md](troubleshooting.md) | Which known pitfalls will waste my time? |
| [installation.md](installation.md) | How do I install Blossom, allow its first launch, update it and remove it? |
| [privacy.md](privacy.md) | What does Blossom read, keep and send, and to whom? |
| [permissions.md](permissions.md) | Which permissions does Blossom ask of macOS, and which can a plugin ask of me? |
| [quality.md](quality.md) | How accessible is Blossom, what does it cost at rest, and what is left to fix? |
| [licenses.md](licenses.md) | Under which license is Blossom, and what it ships? |
| [forks.md](forks.md) | What may a fork do with the name and the icon of Blossom, and what must it change? |
| [trademarks.md](trademarks.md) | Whose are the logos Blossom ships, where does each shape come from, and how does a holder ask for one to be taken out? |
| [media/README.md](media/README.md) | Where do the images of the README come from, and how are they made again? |
| [`../adapters/claude/README.md`](../adapters/claude/README.md) | How do I show Claude Code in the notch, and install or remove its hooks? |
| [`../adapters/codex/README.md`](../adapters/codex/README.md) | How do I show Codex in the notch, and install, trust or remove its hooks? |
| [`../adapters/gemini/README.md`](../adapters/gemini/README.md) | How do I show Gemini CLI in the notch, and install or remove its hooks? |
| [`../adapters/cursor/README.md`](../adapters/cursor/README.md) | How do I show the Cursor CLI in the notch, and install or remove its hooks? |
| [`../adapters/copilot/README.md`](../adapters/copilot/README.md) | How do I show GitHub Copilot CLI in the notch, and install or remove its hooks? |
| [`../adapters/antigravity/README.md`](../adapters/antigravity/README.md) | How do I show Antigravity CLI in the notch, and install or remove its hooks? |
| [`../adapters/grok/README.md`](../adapters/grok/README.md) | How do I show Grok Build in the notch, and install or remove its hooks? |
| [`../adapters/kiro/README.md`](../adapters/kiro/README.md) | How do I show Kiro CLI in the notch, answer its permission prompts, and install or remove its hooks? |
| [`../adapters/kimi/README.md`](../adapters/kimi/README.md) | How do I show Kimi Code in the notch, and install or remove its hooks? |
| [`../adapters/vibe/README.md`](../adapters/vibe/README.md) | How do I show Mistral Vibe in the notch, and install or remove its hooks? |
| [`../adapters/qoder/README.md`](../adapters/qoder/README.md) | How do I show Qoder CLI in the notch, answer its permission prompts, and install or remove its hooks? |
| [`../adapters/qwen/README.md`](../adapters/qwen/README.md) | How do I show Qwen Code in the notch, answer its permission prompts, and install or remove its hooks? |
| [`../adapters/zcode/README.md`](../adapters/zcode/README.md) | How do I show ZCode in the notch, answer its permission prompts, and install or remove its hooks? |
| [`../adapters/devin/README.md`](../adapters/devin/README.md) | How do I show Devin CLI in the notch, answer its permission prompts, and install or remove its hooks? |
| [`../adapters/codebuddy/README.md`](../adapters/codebuddy/README.md) | How do I show CodeBuddy Code in the notch, and install or remove its hooks? |
| [`../adapters/droid/README.md`](../adapters/droid/README.md) | How do I show Droid in the notch, and install or remove its hooks? |
| [`../adapters/codewhale/README.md`](../adapters/codewhale/README.md) | How do I show Codewhale in the notch, what its switch of hooks means, and install or remove its hooks? |
| [`../adapters/hermes/README.md`](../adapters/hermes/README.md) | How do I show Hermes Agent in the notch, allow its hooks, and install or remove them? |
| [`../adapters/trae/README.md`](../adapters/trae/README.md) | How do I show Trae in the notch, let its hooks reach Blossom, and install or remove them? |
| [`../adapters/qoderwork/README.md`](../adapters/qoderwork/README.md) | How do I show QoderWork in the notch, and install or remove its hooks? |
| [`../adapters/qwenwork/README.md`](../adapters/qwenwork/README.md) | How do I show QwenWork in the notch, and install or remove its hooks? |
| [`../adapters/opencode/README.md`](../adapters/opencode/README.md) | How do I show OpenCode in the notch? |
| [`../adapters/actions/README.md`](../adapters/actions/README.md) | How do I show the runs of my GitHub repositories in the notch? |

## Keeping it true

Documentation is part of the change, not a follow-up.

- **One source per fact.** Rules live in `CLAUDE.md`. Versions live in the manifest that pins them. Wire shapes live in `crates/protocol`. Link to the source instead of copying it.
- **Describe rules and patterns, not inventories.** A list of files goes stale the day after it is written.
- **Update in the same commit.** A change that alters behavior, structure, a command or a decision updates the document that describes it.
- **Record decisions when they are made.** See [decisions/README.md](decisions/README.md).
- **Mark what is undecided.** Never present a guess as a decision. Open questions belong to the maintainer and are listed in [roadmap/README.md](roadmap/README.md).
- **File names follow the repository rule**: one lowercase word, folders for context. `README.md` is the index of a folder.
