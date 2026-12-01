# Plugins

A plugin is a WASM module that runs inside Blossom. Plugins are meant for small additions: an indicator, a command, a panel. Anything that drives an agent is an adapter, not a plugin; see [protocol.md](protocol.md).

The contract exists, and the core finds, describes, installs and removes plugins, keeps which ones are on and what each was granted, and asks them for their indicator, their commands and their panel when the user does something. The Plugins pane of settings lists them and turns them and their permissions on and off, the notch draws the panel of a plugin as one more form of its panel, peek draws the indicators at its foot, and the command bar lists the commands of each plugin.

## What exists

| Piece | Where | State |
|---|---|---|
| Contract | `crates/protocol/src/plugin` | the manifest, the indicator, the command and the panel with its blocks, version `1` |
| JSON Schema | `crates/protocol/generated/plugin.json` | written by `bun run generate` |
| SDK | `sdks/plugin` | a trait with one method per export and a macro that exports them |
| Sample | `plugins/tally` | a count: an indicator, two commands and a panel |
| Plugins | `plugins/status`, `plugins/branch`, `plugins/todos`, `plugins/usage`, `plugins/manifest`, `plugins/releases`, `plugins/news`, `plugins/outdated` | the real plugins, each with its README and tests through the host: the state of public status pages, the branch of a repository the user chose, the marks left in a folder, the tokens Claude Code used today, the kind, name and version of a project the user chose, the latest releases of the command line tools of the agents, the headlines of Hacker News, the dependencies of a project a major version behind on npm |
| Index | `plugins/index.json`, `plugins/README.md` | every plugin of the repository with what its manifest asks for, what it declares and its contributions, written by `bun run index` through the harness and checked by the lint |
| Template | `sdks/template` | the plugin `bun run plugin <name>` copies into `plugins/<name>`: an indicator and a panel that say it is ready, its README with every section a plugin keeps, and its tests; built, linted and tested with the plugins |
| Fixture | `crates/infrastructure/fixtures/probe` | a plugin that tries everything a permission should stop; only tests load it |
| Harness | `sdks/harness` | loads a plugin through the real host, with a home folder of the test and recorded answers for the network, for the tests of a plugin; and the battery every plugin passes, `conforms`, with three plugins in `sdks/harness/fixtures` that break it on purpose |
| Rules | `crates/application/src/plugin` | the registry of plugins in the notch state, what a report and an intent change, when the host is told to ask a plugin |
| Port | `PluginHost` in `crates/application/src/ports` | start, and perform a task |
| Host | `ExtismPluginHost` in `crates/infrastructure/src/plugin` | lists the folder, describes each module inside its limits, installs and removes, and asks a plugin on a thread of its own |
| Bridge | `crates/bridge/src/plugin` | the plugins, their indicators and the open plugin panel in every snapshot, the intents that manage and ask them, and the signal that ages the indicators |
| Settings | `apps/macos/sources/presentation/settings/plugins` | the Plugins pane, see below |

The composition root gives the host its folder.

## Contract

A plugin is a `cdylib` built for `wasm32-unknown-unknown`. It exports up to four functions with fixed names. Each takes and returns JSON with `camelCase` keys; a discriminator value is `snake_case`. The decision is in [../decisions/contract.md](../decisions/contract.md).

| Export | Takes | Returns | The host calls it |
|---|---|---|---|
| `describe` | nothing | the manifest | right after loading the module |
| `indicator` | nothing | an indicator, or `null` | only if the manifest declares an indicator |
| `command` | `{ "commandId": "add" }` | `{}`, or `{ "panel": … }` | only for a command the manifest declares |
| `panel` | nothing | a panel | only if the manifest declares a panel |

A plugin never does anything by itself: it has no way to call the host, and the host decides when to ask. A plugin ignores the keys it does not know in what it is given, and anything given to `describe`, `indicator` and `panel`, so that the host can pass more later.

A manifest carries no identifier. The host names a plugin after its file, so a plugin cannot choose who it is.

### The manifest

```json
{
  "contractVersion": 1,
  "displayName": "Tally",
  "logo": { "path": "M4 4h2v16H4zM9 4h2v16H9zM14 4h2v16h-2zM19 4h2v16h-2z" },
  "contributions": {
    "indicator": true,
    "commands": [
      { "commandId": "add", "title": "Add one" },
      { "commandId": "reset", "title": "Start again" }
    ],
    "panel": true
  }
}
```

- `contractVersion` is required. It is a single integer that only changes on a breaking change, like the version of the adapter protocol. The current version is `1`. The host reads it before anything else in the manifest, so a plugin that speaks another version is not loaded and the reason says which version it speaks, whatever fields the rest of the JSON has.
- `displayName` is required. It is whatever the plugin says: nothing stops a plugin from taking the name of an agent or of Blossom. A surface that names a plugin always shows that it is a plugin.
- `logo` is optional. It is the same field as in the manifest of an agent, with the same two forms and the same check; [protocol.md](protocol.md) describes them under `initialize`. A logo the host cannot use is dropped and the plugin is still loaded. A tile needs two colors, and the manifest of a plugin has none yet; that is a question in [../roadmap/README.md](../roadmap/README.md). Until it is answered every plugin tile takes one neutral pair of the theme, `ThemeColors.pluginTile` and `ThemeColors.onPluginTile`.
- `permissions` is optional. It asks for the network with the `hosts` the plugin wants to reach, and for files with the `paths` it wants to read and the `folders` it needs the user to choose; see Permissions. A manifest that asks for nothing can only compute.
- `settings` is optional: up to eight lines of text the user fills in, each a `key`, a `title`, an optional `help` and a `default`; see Settings.
- `contributions` is optional, and so is each of its members. What the manifest does not declare, the host never asks for. A `commandId` is lowercase letters, digits, dots, underscores and hyphens, starting with a letter or a digit, 64 characters at most: `add`, `reset-all`. It only has to mean something to the plugin, and no two commands share one.

### The indicator

```json
{ "label": "Tally", "value": "3" }
```

A label and a value, drawn as one neutral chip. `null` means the plugin has nothing to say and shows no chip. An indicator carries no color and no state.

### A command

The host passes the identifier of the command the user picked. The plugin runs it and answers with nothing to show, `{}`, or with a panel, `{ "panel": … }`.

### The panel

```json
{
  "title": "Tally",
  "subtitle": "Counted since Blossom started",
  "blocks": [
    { "block": "rows", "rows": [{ "title": "Count", "subtitle": "Since the last reset", "value": "3" }] },
    { "block": "chips", "chips": [{ "label": "Kept in memory" }] },
    { "block": "code", "text": "|||" },
    { "block": "buttons", "buttons": [{ "label": "Add one", "commandId": "add" }] }
  ]
}
```

A panel is a header and blocks. The header is the `title` and the optional `subtitle`; Blossom adds the tile of the plugin. The blocks are the parts Blossom already draws, in the order the plugin gives them, and only these four:

| Block | Holds |
|---|---|
| `rows` | Rows: a `title`, an optional second line `subtitle` and an optional trailing `value`. |
| `chips` | Neutral chips, each with a `label`. |
| `code` | One `text`, drawn as a code block. |
| `buttons` | Buttons: a `label` and the `commandId` of the command of this plugin that the button runs. |

A plugin describes and Blossom draws: there is no markup, no image, no color, no font and no size to send. A block of a kind Blossom does not have makes the whole answer unreadable, so a plugin that uses a block newer than the Blossom that runs it has no panel there. A key Blossom does not know, such as a color on a row, is ignored. A button can only run a command of its own plugin: it cannot open a link or run anything else.

### Limits

Every text a plugin sends is plain: one line with something to read in it. The host reads the Unicode general category of each character. The text holds no control or format character, no private use, surrogate or unassigned code point, no separator of lines or paragraphs, and none of the few letters and symbols that are drawn as nothing, such as fillers and variation selectors; so no character reorders a line, breaks it, or hides something: zero-width spaces, soft hyphens and tag characters are refused. A joiner is only kept after a visible character, two in a row at most, as emoji and some scripts need, and no more than four combining marks of any script stack on one character. The text of a code block is the exception to one line: it may hold line feeds and tabs.

The limits are constants in `crates/protocol/src/plugin/limits.rs`. The schema carries the lengths, the counts and the pattern of a command identifier; the rule about plain text is only in the host. To check a manifest against the schema, use the definition `PluginManifest` under `$defs`, and the other definitions for the other answers: the root of the document only lists the exports.

| What | At most |
|---|---|
| A name, a title, a subtitle, a label, a value | 128 characters |
| A command identifier | 64 characters |
| The label and the value of an indicator | 32 characters each |
| The text of a code block | 8192 characters |
| Commands, blocks, and the rows, chips or buttons of one block | 32 |

The host checks the manifest and every answer against them. A manifest that breaks one is refused whole, and so is an answer: nothing is cut to fit. A button also has to name a command its manifest declares.

## Where plugins live

One folder, `plugins`, next to the configuration file: `~/Library/Application Support/Blossom/plugins`, or beside the file `BLOSSOM_CONFIGURATION` names. A plugin is one file in it, `<identifier>.wasm`. The identifier is lowercase words of letters and digits joined by hyphens, 64 characters at most: `tally`, `weather-2`. The host lists only regular files with such a name. A link, a folder, a hidden file and a name with a capital or a space are not plugins, and nothing is said about them.

The host reads the folder once, when the core starts. A file put there by hand shows up at the next start. The decisions are in [../decisions/installation.md](../decisions/installation.md).

## Loading

When the core starts the host lists the folder and reports the identifiers it found, 64 at most in the order of their names; each plugin is then *loading*. One thread describes the modules one after another, and adds the files the user picks, so the number of modules being read never grows with the folder. It reports each as *loaded*, with its description, or *failed*, with the reason. A plugin that is off is described too: its name and what it contributes are what the user reads before turning it on.

Describing a module has three steps, and each has its limits. They hold for every module, on or off.

**Inspecting.** Before the runtime sees a module the host reads it with the parser the runtime uses, `crates/infrastructure/src/plugin/inspection.rs`, and refuses what would cost time or memory before any limit of the runtime applies.

| A module must | Otherwise |
|---|---|
| be 32 MiB at most, and a regular file | `too large`, or `unreadable` |
| be in the binary form, valid for the second version of WebAssembly: no garbage collection, threads, exceptions, tail calls, 64 bit or several memories | `unreadable` |
| have no start function and no export named `_start`, `_initialize`, `__wasm_call_ctors` or `hs_init`, so nothing of it runs before a call | `unsupported` |
| import only functions, and use no instruction that works on a table: `table.get`, `table.set`, `table.grow`, `table.size`, `table.fill`, `table.copy`, `table.init`, `elem.drop` | `unsupported` |
| start with 256 pages of memory at most | `unsupported` |
| declare a maximum of 65 536 entries at most for each of its tables, four at most | `unsupported` |
| return one value at most from a function and from a block, so no block takes or returns several values | `unsupported` |
| have 1 024 types, globals, exports, data segments and element segments at most, 65 536 entries at most in its element segments, and no function type past 32 parameters | `too large` |
| have 16 384 functions at most, 4 MiB of code, and no function past 64 KiB, 512 locals or 256 blocks nested | `too large` |
| cost 64 MiB at most to compile, counting for each function its size times its locals, its parameters and the most values it leaves on its stack, plus one, plus the cube of how deep its blocks nest, plus the square of its branches: blocks, `else`, `br_if`, the targets of `br_table`, `call_indirect`, and the instructions that grow, fill, copy or set up memory; and across the whole module 200 for each of those branches and 40 for each call, each reference to a function and each conversion of a float to an integer | `too large` |

The last line is what bounds compiling: a compiler takes time with the size of a function times the values it tracks, locals and parameters and those waiting on its stack, with how deep its loops nest, and faster than linearly with how many branches it has. The host validates each function as it reads it and measures its stack on the way. The sample plugin, unoptimized, costs about 7 MiB; the costliest modules that pass, one with many locals, one deep, one with a high stack and one with many indirect calls, compile in seconds in an unoptimized build of the core and a fraction of that in a release build.

**Compiling.** In process, with no cache, one function at a time, so the memory it takes does not grow with the cores of the machine. It cannot be interrupted, so the inspection is what keeps it short. A module built on purpose to sit at every limit takes, as measured, 10 to 15 seconds of one core and about half a gigabyte to describe in a release build, at every start, and it delays the plugins described after it; 64 of them multiply that. Describing in a child process that can be ended would bound it. If describing a module takes more than 30 seconds the host reports it `exhausted` and waits for it to end before it reads the next one. If the runtime gives up on a module, the host reports it `unreadable`.

**Calling `describe`.** In the sandbox, like every call:

| Limit | Value | Past it |
|---|---|---|
| Time for one call | 2 seconds, `TIME_LIMIT` in `crates/application/src/plugin/limit.rs` | cut off: `exhausted` |
| Work for one call | 2 000 000 000 units of fuel, about one per instruction | cut off: `exhausted` |
| Memory | 256 pages, 16 MiB, counted again after the module is set up, so about twice that at most | the call ends: `exhausted` |
| Size of the manifest | 64 KiB | not read: `invalid` |

A failure is one of seven kinds, and the app words it; four carry a detail for the author of the plugin. A detail is flattened to one plain line of 256 characters at most before it is kept, whatever the module or the runtime said, and so is the name of a file that could not be added.

| Failure | Means |
|---|---|
| `unreadable` | The file cannot be read, is not a module, or has no `describe`. Carries the detail. |
| `too large` | The file, a function of it, or what it costs to compile is past a limit. |
| `unsupported` | It has something a plugin may not have: code that runs when it starts, an import that is not a function, too much memory, a table without a small maximum, a function or a block that returns several values; or the file has no name to call it by. Carries the detail. |
| `exhausted` | It ran out of time, fuel or memory. |
| `incompatible` | It speaks another version of the contract. Carries that version. |
| `invalid` | Its manifest cannot be read or breaks a limit of the contract. Carries the detail. |
| `not stored` | It could not be copied into the folder. Carries the detail. |

## On and off

A plugin the host finds in the folder is off until the user turns it on. Which plugins are on is stored in the configuration file, by identifier:

```json
{ "plugins": { "tally": { "enabled": true } } }
```

A plugin the file does not name is off. The core writes `plugins` when it changes, the way it writes the preferences: it keeps the keys it does not know inside each entry, and takes out the entry of a plugin that is gone. When the host lists the folder, the settings of a plugin that is not there any more are forgotten.

Only a plugin that is loaded and on is ever asked for a contribution. Turning one off throws its module away, with whatever it remembered.

## When the host asks

Never by itself. Each call follows from something the user did, and the rule is `tasks` in `crates/application/src/plugin/task.rs`: a pure function of the registry before an event, the event, and the registry after it. The decisions are in [../decisions/asking.md](../decisions/asking.md).

| Export | Asked when | And not |
|---|---|---|
| `indicator` | The user opens peek, for every plugin that is on and declares one. | While its indicator is fresh, or when peek opens because an agent changed something. |
| `command` | The user picks a command, or presses a button that names one. | For a command the manifest does not declare. |
| `panel` | The user opens the panel of the plugin; and after one of its commands answered with nothing while that panel is open. | For a plugin that declares none. |

**Fresh and stale.** Asking for an indicator makes it fresh, and a fresh indicator is not asked for again. Each time indicators are asked the registry counts a round, `pluginIndicatorRound` of the snapshot. The app holds a round for the interval of its theme, `ThemeMotion.pluginIndicatorInterval`, 60 seconds, and then reports the signal `pluginIndicatorsAged` with that round, which makes every indicator stale; a report for an older round is ignored. The core has no clock, see [../decisions/modes.md](../decisions/modes.md). Picking a command also makes the indicator of its plugin stale, when it is picked and not when it answers, and so does granting or revoking one of its capabilities, which changes what it can say; a revocation also forgets the indicator, which was read with the scope taken back. Indicators are not asked again while peek stays open. A failed answer leaves the indicator stale, so the next time the user opens peek asks again.

**The panel.** One plugin panel is open at a time: `loading` once asked, `shown` with its blocks, or `unavailable`. A command that answers with a panel opens it only if its plugin's panel is open, or if it is the last command picked and no panel was opened or closed since. Closing is an intent, and an answer that arrives after it is dropped, whether it answers a panel or a command. The open plugin panel lives in the registry, and the notch shows it as a form of its panel, `PanelForm::Plugin`; see The plugin panel below for how the two stay one.

**Too slow, or wrong.** A call gets the limits of Loading. One that goes past them, traps, or answers with something that breaks the contract fails: the plugin is *unavailable* with that failure, it keeps no indicator, and its open panel says unavailable. The host throws the module away and loads it again for the next call, so the plugin starts from nothing. The next answer makes it available again. A module that only computes spends its fuel before its two seconds run out, so the tests here cut a module off by its fuel; the time limit is what bounds a call that waits in a function of the host, and is tested with those.

**Generations.** Each plugin carries a generation, a number the registry raises each time the plugin is found, described, added, turned on or turned off. Every question carries the generation of its plugin and every answer brings it back; an answer of another generation is dropped. So whatever a plugin was asked before it was turned off, or before it was replaced, changes nothing after.

**Threads.** A plugin that has been asked has one thread, which owns its module; the questions to it wait in a line of eight and one more fails at once. A plugin that never answers holds up no other plugin. A question of a newer generation throws the thread away and starts another; one of an older generation is not asked. Turning a plugin off, or replacing it, throws away its thread only if the thread is of an older generation than the plugin has then, so a late task cannot throw away the thread of a newer one. A thread that is thrown away ends the call it is in, within its limits, and answers none of the questions still waiting. The answer comes back as a report, on that thread. The first question to a plugin, and the first after a failure, inspects and compiles its module again on that thread; a module the runtime gives up on fails that question as `unreadable`.

## Adding and removing

Both happen at once, without a restart.

- **Adding.** The user picks a file. The host reads it, describes it inside the limits, and only then copies it into the folder, under an identifier made from the letters and digits of the name of the file: `Weather Plugin.wasm` becomes `weather-plugin`, and a name with none of them is refused. The copy is written next to its destination and renamed over it, and a file of the same name in other capitals is removed first. The plugin is loaded and on. If a plugin with that identifier was there, the new one takes its place and its settings start again. Files are added one at a time, after the folder was read.
- **A file that cannot be added.** It never reaches the folder. The registry keeps a *rejection*: the name of the file and the failure. It stays until the user adds another file.
- **Removing.** The plugin and its settings leave the state at once and the host deletes the module. A module that cannot be deleted comes back at the next start, off.

## What the bridge delivers

Every snapshot carries `plugins`, in the order of their identifiers, `pluginRejection`, `pluginIndicatorRound`, `pluginRefusedSetting`, the setting whose last value the core did not keep, and `pluginRefusedFolder`, the folder the user picked last that could not be kept, with the plugin, the name and why: `wholeHome`, `outsideHome` or `notAFolder`, until the next choice. The open plugin panel comes in the mode, as the panel `plugin`.

| Field of a plugin | Holds |
|---|---|
| `identifier` | The name of its file. |
| `isEnabled` | Whether the user turned it on. |
| `status` | `loading`; `loaded` with the description: its `tile`, which is the `displayName`, the `initials` the core makes from it and the `logo`, and `contributions` with `hasIndicator`, `commands` (each an `identifier` and a `title`) and `hasPanel`; or `failed` with the failure. |
| `indicator` | The label and the value it answered last, or nothing: it has nothing to say, was not asked, or is unavailable. |
| `unavailability` | The failure of its last call, until it answers again. |
| `permissions` | One entry per capability the manifest asks for: the `capability`, `network` or `files`, what it `asked` for, what of that is `granted`, and for the network the hosts it `sends` to and those of them in `grantedSends`. It is fully granted when both lists are equal. |
| `folders` | One entry per folder the manifest names: its `name`, its `title` and the folder `chosen`, written `~/…`, or nothing. |
| `settings` | One entry per setting the manifest declares: its `key`, `title`, `help`, `defaultValue` and the `value` the user kept, or nothing. |

The panel `plugin` of the mode is the open plugin panel: the identifier of its plugin, its `tile`, whether it `hasOpenedByItself`, and its content, `loading`, `unavailable`, or `shown` with a `title`, a `subtitle` and `blocks`. A block is `rows` (each a `title`, a `subtitle` and a `value`), `chips` (labels), `code` (a text) or `buttons` (each a `label` and the `commandIdentifier` it runs).

The app sends `managePlugin` with one of twelve intents: `enable` and `disable` with the identifier of a plugin, `install` with the path of a file, `remove` with an identifier, `runCommand` with the identifiers of a plugin and of a command, `openPanel` with the identifier of a plugin, `closePanel`, `grant` and `revoke` with the identifier of a plugin and a capability, `chooseFolder` with the identifier of a plugin, the name of a folder and the path the panel of the system picked, `forgetFolder` with the identifier and the name, and `changeSetting` with the identifier, the key of a setting and the value typed. An intent that names a plugin that is not installed, or a command it does not declare, changes nothing. The app reports the signal `pluginIndicatorsAged` with a round.

## Permissions

A plugin starts with nothing: it computes. What it may reach is what its manifest asks for and the user granted, one capability of one plugin at a time. The decisions are in [../decisions/permissions.md](../decisions/permissions.md).

```json
{
  "permissions": {
    "network": { "hosts": ["api.example.com"] },
    "files": { "paths": ["~/.config/weather/place.json"] }
  }
}
```

| Capability | The manifest asks with | The host function | A granted plugin can |
|---|---|---|---|
| network | `hosts`: names of hosts, lowercase, with no scheme, port or wildcard; `sends`: those of them it also posts to | `fetch` | send a `GET` over `https` to one of those hosts and read the answer, and a `POST` to one it sends to |
| files | `paths`: files or folders under the home folder, written `~/…`; `folders`: names of folders the user chooses | `read` and `list` | read a text file at one of those paths, or under one of those folders, and list what such a folder holds |

There is no clipboard and no way to write a file. A manifest that asks for a host or a path that is not written this way is refused whole.

**Granting.** Granting a capability stores the scope the manifest asks for then, the hosts with those it sends to, or the paths, under `grants` of the plugin in the configuration file. Revoking empties it. A folder is granted by choosing it, one at a time, and kept under `grants.folders`; forgetting it takes it out, and revoking files leaves it, see Folders the user chooses. What a plugin has is what it asks for and was granted, both: a module that comes to ask for more keeps the old scope until the user grants again, a module that comes to ask for less loses the rest of the grant when it is described, so asking for it later needs a new grant, and a module added over a plugin starts with nothing. A capability can be granted while the plugin is off.

```json
{ "plugins": { "weather": { "enabled": true, "grants": { "network": ["api.example.com"], "sends": [], "files": [], "folders": [{ "name": "place", "path": "~/Documents/weather" }] } } } }
```

**Linking.** The host links a module with five functions, always under the same names: the three below that a permission covers, and `now` and `settings`, which need none. For a capability with a granted scope it links the function that does the work, with that scope. For any other it links a function that can only answer `not_granted`. Every question to a plugin carries the scope it has at that moment; a module that was linked with another scope is thrown away and linked again before the call, so a grant or a revocation takes effect on the next call, and the plugin starts from nothing. A grant or a revocation also raises the generation of the plugin and throws its thread away at once, so a question that was waiting under the old scope is not asked; only a call already running finishes, within its limits. Its indicator is stale after either, see Fresh and stale.

**The functions.** Each takes JSON, except `now` and `settings`, which take nothing, returns JSON, and answers instead of failing the call: `{ "answered": … }` or `{ "refused": "not_granted" }`.

| Function | Takes | Answers with |
|---|---|---|
| `fetch` | `{ "url": "https://api.example.com/usage", "headers": { "accept": "application/json" }, "answerHeaders": ["x-ratelimit-remaining"] }` | `{ "status": 200, "body": "…", "headers": { "x-ratelimit-remaining": "59" } }` |
| `read` | `{ "path": "~/.config/weather/place.json" }` | `{ "text": "…" }` |
| `list` | `{ "path": "~/.config/weather" }` | `{ "entries": [{ "name": "place.json", "kind": "file", "size": 120, "modifiedSeconds": 1764583200 }] }` |
| `now` | nothing | `{ "seconds": 1796126400, "offsetSeconds": -10800 }` |
| `settings` | nothing | `{ "values": { "repositories": "anthropics/claude-code" } }` |

| Refusal | Means |
|---|---|
| `not_granted` | The plugin does not have the capability. |
| `not_allowed` | The address or the path is outside what was granted, or is not written the way the function takes it. |
| `too_large` | The body or the file is past 1 MiB, or the folder holds more than 4 096 entries. |
| `failed` | The request or the read did not work. |

**What `fetch` reaches.** The host of the address must be one that was granted, exactly as written. The address is `https` on port 443 and names no user, and the request carries no header that changes the host or how it is framed: `Host`, `Connection`, `Content-Length`, `Expect`, `Keep-Alive`, `Proxy-Authorization`, `Proxy-Connection`, `TE`, `Trailer`, `Transfer-Encoding`, `Upgrade`, `Via`, or one that asks a server to read the request as another method, `X-HTTP-Method`, `X-HTTP-Method-Override` or `X-Method-Override`. A redirect is returned as it is, with its status, and never followed. No proxy is used. Every address the name resolves to must be public, so a granted name cannot lead to the machine or to its network; a private address is refused even when it was asked for by number, and so is an IPv6 address that carries or tunnels to an IPv4 one. Exactly `localhost` and `127.0.0.1` are the exception once granted: plain `http`, any port, and only the machine itself. The request gets the time the call has left, less a quarter of a second so the plugin can still answer, and fails at once with less than that left. The body is text of 1 MiB at most.

**What `fetch` sends.** A request may carry `post`, `{ "contentType": "application/json", "body": "{\"query\":\"…\"}" }`, and is then a `POST`; without it, a `GET`. Every rule above holds, and the host of the address must also be one the manifest names in `sends` and the user granted with the network, never `localhost` or `127.0.0.1`, which a manifest may not send to; otherwise `not_allowed`. The type is `application/json` only, the request may not set `content-type`, `x-http-method`, `x-http-method-override` or `x-method-override` among its headers, and the body must read as JSON and is text of 64 KiB at most, past it `too_large`. The body shares the time of the call. The decision is in [../decisions/sending.md](../decisions/sending.md).

**What `fetch` answers.** The status, the body, and in `headers` only the headers of the answer the request named in `answerHeaders`, by their names in lowercase: 16 names at most, each of lowercase letters, digits and hyphens and 64 characters at most, and never `set-cookie` or `set-cookie2`, which a plugin has no use for and which can carry what identifies the user; a request that breaks this is `not_allowed`. Of a header the server sends several times the first value is kept, and a name is matched whatever its case and given back in lowercase. A value past 256 characters, or with anything but visible ASCII and spaces, is left out, never cut, so a plugin reads a header as the server wrote it or not at all. A request that names none gets no `headers`, as before. The decision is in [../decisions/headers.md](../decisions/headers.md).

**What `read` reaches.** A path is `~/` and names with no `..`. It must be, as written, a granted path or under a granted folder; then links are followed, also a link at the granted path or above it, and the file they lead to must still be inside what that path leads to. A file outside it and a file that does not exist get the same `not_allowed`. Only a regular file is read, as text of 1 MiB at most. With `from`, `{ "path": "~/…", "from": 4096 }`, it reads a window of a file of any size instead: at most 1 MiB from that byte, without the bytes, three at most, that end a character begun before it, and without a character the window cuts at its end when it is a full 1 MiB, so the text is whole characters; a window past the end is empty, and any other byte that is not UTF-8, also an unfinished character at the end of the file, is `failed`. The decision is in [../decisions/windows.md](../decisions/windows.md).

**What `now` tells.** The seconds since 1970 in UTC, whole, and the offset of the local time of the Mac from UTC at that moment, summer time counted, read from the time zone of the system. The host reads the clock once when it starts a call to an export, and `now` tells that same moment however often the call asks, so the time stands still within a call and a plugin cannot time what the host does for it. It needs no permission, is linked to every module, and answers `failed` only when the clock is before 1970 or the local time cannot be read. The decision is in [../decisions/clock.md](../decisions/clock.md).

**Folders the user chooses.** A manifest may name, under `files`, `folders` the user picks: `{ "files": { "paths": [], "folders": [{ "name": "repository", "title": "Repository" }] } }`, 32 at most, each name a lowercase letter and then lowercase letters, digits and hyphens, 32 characters at most, never twice, and each title one plain line. The Plugins pane offers "Choose…" for each and sends `chooseFolder` with the path the panel of the system picked. The host follows every link in that path and keeps it only if it leads to a folder strictly under the home folder: the home folder itself is `wholeHome`, a folder outside it `outsideHome`, and a file or a path that does not exist `notAFolder`. It keeps where the path leads, written `~/…`, and refuses a read once the path kept, or a folder above it, has become a link, so a link put there later does not move the grant. Choosing and forgetting raise the generation of the plugin, throw its thread away and make its indicator stale. `read` and `list` take a path that starts with `@` and a name, `@repository/.git/HEAD`: the host puts the folder kept in place of the name and applies the rules above with that folder as the only granted path, so `..` is refused, a link that leads out of the folder is refused, and the host never tells the plugin where the folder is. A name with no folder chosen is `not_granted`. The decision is in [../decisions/folders.md](../decisions/folders.md).

**Settings.** A manifest may declare `settings`, eight at most: a `key` of a lowercase letter and then lowercase letters, digits and hyphens, 32 at most and never twice, a `title` and an optional `help` of one plain line each, and a `default` of one plain line of 256 characters at most, or empty. The Plugins pane draws a field per setting and sends `changeSetting` with what the user typed. The core keeps a value only for a declared key and only when it is 256 characters at most with no control character, no character that hides or reorders text and no separator of lines; otherwise it keeps the last value and says so with `pluginRefusedSetting`. An empty value, or one of spaces only, means the default, and so does such a value in the file; a value equal to the one kept changes nothing. Values are kept under `settings` of the plugin in the configuration file, as a list of `{ "key", "value" }`, dropped with the plugin, when a module stops declaring them, and when a value in the file breaks the rule. The host function `settings`, linked to every module, takes nothing and answers `{ "values": { "repositories": "…" } }`, every declared key with its value or its default. The values travel with each question, so a change reaches the next call, loads the module again, which forgets what it remembered, and makes its indicator stale. A plugin with the network and settings can send what the user types to its hosts, and the pane says so under the settings. A setting never widens what a plugin may reach: an address or a path built from one goes through the same checks as any other. The decision is in [../decisions/settings.md](../decisions/settings.md).

**What `list` reaches.** The same paths as `read`, checked the same way, when they lead to a folder: a path that is not a folder is `failed`. It answers with one level of the folder, sorted by name: each entry has its `name`, its `kind`, `file`, `folder` or `other`, the `size` of a file in bytes, and `modifiedSeconds`, when it last changed, in seconds since 1970. A link is `other` and is not followed. A name that is not UTF-8 is left out, and a folder of more than 4 096 entries is `too_large`. The decision is in [../decisions/listing.md](../decisions/listing.md).

In Rust the SDK wraps them: `blossom_plugin::network::get(url, headers)`, `blossom_plugin::network::get_answering(url, headers, names)`, `blossom_plugin::network::post(url, headers, content_type, body)`, `blossom_plugin::files::read_text(path)`, `blossom_plugin::files::read_window(path, from)`, `blossom_plugin::files::entries(path)`, `blossom_plugin::clock::now()` and `blossom_plugin::settings::values()` return the answer or the refusal. `blossom_plugin::text::line(text, length)` turns text a plugin read into one line the host accepts, or nothing: it keeps the printable ASCII characters, makes everything else a space, joins the spaces and cuts it to the length; a line it makes is plain to the host, which is never refused for it. A name in another script becomes spaces.

## Writing a plugin

The guide, from an empty folder to a module installed from settings, is [../plugins.md](../plugins.md). In short, a plugin is a crate that depends on `blossom-plugin`, and on little else, with `crate-type = ["cdylib"]`. It implements `Plugin` for a type that has a default value, and hands the type to the `plugin!` macro, which exports the four functions. The type must also be `Send`, because the macro keeps its value in a static. The value lives as long as the module stays loaded, so a plugin can remember things between calls; it starts again from its default when the module is loaded again. A host may load a module again at any time, and has to after a call that panicked or was cut off: the value was left in the middle of that call, and the SDK refuses every later call on it.

```rust
use blossom_plugin::{
    CONTRACT_VERSION, Contributions, Indicator, Permissions, Plugin, PluginManifest,
};

#[derive(Default)]
struct Tally {
    count: u32,
}

impl Plugin for Tally {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: "Tally".to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: Vec::new(),
                has_panel: false,
            },
            permissions: Permissions::default(),
            settings: Vec::new(),
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        Some(Indicator {
            label: "Tally".to_owned(),
            value: self.count.to_string(),
        })
    }
}

blossom_plugin::plugin!(Tally);
```

`describe` is the only method a plugin must write. Until the plugin writes them, `indicator` and `command` answer with nothing and `panel` fails, which a plugin that declares no panel never sees. `plugins/tally` is a complete example with the three contributions; build it with `cargo build --package blossom-tally --target wasm32-unknown-unknown`.

A plugin in another language exports the same four functions through the Extism kit of that language and follows the JSON Schema.

Every answer of a host function lands in the memory of the call, which has its limit. The SDK frees each answer as soon as it has read it, so a plugin can read many files in one call; the `host_fn` macro of the Rust kit of Extism does not, and a plugin that uses it runs out of memory after a few large reads. The functions that call the host, `clock`, `files`, `network` and `settings`, only exist when the SDK is built for WebAssembly.

## Sandbox

The host creates each plugin without WASI. A plugin can compute and read the time through `now`; it cannot start processes or draw a random number, and it reaches the network and files only through the three functions of Permissions, each of which refuses until the user granted it. Every capability a plugin gains later is a host function added on purpose, and a decision to record.

Extism is built without its own HTTP, so the function it offers a module for it always refuses. The host compiles a module each time it describes it and keeps no cache of compiled code on disk. It reads the module into memory first and hands the runtime those bytes, so what is described is what gets copied on adding.

## The Plugins pane

Settings lists every plugin of the folder, in the order of `plugins`, as the Agents pane lists adapters: the tile, the name and what the plugin asks for, a switch, and "Remove" while it is off or failed to load. Under a plugin that asks for a capability, each capability is a switch of its own, with every host or path it asks for written next to it and "Sends data to <host>" under a host it posts to, and a plugin that asks for both, or for the network and a folder, says that it could send what it reads to those hosts. Under it each setting has its title, a field with the default as its placeholder, its help, and "Not saved" with the rule when the core did not keep what was typed; and each folder it names has its title, the folder chosen or "No folder chosen", the sentence "Choosing a folder lets it read everything in it.", "Choose…", which opens the panel of the system on the home folder, and "Forget" once one is chosen; a pick the core refused says why under it. A switch is on while the plugin has any of that scope; a host or a path it asks for and was not granted, after its module came to ask for more, is marked as not granted yet, and turning the switch off and on grants what it asks now. A plugin that failed to load, or that failed its last call while it is on, says why in one sentence for each kind of failure, with the detail under it as the plugin or the file said it. "Add plugin" opens the panel of the system to pick a `.wasm` file, and a file that could not be added stays under the list with why, until the next one. Every control sends `managePlugin`; the app decides nothing. The words and the measures are in "Built choices" of [../design/tokens.md](../design/tokens.md).

## The plugin panel

The panel of a plugin is a form of the panel of the notch, `PanelForm::Plugin` with the identifier of its plugin, centered on the notch and 380 wide like peek. The registry keeps what it shows and the reducer keeps the two as one:

- **Opening.** `openPanel` opens it over nothing or over peek, which is where its indicator is; over a request, detail, the context menu, the command bar or first launch it changes nothing and asks nothing. The command bar opens it through its own entry, "Open its panel", see below. A command that answers with a panel shows it only over nothing or over its own panel; anywhere else the answer is dropped and the registry closes it. A panel shown by an answer has opened by itself, so it takes no key until the pointer arms it, as [../decisions/keys.md](../decisions/keys.md) says; one opened by `openPanel` has not.
- **Closing.** `closePanel`, `esc`, the pointer leaving it as it leaves peek, the command bar, the notch hiding, and the plugin being turned off or removed. Whatever closes the form closes the panel in the registry too, so a late answer opens nothing.
- **What it draws.** The first strip has the name of the plugin as its caption. The header is the tile of the plugin at 28, the title and the subtitle of the panel; while it loads, the name of the plugin and "Loading", and when the plugin did not answer, "Unavailable" and one sentence. Below it, only the four blocks: rows, chips, a code block and buttons. A button runs its command after the pause of an answer, so a double click that opened the panel does not also press a button. `↑` and `↓` select a button and `↩` runs it. The footer says "Described by a plugin".

The measures and the words are in "Built choices" of [../design/tokens.md](../design/tokens.md).

## The strip of indicators

Below the list of peek, under a hairline, one neutral chip per plugin that has an `indicator`: its label in secondary and its value in primary, at label size with tabular figures, wrapping onto more lines. A plugin with nothing to say, one that was not asked yet and one that is unavailable have no indicator in the snapshot, so they show no chip; without any chip there is no strip. A chip of a plugin that has a panel opens it with `openPanel`, with the pointer or VoiceOver; the keys of peek stay with its rows, so from the keyboard that panel opens from the command bar. The app starts the interval of its theme each time `pluginIndicatorRound` changes and reports `pluginIndicatorsAged` with that round when it ends; the core decides what that changes.

## The group of a plugin in the command bar

Each plugin that is loaded and on has a group of its own in the command bar, named after it and placed after "Waiting for you", in the order of the identifiers. The group lists its commands by their titles and, for a plugin that has a panel, "Open its panel", since a plugin with nothing to say in peek has no chip to open it from. Every result carries the tile of the plugin, and typing finds a result by the name of its plugin and its title. The rule is the core's: `CommandBar::project` lists the group, and running a result goes through `run_command` like any other.

- **A command** runs as if picked from the panel: the bar closes and the plugin is asked for that command, which makes its indicator stale; a panel it answers with opens over nothing, as The plugin panel says.
- **"Open its panel"** closes the bar and opens the panel of the plugin in its place, which keeps the keyboard of the bar as detail does.
- **What the host is told.** `tasks` reads the notch before and after the event, so a command of a plugin picked in the bar asks the plugin only when the bar offered it, as `run_command` checks.

## What is left

Nothing of the interface the bridge delivers. Every text of a plugin is one plain line within its limit, and the app draws it verbatim and clips it to its line. The clipboard is not a capability, see [../decisions/permissions.md](../decisions/permissions.md).

## Build note

The SDK cannot link a native test binary, because the Extism imports only exist inside a WASM host. Its crate disables unit tests and doc tests, and so does the sample. The sample compiles to nothing outside WASM, so a native build of the whole workspace still links.

A plugin is tested by loading it through the host. The tests of `crates/infrastructure` and of `crates/bridge` build the sample for `wasm32-unknown-unknown` themselves, with the cargo that runs them and its target folder, and load the module that comes out. They build it optimized, as a plugin is shipped, so that compiling it stays short in a test build of the core that runs many tests at once; the inspection is also tested on the unoptimized build, which a plugin author meets first. They work in folders of their own under the temporary folder of the system, never in Application Support. Modules that misbehave on purpose are written in the WebAssembly text format inside the tests. `rust-toolchain.toml` lists the target, so `bun run bootstrap` installs it.

Two tests in `crates/infrastructure/src/plugin/journey.rs` take a plugin through the running notch, with the real host and configuration store and a fake adapter: the sample from a file the user picks to its indicator in peek, asked again only once the app reports that it aged or a command ran, its commands and its panel, turned off and removed; and the probe, granted its folder, which fetches from a server of the test only between a grant of the network and its revocation.

The tests of the permissions load `crates/infrastructure/fixtures/probe` the same way, with a home folder they make under the temporary folder and a server of their own on `127.0.0.1`. No test reaches the network or the real home folder.

A plugin of its own is tested the same way with `sdks/harness`, from the tests of its crate: `LoadedPlugin::start` builds the package optimized for `wasm32-unknown-unknown`, puts it in a folder of plugins under the temporary folder and starts the real host with a home folder the test made, a `Recorded` network and a clock that stands still until `set_time` moves it; `ask` puts a question to it with the scope the test grants and returns the answer as the core reads it. The host takes the network and the clock as values, `ExtismPluginHost::reaching`: Blossom passes the internet and the clock of the Mac, through the vetting above, and the harness passes recorded answers, keeping the method, the type and the body of each request in `Recorded::sent`, which the host reaches only after the same check of the address against the grant and the same limit of 1 MiB. So the checks of the host run in the test of a plugin, and no test reaches the network.

`blossom_harness::conforms` puts a plugin through the same host with files and answers the harness builds: the rules, the scenarios and their limits are in [../decisions/conformance.md](../decisions/conformance.md). Its own tests load `plugins/tally`, which passes, and five plugins of `sdks/harness/fixtures` that must fail it: `blossom-leak` sends what it reads in an address, `blossom-poster` posts it to a host it does not name in `sends`, `blossom-stray` asks hosts it does not list, `blossom-steer` asks the host a setting names, `blossom-ticking` sends a hidden file of a folder the user chose only in 2100, and `blossom-stall` runs out of time with a slow server.
