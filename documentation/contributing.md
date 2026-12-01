# Contributing

How to work in this repository, for people and for agents. The rules themselves are in [`../CLAUDE.md`](../CLAUDE.md) and are not repeated here.

## Setup

```sh
bun install
bun run bootstrap
```

Requirements: macOS 14 or later, Xcode 16 or later, [Bun](https://bun.sh), [rustup](https://rustup.rs) and [Homebrew](https://brew.sh). Use Bun for everything: `bun install`, `bun run`, `bunx`.

`bun run dev` runs the app with the mock adapter.

The mock announces two agents, the first under the `jenkins` logo of the catalog and the second with a mark of its own; from the third on they show initials. It gives each session a title and says what the first two are doing. Those two also send their context, the steps of their turn and what they print, colors and a progress line redrawn with a carriage return included, so their detail shows all of it. The first sends six labels of context, one blank, and seven steps, one inserted after it started and the last one failed, and runs a subagent it never ends, so its row loses the chip when it completes; ten seconds in it starts a second turn, which empties its steps and its output, prints six thousand lines at once, more than the host keeps, and completes three seconds later. The second runs two subagents and then one, which its row of peek counts until five and a half seconds after it starts. The first session works alone for two seconds, which shows live, and then the others start. The first session completes after four seconds, which raises a toast, asks which database to use after six, which opens the request panel on a question of three options, and a permission request arrives after eight and waits behind it. From three agents on, a second request arrives after ten seconds, so two are pending at once. With five, the fourth session waits for the user after twelve seconds, and the fifth raises a request after fourteen, withdraws it after twenty as if it had been answered in its own terminal, and closes its session after twenty-four. To see all of it and the ear overflow, build and then run the app with the five-agent configuration from the repository root:

```sh
BLOSSOM_CONFIGURATION=adapters/mock/overflow.json apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom
```

To see the first launch, build and then start the app with a configuration that does not exist yet, in a folder you can throw away. Blossom writes the file when it starts, so the second run with the same path shows nothing:

```sh
BLOSSOM_CONFIGURATION="$(mktemp -d)/configuration.json" apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom
```

Its last step offers "Open Blossom at login". Taking it is real in a Debug build too, see [troubleshooting.md](troubleshooting.md).

The mock pipeline, Nimbus CI, has a configuration of its own, so live can show its run. Its runs are named `CI`, on `main` and then on `feature/stages`. Its first run passes four stages, three seconds each, and a second run starts six seconds later and fails at the third stage, or at the one its first argument names, from 1 to 4:

```sh
BLOSSOM_CONFIGURATION=adapters/mock/pipeline.json apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom
```

To watch the runs of a real repository with the GitHub Actions adapter, sign `gh` in, name the repository in `adapters/actions/configuration.json`, and start the app with that configuration; see [`../adapters/actions/README.md`](../adapters/actions/README.md).

To run the app with the Claude Code adapter instead of the mock, build and then, from the repository root:

```sh
BLOSSOM_CONFIGURATION=adapters/claude/configuration.json apps/macos/build/Build/Products/Debug/Blossom.app/Contents/MacOS/Blossom
```

A session started with the hooks of the adapter shows up with its first prompt: `claude --settings <absolute path to adapters/claude/settings.json>`. A headless run, such as `claude -p`, does not show. Installing the hooks for every session, and removing them, is in [`../adapters/claude/README.md`](../adapters/claude/README.md).

The Codex adapter runs the same way with `adapters/codex/configuration.json`. Its hooks are installed in the folder of Codex and trusted in `/hooks`, as [`../adapters/codex/README.md`](../adapters/codex/README.md) says.

The Gemini CLI adapter runs the same way with `adapters/gemini/configuration.json`. A session started with `GEMINI_CLI_SYSTEM_DEFAULTS_PATH=<absolute path to adapters/gemini/settings.json> gemini`, in a folder Gemini CLI trusts, shows up with its first prompt; see [`../adapters/gemini/README.md`](../adapters/gemini/README.md).

The Cursor CLI adapter runs the same way with `adapters/cursor/configuration.json`. A session of `agent` in a folder whose `.cursor/hooks.json` is a copy of `adapters/cursor/hooks.json` shows up with its first prompt; see [`../adapters/cursor/README.md`](../adapters/cursor/README.md).

The OpenCode adapter runs the same way with `adapters/opencode/configuration.json`. It finds the background service of OpenCode 2 by itself, so any session of `opencode` shows up while it works; see [`../adapters/opencode/README.md`](../adapters/opencode/README.md).

## The loop

1. **Read.** `CLAUDE.md`, then the documents the task touches. Start from [README.md](README.md).
2. **Claim.** Pick a task as [roadmap/README.md](roadmap/README.md) describes and open a draft pull request named after it.
3. **Branch.** From the latest `main`. Name the branch with lowercase words separated by slashes, scope first: `macos/badge`, `protocol/questions`.
4. **Change.** The smallest change that completes the task. Follow the recipes in [architecture/overview.md](architecture/overview.md).
5. **Verify.** Run the four commands below until they pass.
6. **Document.** Update whatever this change made untrue, in the same change.
7. **Commit.** Small, logical commits that pass the hooks.
8. **Hand off.** Mark the pull request ready and fill in its description.

## Verify

```sh
bun run format
bun run lint
bun run build
bun run test
```

A change is done when the definition of done in `CLAUDE.md` holds. The `/verify` command in Claude Code runs the pipeline and summarizes failures.

When a check fails, fix the cause. Never silence a lint, skip a hook, weaken a rule or add an exception to make a change pass. If a rule seems wrong, say so in the pull request and leave the rule alone.

## Working in parallel

Many contributors, people and coding agents, work here at once. These habits keep them out of each other's way.

- **One task, one branch, one pull request.** Do not batch unrelated work.
- **An open pull request is a claim.** Check the open ones before starting. Do not work on a task someone else has claimed.
- **Stay inside the task.** Do not reformat, rename or tidy files the task does not need. Report what you notice instead.
- **Keep it small.** A pull request that touches one layer or one recipe merges quickly and conflicts rarely.
- **Rebase, do not merge.** Bring your branch up to date with `main` by rebasing. Never force-push `main` and never rewrite history that others have pulled.
- **Resolve lockfiles by regenerating.** On a conflict in `bun.lock` or `Cargo.lock`, take the version from `main` and run `bun install` or `cargo build` again. Never merge them by hand.
- **Expect conflicts in shared files.** `turbo.json`, `CLAUDE.md`, the decision index and the roadmap tables are edited by many tasks. Keep your edit to those files to the lines you need.
- **One decision per file, one phase per file.** That is why the documentation is split the way it is. Add files rather than growing shared ones.

## The pull request

The description answers four questions, so the next contributor needs no other context.

1. **What changed**, in two or three lines.
2. **Why**, with a link to the roadmap task or the decision behind it.
3. **How it was verified**: the commands run and, for anything visible, what was observed.
4. **What is left open**: questions for the maintainer, follow-ups, anything you noticed and did not touch.

CI runs the same checks on every pull request, limited to what the change can break: a change to documentation runs only the repository-wide lint, a change to an adapter adds the TypeScript job, and only a change to the app, the crates or the build files starts the macOS job. See [architecture/pipeline.md](architecture/pipeline.md#continuous-integration). The check to wait for is `verify`; a job it lists as skipped did not apply. A pull request merges when `verify` is green and the definition of done holds. Merge by rebase or squash so `main` stays linear; the resulting commit messages follow the commit rules.

## Commits

The rules are in `CLAUDE.md` and commitlint enforces them. In short: `type(scope): subject`, English, entirely lowercase, imperative, no co-author trailer, and a body that justifies every dependency added.

## What only the maintainer does

- Answers the open questions in the roadmap.
- Changes a rule in `CLAUDE.md`.
- Holds signing identities, keys and secrets. None of them belongs in the repository.
- Publishes releases.

## Skills

Project skills are in `.claude/skills/` and listed in `CLAUDE.md` with when to use each. `blossom-conventions` applies to every change. Skills are third-party text: where one disagrees with `CLAUDE.md` or this documentation, the repository wins.

## Writing an adapter

Read [architecture/protocol.md](architecture/protocol.md) and start from `adapters/mock`.

## Writing a plugin

Start with `bun run plugin <name>` and follow [plugins.md](plugins.md); `plugins/status` is the example it uses. What the project accepts, what a review checks and the description of the pull request are in "Contributing a plugin" there.
