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

`.github/workflows/ci.yml` runs for every push to `main` and every pull request. It runs the same turbo tasks as a laptop, split into jobs so that each runs only where it must and only when the change can break it.

| Job | Runner | Runs when | What it runs |
|---|---|---|---|
| `changes` | Linux | always | Decides which jobs below start and how much they run, and fails when an affected workspace belongs to none of them. |
| `repository` | Linux | always | `@blossom/scripts#lint`: naming, oxlint, oxfmt, knip and `tsc` of the scripts, over the whole repository. |
| `typescript` | macOS | an adapter or `sdks/adapter` is affected | `lint`, `build` and `test` of `adapters/*` and `sdks/adapter`. |
| `rust` | Linux | a crate in `crates/` is affected | `lint`, `build` and `test` of every crate; of the bridge only `lint` and `test`, because its `build` is the xcframework. |
| `plugins` | Linux | a plugin, a Rust SDK in `sdks/` or the template `sdks/template` is affected, or `plugins/index.json` changed | `lint`, `build` and `test` of `plugins/*` and of every workspace in `sdks/` but `sdks/adapter`, the battery of every plugin among the tests, then `index -- --check`, which loads every plugin and fails when an entry of `plugins/index.json` no longer says what it asks for. |
| `macos` | macOS | a file under `apps/macos/` or `crates/`, a Cargo or Bun manifest or lockfile, `rust-toolchain.toml`, `turbo.json` or `scripts/bootstrap.sh` changed | Every task of `@blossom/macos` and what it depends on: the bindings, the xcframework, the app, its tests, swift-format and periphery. |
| `verify` | Linux | always | Fails if any job above failed or was cancelled. A job skipped because the change cannot break it counts as passed. This is the one check a pull request needs. |

What "affected" means is turbo's: a workspace with a changed file, every workspace that depends on it, and every workspace when a file in `globalDependencies`, `turbo.json` or `bun.lock` changed. In a pull request the comparison is with the first parent of the merge commit GitHub tests, which is the tip of `main`, so a pull request is checked against what it would merge into. No build, lint or test reads a Markdown file, so a change made only of Markdown files, the `README.md` of a workspace included, starts only `repository`.

Two cases run everything, every task executed again with `turbo --force`: a push to `main`, and a pull request that changes anything under `.github/`. `main` runs complete on every push because it is what every pull request is compared with and what seeds the caches they read; a push to `main` never cancels the run of the previous one. A pull request cancels its own run when a newer commit arrives.

Two jobs need a Mac. `macos` builds the app. `typescript` tests adapters that only run on macOS, and two tests of the Claude Code adapter fail on Linux because the socket code of `sdks/adapter` relies on what macOS does: connecting to a file that is not a socket fails there with another error than a socket nobody listens on, and a removed file never hands its inode number to the next one. The job needs only Bun, so it takes a Mac for a minute or two. The Linux jobs do not run `bun run bootstrap`, which needs Homebrew and Xcode: they install the pinned toolchain with `rustup toolchain install` and cargo-machete with `cargo install`, through `.github/actions/rust`.

Two caches keep repeated work out:

- **Cargo.** `Swatinem/rust-cache` keeps the compiled dependencies and `~/.cargo`, one cache per job, keyed by the toolchain and the lockfiles. It is saved only when no cache with that key exists, so `main` seeds it and pull requests read it; a pull request that changes `Cargo.lock` saves one of its own. The crates of the workspace are always compiled.
- **Turbo.** `.turbo/cache` is kept with `actions/cache` in the Rust, plugin and macOS jobs, so a task whose inputs did not change replays its log instead of running. That is what spares a pull request that does not touch the bridge the release build of the xcframework. Entries older than seven days are evicted. The app's own build, tests and lint are never cached, as on a laptop; Xcode's derived data is not cached either, since building the app takes well under a minute.

The plugins have no workflow of their own: one workflow keeps one check to wait for, `verify`, and the `plugins` job runs on Linux only the plugins a change affects, or all of them when the SDK, the harness or a crate of the plugin host changed, since every plugin depends on them.
