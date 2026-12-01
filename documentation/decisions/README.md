# Decisions

Why Blossom is built the way it is. One decision per file, so changes made in parallel never edit the same one.

Read the decision before changing what it covers. A decision is not a suggestion: to go against one, replace it with a new decision first.

## Index

| Decision | In one line |
|---|---|
| [core.md](core.md) | Business rules live in a Rust core shared by every platform. |
| [layers.md](layers.md) | Clean architecture, with one crate or target per layer. |
| [state.md](state.md) | One state, one pure reducer, projections for rendering. |
| [modes.md](modes.md) | The core decides the mode of the notch; the app reports time and the pointer. |
| [native.md](native.md) | The macOS app is fully native and holds no business rules. |
| [bridge.md](bridge.md) | UniFFI exposes the core, with its own FFI records. |
| [adapters.md](adapters.md) | Agents connect through external processes speaking JSON-RPC, after ACP. |
| [socket.md](socket.md) | Claude Code hooks reach the adapter over a socket in the user's folder. |
| [plugins.md](plugins.md) | In-process extensions are WASM modules in an Extism sandbox. |
| [contributions.md](contributions.md) | A plugin describes an indicator, commands and a panel; Blossom draws them. |
| [contract.md](contract.md) | A plugin exports four functions and builds a panel from four kinds of block. |
| [installation.md](installation.md) | Plugins are files in one folder, off until the user turns them on. |
| [asking.md](asking.md) | The host asks a plugin only when the user does something, and cuts off one that is slow. |
| [permissions.md](permissions.md) | A plugin reaches only the hosts and the paths its manifest asks for and the user granted. |
| [listing.md](listing.md) | A plugin granted a folder can list it, one level, without following links. |
| [windows.md](windows.md) | A plugin reads a file of any size one window of 1 MiB at a time. |
| [workflows.md](workflows.md) | Plugins are built and tested apart from the product, on Linux, only when they or what they depend on change. |
| [conformance.md](conformance.md) | Every plugin passes one battery of rules, run by the harness from what the plugin says. |
| [pipelines.md](pipelines.md) | A pipeline is a session with stages. |
| [services.md](services.md) | A CI/CD service is announced in the list of agents. |
| [actions.md](actions.md) | GitHub Actions is read through the user's own `gh`, and nothing is written to GitHub. |
| [centered.md](centered.md) | Every shape that grows from the notch is centered on it. |
| [threads.md](threads.md) | The core uses threads, not an async runtime. |
| [configuration.md](configuration.md) | One JSON file lists the adapters. |
| [commands.md](commands.md) | The core adds a fixed list of folders to the path of an adapter. |
| [lifecycle.md](lifecycle.md) | The core keeps the adapters in the notch state, turns them on and off, and says why one stopped. |
| [preferences.md](preferences.md) | The core owns the preferences and writes them into that file. |
| [login.md](login.md) | Blossom opens at login only after the user says so, and only a release build reconciles. |
| [focus.md](focus.md) | The notch never takes keyboard focus by itself. |
| [keys.md](keys.md) | Keys reach the notch only while the pointer armed it or the user asked for it. |
| [quit.md](quit.md) | `⌘Q` does not quit Blossom while the notch has the keyboard. |
| [recording.md](recording.md) | The system's shortcuts are turned off while a shortcut is recorded only if that needs no permission. |
| [registration.md](registration.md) | The command shortcut is a Carbon hot key, found by the name of its key on the current layout. |
| [opening.md](opening.md) | A request opens its panel by itself; no toast comes first. |
| [questions.md](questions.md) | A question travels as the form elicitation of ACP, with one single choice. |
| [theme.md](theme.md) | Every visual value lives in the theme. |
| [priority.md](priority.md) | Needs you outranks failed, which outranks done. |
| [sessions.md](sessions.md) | Done means it is the user's turn; a subagent belongs to its session. |
| [detail.md](detail.md) | Detail shows what an adapter sends of a turn, within fixed limits, with no preference. |
| [subagents.md](subagents.md) | The number of subagents shows only while its session works. |
| [hooks.md](hooks.md) | Claude Code sends the folder, its tool calls and its subagents, and no output. |
| [surfaces.md](surfaces.md) | Everything that grows from the notch is black, in both themes. |
| [accent.md](accent.md) | The accent marks focus and selection, nothing else. |
| [density.md](density.md) | Compact density, with a floor of eleven points. |
| [launch.md](launch.md) | First launch happens in the notch, without a window. |
| [introduction.md](introduction.md) | The core introduces Blossom once, and writes the first configuration to know it did. |
| [logos.md](logos.md) | A logo is a one-color shape, sent by the adapter or named from the catalog. |
| [monorepo.md](monorepo.md) | Bun workspaces and Turborepo drive all three languages. |
| [project.md](project.md) | The Xcode project is generated and never committed. |
| [naming.md](naming.md) | File and folder names are one lowercase word. |
| [comments.md](comments.md) | Code carries no comments. |
| [lean.md](lean.md) | Write only what is needed now, and let tooling enforce it. |
| [linting.md](linting.md) | oxlint and oxfmt for TypeScript. |
| [commits.md](commits.md) | Lowercase conventional commits, no co-authors. |
| [distribution.md](distribution.md) | Homebrew cask and Sparkle, prepared but not active. |
| [signing.md](signing.md) | No Apple Developer ID: ad hoc signing, no notarization. |
| [language.md](language.md) | English only, through a String Catalog. |

## When to record one

Record a decision when all three are true:

1. It is hard to reverse.
2. A future reader would wonder why it was done this way.
3. There was a real alternative.

Choosing a variable name is not a decision. Choosing a dependency, a boundary, a protocol shape or a rule is.

## Format

Name the file after the subject, one lowercase word. Keep it short.

```markdown
# Title that states the decision

**Status:** accepted

## Context

What forced a choice.

## Decision

What was chosen.

## Consequences

What follows, good and bad. What was rejected and why.
```

Status is `accepted` or `replaced by <file>`. A decision is never deleted or rewritten to say the opposite: write the new one and mark the old one replaced. Add the new file to the index in the same change.
