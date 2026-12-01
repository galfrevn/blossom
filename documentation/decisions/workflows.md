# Plugins are built apart from the product, on Linux

**Status:** accepted

## Context

Every plugin is a workspace with its own lint, build and test, and the one workflow of the repository ran all of them on a macOS runner for every pull request, beside the app, whatever the pull request changed. Each plugin added three tasks to a run that already took most of an hour, and the account runs few macOS jobs at a time, so pull requests waited on each other. A plugin, its SDK, the harness and the plugin host are Rust that runs on Linux; only the app and the bridge need macOS. This choice is provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

Two workflows.

- **`ci.yml`**, on macOS, for every push to `main`, and for a pull request unless all it changes is under `plugins/`, but for the sample `plugins/tally`, or under `sdks/template`. It leaves out the packages under `plugins/`, `@blossom/plugin` and `@blossom/template`. It still builds the SDK and the sample, because the tests of the host load the sample; turbo runs a build a task depends on even for a package the filter leaves out. It keeps the harness, whose tests run the battery on the sample and on the plugins that break it on purpose, so the host is still tried through real plugins on the file system of a Mac.
- **`plugins.yml`**, on `ubuntu-latest`, when a pull request or a push to `main` touches a plugin, the SDK, the harness, the template, the crates the plugin host is made of (`domain`, `application`, `protocol`, `infrastructure`), the manifests and lockfiles of the workspaces, `turbo.json` or the workflow itself. It runs the lint of the repository, the naming check and the check of the table of the index among it, since `ci.yml` may not run, and checks every entry of the index against the plugins; then, for a pull request, `lint build test` with `--affected` inside the plugin group, compared with the base branch of the pull request: the packages that changed and those that depend on them. A push to `main` checks the whole group, so a run that a later push cancelled, or a package that failed before, never leaves `main` unchecked; only a run of a pull request is cancelled by a newer one.

A change to one plugin checks that plugin. A change to the SDK, the harness or a crate of the host checks every plugin and the template, which depend on it through the harness; the SDK and the sample do not depend on the harness or the host, and are checked when they change.

The laptop is unchanged: `bun run build`, `bun run lint` and `bun run test` still run everything, plugins included.

## Consequences

- The macOS workflow no longer grows with the plugins: turbo plans 60 tasks for it, 39 of them with a command, whatever their number, against 100, 68 with a command, for the whole repository with the nine plugins and the template.
- A pull request that touches only plugins runs their tasks and the lint of the repository on Linux, beside the builds they depend on, and nothing on macOS.
- A change to the host is checked against every plugin on Linux, in a workflow of its own whose result the pull request shows beside the other.
- The tests of the plugins run only on Linux, whose file system tells capitals apart and has no link in the path of its temporary folder; the host, its own tests and the battery on the sample still run on macOS. A plugin that depends on how macOS compares names is not caught before it is tried by hand.
- `--affected` needs the history of the base branch: the workflow fetches it whole, without the content of old files, and names the base as `origin/<branch>`, since the checkout of a pull request has no local branch of that name. When the base cannot be found, every package counts as changed, which is slower and still right.
- A change to `package.json`, `bun.lock` or the workflow alone starts the workflow and runs only the lint of the repository on a pull request; the next push to `main` checks the whole group with it.
- Both workflows run their jobs under their own names, `verify` and `plugins`. A check required by a rule of the branch that a filter of paths skips stays pending, so a rule that requires them has to account for it; `main` has no such rule today.
- Rejected: one workflow with a filter on paths per job, which has to list every plugin; a matrix with one job per plugin, which builds the core once per plugin; leaving the plugins in the macOS workflow and filtering them with `--affected` there, which keeps them on the scarcest runners.
