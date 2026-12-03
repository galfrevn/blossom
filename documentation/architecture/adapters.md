# Adapter packages

An adapter is a process that speaks the protocol of [protocol.md](protocol.md). Blossom runs it from one of three origins:

| Origin | The configuration names it by | Blossom runs |
|---|---|---|
| Included | `package`, an identifier such as `claude` | the package of that identifier inside the app |
| Catalog | `package`, the same way | the package of that identifier installed from the signed catalog |
| Own | `command` and `arguments`, as before | that command, as it is written |

An included or catalog adapter is a **package**: the code of the adapter in one file of JavaScript, a manifest, and the templates of the hooks it asks a tool to install. Blossom brings the runtime that runs it, so the user installs neither Bun nor a clone of this repository. A package is the same files wherever it comes from, and one piece of code finds and checks it. Why, and what was measured, is in [../decisions/packages.md](../decisions/packages.md).

## A package on disk

A package is a folder named after its identifier:

```
claude/
  manifest.json
  main.js
  hooks/
    settings.json
```

| File | Holds |
|---|---|
| `manifest.json` | What the package is and the size and SHA-256 of every other file, below |
| `main.js` | The adapter and everything it imports, bundled into one ES module for the runtime |
| `hooks/<name>.json`, `hooks/<name>.toml`, `hooks/<name>.yaml` | A template of hooks, zero or more, each for one file of one tool, in the format of that file |

Nothing else is read from the folder, and a file the manifest does not name is ignored.

### The manifest

```json
{
  "formatVersion": 1,
  "identifier": "claude",
  "version": "0.1.0",
  "displayName": "Claude Code",
  "tool": { "displayName": "Claude Code", "program": "claude" },
  "entry": { "path": "main.js", "size": 101234, "sha256": "…64 lowercase hexadecimal digits…" },
  "hooks": [
    {
      "path": "hooks/settings.json",
      "size": 9876,
      "sha256": "…64 lowercase hexadecimal digits…",
      "target": ".claude/settings.json"
    }
  ]
}
```

- `formatVersion` is `1`. It changes only when a Blossom that reads version 1 could not run the package; another value is refused whole.
- `identifier` is lowercase words of letters and digits joined by hyphens, 64 characters at most, the rule of a plugin's identifier, and the same as the name of the folder.
- `version` is three whole numbers with no leading zero, 32 characters at most, the rule of a version in the catalog. It comes from the `version` of the adapter's `package.json`.
- `displayName` is the name of the adapter, and `tool` the tool it serves: its name and the program a user runs, which is what a check for the tool looks for in the `PATH`, or, for a program that ends in `.app`, the application a user opens, which the check looks for in `~/Applications` and `/Applications`. Each is one plain line of 128 characters at most.
- `entry` is always `main.js`.
- Each of `hooks` is a template: its `path`, `hooks/` and one lowercase word with `.json`, `.toml` or `.yaml`, the extension of its target; its `size` and `sha256`; and its `target`, the file of the tool its hooks go into, as a path relative to the home folder of the user, with no `..` and no leading `/`. Eight at most.
- Every `size` is 4 MiB at most, and the manifest itself 64 KiB.

The bytes of `manifest.json` are written by the packager with its keys in the order above, indented by two spaces and ending with a line feed, so the same adapter gives the same bytes.

### The digest of a package

**The SHA-256 of the exact bytes of `manifest.json` is the digest of the package.** The manifest names the size and the SHA-256 of every other file, so the digest pins all of them: a package is what its digest says when its manifest has that digest and every file it names has its size and its SHA-256. The signed index of the catalog names a package by that digest; Blossom downloads the manifest, checks its digest, and then each file against the manifest. There is no archive to unpack.

## Where packages live

| Origin | Folder | Written by |
|---|---|---|
| Included | `Blossom.app/Contents/Resources/adapters/<identifier>/` | the build of the app; never by Blossom while it runs |
| Catalog | `adapters/<identifier>/` next to the configuration file: `~/Library/Application Support/Blossom/adapters/<identifier>/` | Blossom, when the user installs or replaces the package from the catalog |

The runtime is `Blossom.app/Contents/Helpers/bun`, the executable of the Bun that `package.json` pins, signed with the app.

Nothing in the configuration names a path inside the app: the app can be moved and replaced by an update, and the core finds the folder of the app each time it starts.

A package from the catalog is installed by writing it whole into a new folder beside `adapters`, checking it as below, and renaming it into place, so a half-written package is never read. Replacing one is installing it again.

## Choosing a package

The core resolves an identifier each time it launches the adapter, so a package installed or replaced while Blossom runs is used from the next start of that adapter. Connecting, disconnecting and repairing an agent resolve it the same way, with the same trust, so the hooks Blossom writes are those of the package the host runs. A revoked package writes none, and its agent stays unconnected until a version that is not revoked runs; Disconnect still takes out the hooks that are there. A package writes only into the one file of its tool, and its template may hold only `hooks`, or for Antigravity the key `blossom`, and `version`, which the Cursor CLI, Copilot CLI and Kiro CLI need; a template in TOML or YAML holds only entries of Blossom's, and the keys above them its hooks need, such as `enabled = true` under `[hooks]` for Codewhale.

1. It reads the included package and the one from the catalog, when each exists.
2. It keeps one from the catalog only when its digest is one Blossom trusts: the digest of an entry of the signed index that the user installed, which `state.json`, next to the configuration file, keeps under `catalog.installed`. A folder written there by hand, a version raised by hand, or a manifest changed after the installation is passed over, and the included package runs instead.
3. It keeps one only when it is well formed: the manifest reads, its `formatVersion` is `1`, its `identifier` is the name of its folder, and every file it names is a regular file of its size and its SHA-256.
4. **The higher `version` wins. On the same version, the included package wins, whatever the bytes of each.** An update of the app that brings a newer adapter replaces an older one from the catalog without anything to remove, and a package of the catalog never stands in for the one the app brings with the same version. The two can differ with the same version: the app builds the adapters it includes from their source, with the SDK of the day, while the catalog keeps a version as it first published it; see [../decisions/catalog.md](../decisions/catalog.md#keeping-what-is-published).
5. When neither is kept, or the app has no runtime, the adapter stops with the reason `PackageNotFound`, as a command that cannot be found stops with `CommandNotFound`.

Every file is opened without following a link in its last part and without waiting, so a link or a pipe in place of a file is passed over; a folder above the package that is a link is followed, and the hashes still hold. The core checks the bytes it reads, and the runtime opens `main.js` again to run it: a process of the user that swaps the file between the two runs its own code, as it could by changing the configuration.

## Acting on sessions

The manifest an adapter answers `initialize` with may declare, for each agent, what the adapter can do for it: start a session, continue one, cancel a turn; see [protocol.md](protocol.md#acting-on-a-session). A package is no different from an own adapter there: what it declares is all the host may ask of it, and only after the user turns acting on for that agent. None of the packages of this repository declares a capability yet; the mock adapter does, to build and test against. An adapter of the SDK that declares `cancel` takes it with `cancelTurn`, for any session that works, or only for the prompts of Blossom through the signal of `prompt`, and declares nothing it cannot keep: with neither, it does not start. When the host closes its input, the SDK gives its `stop` one second to end what it started, within the two seconds the host waits; see [protocol.md](protocol.md#typescript-sdk).

## Running a package

The command of a package is:

```
<app>/Contents/Helpers/bun --no-env-file --config=/dev/null --no-install <package>/main.js <arguments>
```

`<arguments>` are the `arguments` of the configuration, so `actions` still takes the repositories to watch. The adapter starts in the folder of the configuration file and with the `PATH` of [../decisions/commands.md](../decisions/commands.md), as every adapter does, without `BUN_OPTIONS`. The three options keep a `.env` or a `bunfig.toml` in that folder, and a package that Bun would install, out of the runtime: the code that runs is `main.js` and nothing else.

## The configuration

```json
{
  "adapters": [
    { "package": "claude" },
    { "package": "actions", "arguments": ["you/app"], "enabled": false },
    { "command": "bun", "arguments": ["run", "/Users/you/blossom/adapters/codex/source/main.ts"] }
  ]
}
```

An entry has exactly one of `package` and `command`; one with both or neither makes the file invalid, as an entry without `command` did before. `arguments` and `enabled` mean what they meant. An identifier with no package, or one that is not lowercase words joined by hyphens, stops that adapter with `PackageNotFound` and the others start: one entry never keeps the file from loading.

A configuration written before packages existed keeps working: each of its entries is a `command`, and an adapter of origin own.

**An own adapter cannot run as an included one.** It has no identifier: only a `package` entry resolves to a package, and only to the folders above. Whatever an own adapter says about itself in its manifest, its origin is own, because the origin comes from the configuration and the folder the package was read from, never from the adapter. The Agents pane does not show the origin yet: a command `claude` and the package `claude` read the same there, and the projection of an adapter gains its origin when the pane or the introduction needs it.

## In the core

| Piece | Where |
|---|---|
| Types | `crates/application/src/package`: `PackageIdentifier`, `PackageVersion`, `PackageOrigin` (`Included`, `Catalog`), `PackageTool`, `HookTemplate`, `ResolvedPackage` |
| Source of an adapter | `AdapterSource` in `crates/application/src/configuration`: `Package { identifier, arguments }` or `Command(AdapterCommand)` |
| Port | `AdapterPackages` in `crates/application/src/ports`: `candidates(&PackageIdentifier) -> Vec<ResolvedPackage>`, and `resolve(&PackageIdentifier, &PackageTrust) -> Option<ResolvedPackage>`, the candidate `PackageTrust::chosen` keeps |

`ResolvedPackage` is the answer to "for the adapter `claude`, how is it run and where are its hooks": its identifier, its version, its origin, its name, its tool, its `command`, the runtime and `main.js` by absolute path with the three options before it and without the arguments of the configuration, and its `hooks`, each a `HookTemplate` with the absolute `path` of the template inside the package and its `target` relative to the home folder. The paths are valid until the app is moved or updated; ask again rather than keep them.

The three origins are the source and the answer together: `AdapterSource::Command` is own; `AdapterSource::Package` is the `origin` of the package it resolves to.

## The hooks

A template is the file a tool reads, with the hooks of the adapter in it; installing it means merging its `hooks`, or for Antigravity its key `blossom`, into the target, after the hooks the user already has, as the README of each adapter does with `jq`. Every hook command names programs of the system by their full path under `/usr/bin` and `/bin`, and the socket of the adapter through `$HOME`, `$HOME/Library/Application Support/Blossom/<adapter>/socket`. No template names the app, the runtime, Bun or a clone, so hooks installed once keep working when Blossom moves or updates.

| Package | Template | Target |
|---|---|---|
| `claude` | `hooks/settings.json` | `.claude/settings.json` |
| `codex` | `hooks/hooks.json` | `.codex/hooks.json` |
| `gemini` | `hooks/settings.json` | `.gemini/settings.json` |
| `cursor` | `hooks/hooks.json` | `.cursor/hooks.json` |
| `copilot` | `hooks/hooks.json` | `.copilot/hooks/blossom.json`, a file of Blossom's own in the hooks folder of Copilot CLI |
| `antigravity` | `hooks/hooks.json` | `.gemini/config/hooks.json`, the hooks file of Antigravity, where its hooks are the key `blossom` |
| `grok` | `hooks/hooks.json` | `.grok/hooks/blossom.json`, a file of Blossom's own in the hooks folder of Grok Build |
| `kiro` | `hooks/hooks.json` | `.kiro/hooks/blossom.json`, a file of Blossom's own in the global hooks folder of Kiro CLI, whose `hooks` is a list |
| `kimi` | `hooks/hooks.toml` | `.kimi-code/config.toml`, the configuration file of Kimi Code, where its entries `[[hooks]]` follow the user's |
| `vibe` | `hooks/hooks.toml` | `.vibe/hooks.toml`, the hooks file of Mistral Vibe, where its entries `[[hooks]]` follow the user's |
| `qoder` | `hooks/settings.json` | `.qoder/settings.json`, the settings of the user of Qoder CLI |
| `qwen` | `hooks/settings.json` | `.qwen/settings.json`, the settings of the user of Qwen Code |
| `zcode` | `hooks/config.json` | `.zcode/cli/config.json`, the configuration of the user of ZCode, whose events are under `hooks.events` |
| `devin` | `hooks/config.json` | `.config/devin/config.json`, the configuration of the user of Devin CLI |
| `codebuddy` | `hooks/settings.json` | `.codebuddy/settings.json`, the settings of the user of CodeBuddy Code |
| `droid` | `hooks/settings.json` | `.factory/settings.local.json`, the local settings of the user of Droid |
| `codewhale` | `hooks/hooks.toml` | `.codewhale/config.toml`, the configuration file of Codewhale, where its entries `[[hooks.hooks]]` follow the user's, with `enabled = true` under `[hooks]` when the file does not say it |
| `hermes` | `hooks/hooks.yaml` | `.hermes/config.yaml`, the configuration file of Hermes Agent, where its entries follow the user's under `hooks:` |
| `trae` | `hooks/hooks.json` | `.trae/hooks.json`, the global hooks of Trae |
| `qoderwork` | `hooks/settings.json` | `.qoderwork/settings.json`, the settings of the user of QoderWork |
| `qwenwork` | `hooks/settings.json` | `.qwenwork/settings.json`, the settings of the user of QwenWork |
| `opencode`, `actions` | none | |

The hook of a prompt of every template but `hermes`, whose hooks run in the gateway of Hermes, which no terminal holds, and the hook of `SessionStart` of `antigravity`, which has no event of a prompt, also runs the shell of the SDK that finds the terminal of its session, `terminalCapture`, which calls `/bin/ps` and names every variable with a default, and sends what it finds in headers, `terminalHeaders`; see [../decisions/place.md](../decisions/place.md). No other hook runs it. `SessionPlaces` of the SDK sends the terminal of a session when it changes, and forgets it when the session closes.

Codex, Gemini CLI, Copilot CLI, Grok Build, Kiro CLI, Kimi Code, Mistral Vibe and Qoder CLI move their folder with `CODEX_HOME`, `GEMINI_CLI_HOME`, `COPILOT_HOME`, `GROK_HOME`, `KIRO_HOME`, `KIMI_CODE_HOME`, `VIBE_HOME` and `QODER_CONFIG_DIR`, Codewhale with `CODEWHALE_HOME` and Hermes Agent with `HERMES_HOME`, and Qwen Code is supposed to with `QWEN_HOME`; the target is where it is without them.

## Building a package

`blossom-adapter`, the binary of `sdks/adapter`, is the `build` of each adapter. It reads the `package.json` of the adapter, bundles `source/main.ts` with Bun into one file, copies the templates, and writes the package into `build/` of the adapter:

```json
{
  "name": "@blossom/claude",
  "version": "0.1.0",
  "scripts": { "build": "blossom-adapter" },
  "blossom": {
    "adapter": {
      "displayName": "Claude Code",
      "tool": { "displayName": "Claude Code", "program": "claude" },
      "hooks": [{ "template": "settings.json", "target": ".claude/settings.json" }]
    }
  }
}
```

The identifier is the name of the package without its scope. The build writes no path of the machine, so two checkouts of the same commit with the same Bun give the same bytes and the same digest.

## From the catalog

Installing and updating a package from the signed catalog, as [../roadmap/catalog.md](../roadmap/catalog.md) specifies and [../decisions/catalog.md](../decisions/catalog.md) decides.

- **The rules** are in `crates/application/src/catalog` and `crates/application/src/package`. The index read by `browse` carries `adapters`, each a `CatalogAdapter`; `CatalogState::can_install` allows one only when its version is newer than the package that resolves, its digest is not revoked and no trial of it runs. `manageCatalog` with `install` and an identifier becomes the task `Fetch` of the source, and the files it brings back for the entry still awaited become the task `Install` of the installer. `PackageState` holds what resolves for each identifier, the trials, the packages whose hooks changed, and the last failure.
- **The ports.** `AdapterPackages` gives the candidates of an identifier, the included package and the one of the catalog that are well formed, and `PackageTrust::chosen`, in the application, picks among them: a package of the catalog only when its digest is in `PackageState::installed`, which the core fills with the digest of each entry it fetches to install and keeps under `catalog.installed` of `state.json`, next to the configuration, then the higher version, the included one on a tie. The adapter host gets that trust with each launch, refuses a package that does not resolve with `packageNotFound` and one whose digest is revoked with `revoked`. `PackageInstaller` has `start`, which reports the candidates and the trials left by a quit before any adapter is launched, and `perform`, which runs `Install`, `Keep` and `Restore` on a thread, one at a time. `FolderPackages` in `crates/infrastructure/src/package` implements it on top of `PackageFolders`, with `staging/` and `previous/` beside `adapters/`.
- **A trial.** After `Installed`, every adapter whose source is that package gets a new generation and status `starting`, so the notch ends its launch and starts it again on what resolves now; installing a package Blossom did not have adds an adapter for it, on, and a trial waits while every adapter of the package is off. The first `AdapterConnected` of one of them ends the trial with `Keep`, which deletes `previous/<identifier>`; an `AdapterStopped` while it is `starting` ends it with `Restore`, which brings the version before back, and the failure `didNotStart` with the version tried, the reason and the version that runs again. What an ended launch says is dropped as for any adapter, so it decides nothing.
- **A revocation** reaches a package by the digest of its manifest: once an index is accepted, every adapter that runs a revoked package stops with `revoked`, and the launch of one refuses it the same way.
- **The bridge** delivers `adapterCatalog`: `installed`, each package that resolves with its `update` when the index lists a newer version, whether the update brings other hooks, the version being tried, whether its hooks changed, and the reason it was withdrawn; `available`, the adapters the index lists that Blossom does not have; `installing`; and `failure`, `refused` with the detail or `didNotStart`. The app sends `manageCatalog` with `install` and the identifier of a package, and draws it in `AdapterCatalogView`, the section "From the catalog" of the Agents pane.
