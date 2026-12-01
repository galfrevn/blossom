# Build pipeline

One monorepo, three languages, one entry point. Every workspace has a `package.json` whose scripts turbo runs. The root `package.json` delegates to `turbo run <task>`, except `plugin`, which runs `scripts/plugin.ts` once to start a plugin, and `index`, which writes `plugins/index.json` and `plugins/README.md`; neither is a task of the graph.

## Workspaces

Bun workspaces are declared in the root `package.json`. A Rust crate or the Swift app is a workspace too: its `package.json` wraps `cargo` or `xcodebuild`. Workspace dependencies in those files mirror the real dependencies between crates, so turbo orders tasks and invalidates caches correctly. When a crate gains a dependency on another crate, add it in both `Cargo.toml` and `package.json`.

`scripts/` is a workspace as well. It owns `bootstrap` and the checks that span the whole repository.

## Tasks

| Task | What it does |
|---|---|
| `bootstrap` | Installs the pinned Rust toolchain, xcodegen, periphery, cargo-machete and the git hooks. |
| `generate` | Writes everything that is derived: Swift bindings, the protocol JSON Schema, the Xcode project. |
| `build` | Compiles every workspace, the xcframework and the app. |
| `lint` | Linters, format checks, unused-code checks, type checks and the naming check. |
| `format` | Rewrites files with rustfmt, oxfmt and swift-format. |
| `test` | Rust, Swift and adapter tests. |
| `dev` | Runs the app with the mock adapter. |

The task graph is in `turbo.json`. Read it before changing a script.

## From Rust to the app

```
crates/bridge ──generate──▶ generated/swift, generated/headers
              ──build─────▶ generated/core.xcframework
apps/macos    ──generate──▶ blossom.xcodeproj, generated/Info.plist
              ──build─────▶ build/Build/Products/Debug/Blossom.app
```

1. `@blossom/bridge#generate` builds the bridge crate and runs the UniFFI bindgen binary that lives in the same crate. It writes the Swift bindings and the C header with its module map.
2. `@blossom/bridge#build` compiles the static library in release mode for arm64 and x86_64, merges both with `lipo` and wraps the result and the headers in an xcframework.
3. `@blossom/macos#generate` runs XcodeGen on `project.yml`.
4. `@blossom/macos#build` runs `xcodebuild`. It depends on both previous steps.

After any change to the FFI surface of the bridge, run `bun run generate` before building the app.

## Generated files

`generated/`, `build/`, `declarations/`, `target/` and `*.xcodeproj` are ignored by git and never edited. The Xcode project and the `Info.plist` come from `project.yml`: change that file, never Xcode's project settings.

## Checks behind lint

| Language | Check | Catches |
|---|---|---|
| Rust | `#![deny(unused, dead_code)]` in every crate | unused items |
| Rust | clippy with `-D warnings` | lints as errors |
| Rust | cargo-machete | unused dependencies |
| TypeScript | oxlint | lints, unused variables and imports |
| TypeScript | oxfmt `--check` | formatting |
| TypeScript | knip | unused files, exports and dependencies |
| TypeScript | tsc, strict | types |
| Swift | warnings as errors | compiler warnings |
| Swift | swift-format `--strict` | formatting and style |
| Swift | periphery | unused declarations |
| All | `scripts/naming.ts` | names that are not one lowercase word |
| Plugins | `cargo run --package blossom-harness --bin index -- <package>` in the lint of each plugin | an entry of `plugins/index.json` that no longer says what the plugin asks for and contributes |
| All | `scripts/index.ts --check` | a table of `plugins/README.md`, or a list of folders, that `plugins/index.json` does not match |

periphery does not build. It reads the index that `@blossom/macos#test` writes while it builds for testing, in `apps/macos/build/Index.noindex/DataStore`, which is why `@blossom/macos#lint` depends on that task. Every checkout has its own `build/`, so worktrees that lint at the same time never see each other's declarations.

## Caching

Turbo caches a task by hashing the files of its workspace, its workspace dependencies and the global files listed in `turbo.json`.

- Cargo tasks declare no outputs: cargo keeps its own incremental cache in `target/`.
- The bridge caches its bindings and its xcframework.
- The Xcode build and tests are never cached. Xcode's incremental build is faster than restoring derived data.
- The repository-wide lint is never cached, because its inputs are the whole repository.

## Hooks

Lefthook installs two git hooks.

- `pre-commit` runs on staged files only: the naming check, oxfmt, oxlint, rustfmt and swift-format. It is fast on purpose; clippy and periphery run in `lint` and in CI.
- `commit-msg` runs commitlint.

Claude Code has its own hook in `.claude/settings.json`: after every file edit it formats that file and checks its name, and reports a bad name back to the agent at once.

## Continuous integration

`.github/workflows/ci.yml` runs on a macOS runner for every push to `main` and every pull request that changes more than plugins: install, bootstrap, then `turbo run generate lint build test` with the packages under `plugins/`, `@blossom/plugin` and `@blossom/template` left out. A pull request merges once it is green.

`.github/workflows/plugins.yml` runs on `ubuntu-latest` when a change touches a plugin, the SDK, the harness, the template, the crates of the plugin host or the files every build reads. It runs the lint of the repository and checks every entry of `plugins/index.json` against the plugins, then `turbo run lint build test` inside the plugin group: with `--affected` for a pull request, so a change to one plugin checks that plugin and a change to the SDK, the harness or the host checks every plugin, and the whole group for a push to `main`. It installs the pinned toolchain and cargo-machete instead of running `bootstrap`, which needs macOS. The filters, the toolchain step and the choice of the base are the only steps that exist in CI and not on a laptop. Why, and what was rejected, is in [../decisions/workflows.md](../decisions/workflows.md).
