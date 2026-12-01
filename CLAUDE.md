# Blossom

Start with [`documentation/README.md`](documentation/README.md): it maps the product, the architecture, the decisions and the roadmap. This file holds the rules.

## What Blossom is

Blossom is an open source (MIT) macOS app that lives in the MacBook notch.
It is a control center for AI coding agents, CI/CD pipelines and plugins.
Anyone can bring their own agent or harness; nothing is tied to a vendor.

## Architecture

- **Layers.** `domain` → `application` → `infrastructure` and `presentation`. Dependencies point inward only.
- **Rust core** (`crates/`): `domain` (entities, value objects), `application` (state, reducer, use cases, ports), `infrastructure` (adapter host, plugin host, configuration storage), `protocol` (wire contracts), `bridge` (UniFFI facade). Nothing in the core depends on Apple frameworks.
- **Business rules live in the Rust core.** The Swift app (`apps/macos`) renders the state it receives and sends user intents back. It decides nothing.
- **Swift layers are separate targets**: `Bridge` (generated bindings and their wrapper), `Presentation` (SwiftUI views and the theme), `Platform` (AppKit: window, screen, updates) and the `Blossom` app target (entry point and composition root). An illegal import does not compile.
- **Composition roots.** One per side: `crates/bridge/src/core.rs` wires infrastructure into the application; `apps/macos/sources/application/composition.swift` wires the core, the views and the window.
- **External adapters** are separate processes that speak versioned JSON-RPC 2.0 over stdio, one message per line. Names and shapes follow the Agent Client Protocol where they overlap. The contract is `crates/protocol`; see `documentation/architecture/protocol.md`.
- **WASM plugins** run in process inside an Extism sandbox, with network and file access off until the user grants it. The contract is `crates/protocol/src/plugin`; see `documentation/architecture/plugins.md` and the guide in `documentation/plugins.md`.
- **Generated code** (`generated/`, `*.xcodeproj`) is never edited or committed. `project.yml` is the source of the Xcode project.

## Code rules

### Naming
1. **Long, descriptive, self-explanatory names. No abbreviations.** `configuration`, not `config`. `identifier`, not `id`. `request`, not `req`. `message`, not `msg`. `button`, not `btn`. `index`, not `i` (except in trivial closures). Booleans read as questions: `isExpanded`, `hasPendingRequests`, `shouldStealFocus`.
   - Exception: when a protocol or framework requires a specific name (for example `id` for Swift's `Identifiable`), satisfy it and keep everything else descriptive.
2. **File and folder names: one single word, all lowercase.** No hyphens, underscores, dots (other than the extension), or camelCase. Use folders to separate and group concepts instead of compound names.
   - Good: `notch/panel/window.swift`, `session/status.rs`, `transport/stdio.ts`.
   - Bad: `NotchPanelWindow.swift`, `session_status.rs`, `stdio-transport.ts`.
   - Types inside files keep their language conventions (`NotchPanelWindow` in Swift, `SessionStatus` in Rust); the folder path carries the context the short file name leaves out.
   - **Exceptions, only for files whose name is mandated by a tool:** `package.json`, `bun.lock`, `bunfig.toml`, `turbo.json`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Package.swift`, `project.yml`, `lefthook.yml`, `commitlint.config.ts`, `README.md`, `LICENSE`, `CLAUDE.md`, `AGENTS.md`, `SKILL.md`, `.gitignore`, `.editorconfig`, `.oxlintrc.json`, `.oxfmtrc.json`, `skills-lock.json`, `Localizable.xcstrings`, and files inside `.github/` and `.claude/` that a tool requires. Package or crate names (for example `blossom-domain`) are not file names and may use hyphens.
3. One primary type per file. If a file grows a second important type, give it its own file in the same folder.

### Clean architecture
1. Dependencies point inward only: `presentation` and `infrastructure` → `application` → `domain`. `domain` depends on nothing (no I/O, no serialization framework coupling beyond derives, no async runtime).
2. The application layer defines **ports** (traits / protocols). Infrastructure implements them. Composition happens in one place per app (the composition root).
3. The Swift app never contains business rules. It renders state from the core and sends user intents back.
4. Every boundary crossing uses explicit types; no `serde_json::Value` or `Any` leaking through layers.
5. Enforce boundaries with modules: separate Rust crates per layer, separate Swift packages or targets per layer, so an illegal import fails to compile.

### Lean and tidy code
1. **Write only what is needed now.** No speculative abstractions, no "just in case" parameters, options, protocols or generics, no layers that only forward calls. Add an abstraction when the second real use appears, not before.
2. **Delete what is not used.** Unused files, types, functions, imports, dependencies, assets, strings, feature flags and configuration are removed in the same change that makes them unused. Never comment code out; git keeps the history.
3. **No leftovers.** No debug prints, no temporary files, no placeholder code that is not part of the walking skeleton, no TODO without a linked issue number, no empty folders kept "for later".
4. **Leave every file tidier than you found it**: consistent ordering (types, then initializers, then public API, then private helpers), no duplicated logic.
5. **No comments in code.** Names, types and structure carry the meaning. If code needs a comment to be understood, rename or restructure it. Reasons that do not fit in a name go in the commit body or in `documentation/`.
6. **Dependencies are a cost.** Add a third-party dependency only when it saves substantial work and is maintained; prefer the standard library and platform frameworks. Every dependency added is justified in the commit body.
7. These rules are enforced by tooling (see Commands). A change that fails the unused-code or naming checks is not done.

### General
- Prefer clarity over cleverness. Small functions with one purpose.
- Quality bar for now is **minimal**: code must compile, format and lint cleanly. Add a few smoke tests for the core reducer; no snapshot tests yet.

## Design rules

- Every visual value (color, type, spacing, size, radius, motion) comes from `apps/macos/sources/presentation/theme/`. Views never use literal values.
- UI text uses SF Pro (the system font) with tabular numbers. Geist Mono is for code only.
- No glow and no shadows. State color lives only in badges, chips and borders.
- Agent identity color is never used for state.
- **Focus rule.** A panel that opens by itself never takes keyboard focus (`NSPanel` with `.nonactivatingPanel`). Single-letter shortcuts only work after an explicit interaction: hover, click or a global shortcut.
- Respect Reduce Motion.
- Every interactive element is reachable by keyboard and labeled for VoiceOver.
- The app ships in English only, and every user-facing string goes through the String Catalog.

## Craft

- Motion uses the springs defined in the theme and runs at ProMotion refresh rates.
- Sounds are subtle and optional: request, done and failure.
- Trackpad haptics (`NSHapticFeedbackManager`) on open and approve.
- Light and dark themes with a configurable accent.

## Commands

Everything runs through `bun run` scripts that call `turbo`. Never use npm, npx, pnpm or yarn.

| Command | What it does |
|---|---|
| `bun install && bun run bootstrap` | Installs dependencies, the pinned Rust toolchain, xcodegen, periphery, cargo-machete and the git hooks |
| `bun run generate` | UniFFI bindings, protocol JSON Schema, Xcode project |
| `bun run build` | Builds every workspace, including the xcframework and the app |
| `bun run lint` | clippy, cargo-machete, oxlint, oxfmt, knip, tsc, swift-format, periphery and the naming check |
| `bun run format` | rustfmt, oxfmt and swift-format |
| `bun run test` | Rust, Swift and adapter tests |
| `bun run dev` | Runs the app with the mock adapter |

Tooling behind `lint`:

- **Rust**: `#![deny(unused, dead_code)]` in every crate, clippy with `-D warnings`, cargo-machete for unused dependencies.
- **TypeScript**: oxlint (unused variables and imports are errors), oxfmt, knip for unused files, exports and dependencies, strict `tsc`.
- **Swift**: warnings are errors, swift-format, periphery for unused declarations.
- **Naming**: `scripts/naming.ts` fails on any file or folder name that is not one lowercase word.

## Commits

Checked by commitlint in the `commit-msg` hook.

- Conventional Commits: `type(scope): subject`. English only. Everything lowercase: type, scope, subject and body.
- Types: `feat`, `fix`, `refactor`, `perf`, `style`, `docs`, `test`, `build`, `ci`, `chore`, `revert`.
- Scopes: `macos`, `domain`, `application`, `infrastructure`, `protocol`, `bridge`, `adapter`, `plugin`, `mock`, `claude`, `actions`, `codex`, `gemini`, `cursor`, `opencode`, `theme`, `documentation`, `repo`, `ci`. Optional for repository-wide changes.
- Header of 72 characters at most, no trailing period, imperative mood (`add`, not `added`), ASCII letters only.
- **Never credit a co-author.** No `Co-Authored-By` trailer, for people or for agents.
- The body justifies every dependency the commit adds.

Valid: `feat(macos): add non-activating notch panel`, `fix(protocol): reject unknown protocol versions`.
Invalid: `Added panel.`, `feat(notch): add panel`, `feat(macos): Add Panel`.

## Skills

Project skills live in `.claude/skills/`. Install more with `bunx skills add <source> --skill <name> --agent claude-code --copy`, never globally and never with `npx`, and read the `SKILL.md` before keeping it.

| Skill | Use it when |
|---|---|
| `blossom-conventions` | Writing, reviewing or moving any code in this repository |
| `turborepo` | Changing `turbo.json`, task pipelines or caching |
| `rust-skills` | Writing or reviewing Rust |
| `macos-notch-ui` | Working on the notch window, shape or positioning |
| `macos-build` | Building the app with `xcodebuild` or fixing build errors |
| `macos-settings-ui` | Building the settings window (its Liquid Glass parts need macOS 26; Blossom supports macOS 14) |
| `macos-auto-update` | Turning the Sparkle stub into real updates |
| `macos-release` | Notarization, DMG, appcast and Homebrew release |
| `swiftui-ui-patterns` | Composing SwiftUI views and choosing state ownership |
| `macos-app-design` | Checking that behavior is native: keyboard, accessibility, menus |
| `macos-design-guidelines` | Applying Apple's Human Interface Guidelines |
| `codebase-design` | Designing a module interface or deciding where a seam goes |
| `domain-modeling` | Naming domain concepts or recording a decision. The glossary is `documentation/product/glossary.md` and decisions go in `documentation/decisions/` |
| `git-guardrails-claude-code` | Setting up a hook that blocks dangerous git commands |
| `find-skills` | Looking for a skill that covers a new need |

## Definition of done

A change is done when all of this holds:

1. `bun run format` leaves no diff.
2. `bun run lint`, `bun run build` and `bun run test` pass through turbo.
3. The unused-code checks (clippy, cargo-machete, knip, periphery) and the naming check pass.
4. It follows the lean code rules: nothing extra, nothing unused, no comments.
5. It adds no hardcoded design value outside the theme.
6. The documentation it made untrue is updated in the same change.
