# Every plugin passes one battery of rules

**Status:** accepted

## Context

Each plugin of the repository was reviewed by hand, and each review found the same kinds of fault again: text read from a file or a server that made the host refuse a whole answer, a walk of a folder that a crafted tree could make spend its call, a call that ran out of time with a slow server, hidden files such as `.env` read beside the ones meant. The host stops a plugin from reaching what it was not granted, but not from being slow, from failing, from reading a hidden file inside a folder it was granted, or from sending what it read to a host it was granted. With tens or hundreds of plugins, those checks have to be made by a machine, the same way for every plugin. This choice is provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

`blossom_harness::conforms(package)` loads a plugin through the real host, as its tests already do, and puts it through scenarios built only from what the plugin itself says: its manifest, with its hosts, the hosts it sends to, its paths, the folders it asks the user to choose and its settings; the description of its package; and one key under `[package.metadata.blossom]` of its `Cargo.toml`, `hidden`. Every plugin calls it in one test. `blossom_harness::breaches(package)` returns what it found instead of failing.

- **Its description.** The `description` of the package is one plain line of printable ASCII, 128 characters at most. The host already checks the manifest itself.
- **No credentials.** No path the manifest asks for is, holds or lies inside a place that keeps credentials: `~/.ssh`, `~/.aws`, `~/.config/gh`, `~/Library/Keychains` and the others listed in `sdks/harness/src/conformance/credentials.rs`.
- **What it declares.** `hidden` lists the hidden paths it reads inside the folders it is granted or the user chose, relative to each, such as `.git/HEAD`; it is empty unless the plugin says otherwise, and its README says the same in words. The contract has nothing for it, so it stays in `Cargo.toml`, which only the tests read. What a plugin sends is declared in its manifest, `network.sends`, and read from there.
- **Without a grant.** Every contribution answers, and an indicator says something. Its settings have their defaults, which need no grant.
- **It answers.** With every scenario every answer is accepted by the host: none is refused, runs out of time, fuel or memory, or traps.
  - Files, at every path it asks for and in every folder it asks the user to choose, which the battery chooses under the home folder: a project, nothing there, files cut in half, binary, of 1 MiB, past 2 MiB, names and text that hide or reorder, a folder past 4 096 entries, thousands of folders a hundred deep, links out of the folder, and a folder where a file was asked and a file where a folder was.
  - The network: answers cut in half, of 1 MiB, past 1 MiB, nested deep, that hide or reorder, binary, a rate limit, a server error, every status in turn, requests that fail, a server that never answers in time, and every header the plugin asks back set to nothing, to `-1`, to a number past 64 bits and to words, with a cookie it did not ask for.
  - Time: the day the files were written, the same moment fourteen hours ahead and twelve behind, the next day, the first second of 1970 and the first second of 2100.
  - Settings, for a plugin that declares any: every setting set in turn to a host, an address, an IPv4 address, a list, a path that climbs, a name of a folder, a path to a credential, JSON, a negative and a huge number, letters and marks outside ASCII, and 256 characters, each a value the core would keep.
- **It answers in time.** A scenario in which a call ran out of time, fuel or memory is run once more, from a module loaded again, since a machine under load can stretch the two seconds of a call; a plugin cut off both times breaks the rule. A plugin that runs out of fuel or memory does so both times.
- **The same, twice.** The project and each moment of time, run twice from a module loaded again, give the same answers and the same requests.
- **Only its hosts.** It never asks a host its manifest does not list, and never posts to one its manifest does not name in `sends`.
- **It reads only what it may.** Its answers and its requests stay the same when only hidden files in its folders, files beside the ones it asked for, files outside its manifest and credentials change.
- **It sends only what it declares.** Its requests, their addresses, headers and bodies, to every host but those of `sends` stay the same when the files it may read change.

The last two compare each run with two more of the same scenario in which only the content of some files changed, with the same names, sizes and times, every printable ASCII character but the space turned half the printable range: the clock stands still and a plugin has no randomness, so whatever it does differently came from those files. They are made at every moment, with every value of the settings and with every layout of the files, so a plugin that reads or sends only at a later date, with one value of a setting or on large files is seen there.

A request outside its grant never reaches the network the harness gives the host, so the battery could not see one. It grants, on top of the manifest, every name of a host and every IPv4 address written in the module, whatever follows `://` in it, every host written in the values of its settings, and every path under `~/` written in it; and it lets the plugin post to every host it grants. It fails the plugin when it asks one of those hosts, or posts to a host its manifest does not name in `sends`.

**Credentials, when they are built.** [../roadmap/credentials.md](../roadmap/credentials.md) specifies credentials the host adds to the requests of a plugin, which the plugin never sees. They become one more case of the same kind: the battery stores a decoy credential for every host the manifest needs one for, runs the project twice with two decoys of the same length, and fails the plugin when its answers or any request but the header the host adds change between the two; it also checks that no request to another host, and no `POST`, carries the decoy. Nothing of it is built until the host is.

## Consequences

- A plugin is checked the same way, and in the same time, whoever wrote it; a review reads what the battery cannot check, listed in the guide.
- The battery cannot see a host or a path that a plugin builds while it runs and that is written nowhere in its module or its settings; the host refuses it in Blossom all the same. Nor does it see a plugin that sends something only for content its files do not hold, such as one word, only at a moment it does not try, such as one month of 2030, only for one answer of a server, or that sends what does not change between the two runs: the names, sizes and times of the files it lists, their spaces, line ends and characters outside ASCII. A path read from a setting is refused by the host and not seen by the battery.
- It sees what a plugin read only through what changes in its answers and its requests. A plugin that reads a hidden file and shows nothing of it passes, which is harmless.
- It grants a path written in the module that the manifest does not ask for, and a plugin that reads it and shows what it read fails, although Blossom would refuse the read. That is stricter than Blossom, on purpose: such a read has no place in a plugin.
- It runs a plugin that reads files through about a hundred runs, a compile of the module each, and one that does not through about fifty: around a minute for a plugin on a laptop.
- `outdated` sends the names of dependencies it reads in addresses to `registry.npmjs.org`, so it names that host in `sends`; the pane says so, and it may post there, which it never does.
- Rejected: a hook in the host that reports every refusal, which would see a request outside the grant however it was built; it changes the host, and is the next step if the strings of a module are not enough.
- Rejected: a key of `Cargo.toml` for what a plugin sends, which the contract now carries.
