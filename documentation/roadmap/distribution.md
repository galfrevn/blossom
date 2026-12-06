# Phase 10: distribution

## Goal

Someone who is not a developer installs Blossom, and it keeps itself up to date.

## Constraint

This phase started without an Apple Developer ID: builds signed ad hoc and not notarized, which macOS blocks at their first launch until the user allows them in System Settings, and which the official Homebrew cask repository refuses. In December 2026 the maintainer joined the Apple Developer Program, and releases are now signed with a Developer ID and notarized; see [../decisions/signing.md](../decisions/signing.md). A downloaded release asks for one confirmation at its first launch, as every app from the internet does, and nothing in System Settings.

The maintainer chose, in December 2026: Homebrew as the way in, through a tap of the project; Apple silicon only, because the app carries the arm64 Bun that runs its adapters in `Contents/Helpers` and a second runtime for Intel is not worth its 94 MB; and the EdDSA key of Sparkle is the maintainer's alone. The rest of what this phase needed, the maintainer decided too; see "Decisions of the maintainer" at the end.

## State

Built: the release workflow, its rehearsal in pull requests, the checks of what it packs, signing with the Developer ID and notarizing, updates with Sparkle, the rule of where the app runs from, the text of the cask, the installation guide and the app icon. Done by the maintainer: the key of Sparkle, the environment `release` with its secrets, the certificate, the profile and the notary key. Not done yet, because only the maintainer can: the rule of tags, the repository of the tap and the first release; see "What only the maintainer does". Nothing here has run in a real release: what only the first release will tell is under "Known only after the first release".

## Scope

Release builds, the app icon, the update feed, a Homebrew tap and the installation instructions.

## Out of scope

The Mac App Store, and the official Homebrew cask repository. Intel Macs. Windows and Linux packages. Prereleases. Updating the cask from the workflow.

## Tasks

### The app icon

- Layers: the macOS app resources.
- Build the icon set from [../design/icon.png](../design/icon.png), as [../design/icon.md](../design/icon.md) says, and ship it in the bundle.
- Done when: Finder, the About pane and the dialog of the first launch show the icon at every size, and the source stays the only file edited by hand.
- Built. `apps/macos/resources/icon.icns` holds every size from 16 to 1024, `CFBundleIconFile` names it, and the About pane draws the icon of the bundle. Tested: the build; Finder, the About pane and the dialog of the first launch were not looked at yet.

### Release builds

- Layers: the repository workflows, the macOS app.
- Built. The maintainer starts `.github/workflows/release.yml` from the tab Actions of GitHub, Run workflow on `main`, with the version `<major>.<minor>.<patch>`; it builds the app in the configuration Release for Apple silicon, signs it with the Developer ID, has Apple notarize it, packs it and attaches it to a draft release; the maintainer checks the draft and publishes it. The version comes from one place, `MARKETING_VERSION` in `apps/macos/project.yml`, which the bundle, the tag, the name of the release, the archive and the feed all carry; `check` fails when the version given says another. Publishing the draft creates the tag `v<version>` on the commit the release was built from. How the workflow is split, what each job checks and where its secret lives is in "The release workflow" below.
- `bunx turbo run release --filter=@blossom/macos` builds the release app on a Mac as the workflow does: everything `build` needs, then `xcodebuild` in Release into `apps/macos/build/Build/Products/Release/Blossom.app`.
- A release build is the first one that reconciles the login items when it starts, see [../decisions/login.md](../decisions/login.md). That path has only run in tests. Check it by hand with the first build: with the switch "Open Blossom at login" on, Blossom appears in the login items of System Settings after a launch; removed there, it is back after the next launch; with the switch off it leaves and stays out. Note which status the system reports for the notarized app, and correct the decision if it is not what it assumes.
- Opening Blossom again while it runs opens the settings window, see [../product/notch.md](../product/notch.md). Check by hand with the first build: it opens from Spotlight and from Finder; after closing it with `⌘W` the app that was in front has the keyboard again, and `⌘Q` pressed then quits that app and not Blossom; opening Blossom again while settings is already open brings it to the front; after switching to another app while settings is open and opening Blossom again, `⌘W` gives the keyboard to that other app; and logging in with "Open Blossom at login" on does not open it by itself, also when the system reopens the apps of the last session.
- The virtual notch takes its height from the screen, see [../product/notch.md](../product/notch.md). Check by hand on a display without a notch: the ear and live end where the menu bar ends, with the menu bar shown and with it set to hide.
- Done when: running the workflow produces a release with one download that launches on a clean Mac after one confirmation, and the workflow needs no secret other than those of the environment `release`; the check of the login items above was done.

### The runtime and the packages of the adapters

- Layers: the macOS app resources, the repository workflows.
- The app carries the Bun that runs its adapters, `Contents/Helpers/bun`, and the packages, `Contents/Resources/adapters`; see [../decisions/packages.md](../decisions/packages.md). Xcode signs the runtime when it copies it, with the identity of the app, and the packages are resources sealed by the signature of the app. Nothing inside the app is written while it runs: packages of the catalog go next to the configuration file.
- Signed ad hoc, as every build of Xcode is, `codesign --verify --deep --strict` passes and the runtime starts. For a release, `notarize` signs the runtime again with the Developer ID, the hardened runtime and `apps/macos/signing/runtime.entitlements` of its own, so its entitlements stay off the app; see "Signing with a Developer ID and notarizing" below. It needed no other layout.
- Intel is out, by decision: the runtime of this machine is the one copied, arm64, and the release builds only arm64. Adding Intel later takes the runtime for x86_64 too, `@oven/bun-darwin-x64` of the same version, about 94 MB, joined with `lipo` or shipped as a second app. The cask says `depends_on arch: :arm64`, so Homebrew refuses an Intel Mac before downloading.
- Done when: a release build starts its adapters on a clean Apple silicon Mac with no Bun, and the notarized build passes `spctl --assess`.

### The release workflow

- Layers: the repository workflows, `scripts/release.ts`.
- Built. `.github/workflows/release.yml` starts by hand, `workflow_dispatch`, from the tab Actions, with one input, the version without its `v`, and runs seven jobs: `check` first, then `test` and `build` side by side, then four in a row, each needing the one before. No job holds a secret and a permission to write at once, and the two jobs that hold secrets, `notarize` and `sign`, run no code of the repository and none of its dependencies: building runs `bun install`, the build scripts of crates and the script phases of Xcode, any of which a compromised dependency could use to leave something behind on the runner, so no key reaches the job that builds. Every action is pinned by its SHA and listed in [../architecture/pipeline.md](../architecture/pipeline.md#actions-and-permissions), every checkout sets `persist-credentials: false`, the workflow gives `contents: read` unless a job says otherwise, and every value from the event reaches a shell through an environment variable, never pasted into the script.
- The checks that read files of the repository are `bun scripts/release.ts check` and `pack`, which a laptop runs the same way, with their tests in `scripts/tests/release.ts`.

| Job | Runner | Permissions | Secret | Checks, and fails when one does not hold |
|---|---|---|---|---|
| `check` | `ubuntu-24.04` | `contents: read` | none | It runs only from `main`, and stops when the tag `v<version>` already exists, read with `git ls-remote`. It checks out `main` with its whole history and every tag, `fetch-depth: 0`. `release.ts check v<version>`: the tag has the shape `v1.2.3`, with no leading zeros and nothing after, so a prerelease such as `v0.2.0-beta.1` stops here; `MARKETING_VERSION` is the tag without its `v`; the commit is on `main`, `git merge-base --is-ancestor HEAD origin/main`; `CURRENT_PROJECT_VERSION` is higher than in the last release, the nearest tag `v*` before this commit, `git describe --tags --abbrev=0 --match 'v*' HEAD^`, read with `git show <tag>:apps/macos/project.yml`, and the first release has none and passes; [../changelog.md](../changelog.md) has a section `## [1.2.3] - YYYY-MM-DD` with a real date that is not in the future, at least one line, and a link `[1.2.3]: ` at the end; `KEYS` in `crates/infrastructure/src/catalog/keys.rs` does not hold `MARKER`; `SUPublicEDKey` in `project.yml` is 32 bytes in base64, not the marker; and the version of Sparkle `project.yml` pins is the one the workflow downloads to sign. It reads files and asks git, so it needs no Mac and answers within a minute, before one is taken. It hands over the full SHA of the commit, the version and the SHA-256 of the notes. |
| `test` | `macos-26`, Xcode 26.5 | `contents: read` | none | Only in a release, not in a rehearsal. It checks out the SHA `check` saw and runs `lint`, `build` and `test` of every workspace, the adapters one task at a time as in CI. It runs beside `build`, and `notarize` needs both, so no key reaches a runner unless every check passed. |
| `build` | `macos-26`, Xcode 26.5 | `contents: read` | none | It checks out the SHA `check` saw, so a commit pushed to `main` meanwhile changes nothing. It builds the release app with `bunx turbo run release --filter=@blossom/macos` and runs `release.ts pack`, which packs it with `ditto -c -k --keepParent` into `Blossom-<version>.zip`, unpacks that archive into an empty folder and checks the app inside, not the one it built: `codesign --verify --deep --strict`; `lipo -archs` of the executable and of `Contents/Helpers/bun` says `arm64` and nothing else; `CFBundleShortVersionString` and `CFBundleVersion` are the version and the build of `project.yml`; and `Blossom --selftest` exits with 0, see [../architecture/pipeline.md](../architecture/pipeline.md#checking-a-built-app). It writes the feed with its one item, `appcast.xml`, the notes, `notes.md`, and `sums.txt`, the SHA-256 of the three. The notes must have the SHA-256 `check` handed over. It uploads the four files as the artifact `built` and hands over the SHA-256 of `sums.txt` as an output of the job, so an artifact replaced between two jobs, sums included, stops the next one. It uploads the entitlements and the profile of `apps/macos/signing` the same way, as the artifact `signing` with its own sums. |
| `notarize` | `macos-26`, Xcode 26.5 | `contents: read` | The certificate and the notary key, from the environment `release` | It checks out nothing. It checks both artifacts against the sums of `build`, signs the app with the Developer ID from the inside out in a keychain it deletes in the same step, has Apple notarize it and staples the ticket, and uploads the stapled app as the artifact `notarized`; see "Signing with a Developer ID and notarizing" below. |
| `verify` | `macos-26`, Xcode 26.5 | `contents: read` | none | It checks out the SHA `check` saw, checks `notarized` against the sum `notarize` handed over and runs `release.ts pack` on that app, as `build` does; then `spctl`, `stapler validate` and `codesign --display` check the app of the archive it made, and it uploads the archive, the feed, the notes and their sums as the artifact `release`. |
| `sign` | `macos-26` | `contents: read` | `SPARKLE_PRIVATE_KEY`, from the environment `release` | It checks out nothing. It downloads the artifact `release` and checks `sums.txt` against the output of `verify`, then every file against `sums.txt`. It downloads `Sparkle-2.10.1.tar.xz` from the releases of Sparkle on GitHub, checks it against the SHA-256 written in the workflow, and takes `bin/sign_update` from it. It pipes the key to `sign_update --ed-key-file - -p`, so the key is never written to a file, and hands over the signature and the length of the archive, and nothing else. |
| `publish` | `ubuntu-24.04` | `contents: write` | none | It checks out nothing and runs no code of the repository. It checks the sums as `sign` does, and that the tag `v<version>` still does not exist. The signature must be 88 characters of base64 and the length a number that the feed already says; it puts the signature in its one empty place in the feed with `sed`. It creates the release as a draft on the SHA of `check`, `gh release create v<version> --draft --target <sha>`, named "Blossom <version>", with the notes as its text, uploads the archive and the feed, downloads both again from the draft and compares them with the sums and with the feed it wrote. It stops there: the maintainer publishes the draft, and GitHub creates the tag then. A failure at any step leaves at most a draft, never a published release or a tag. |

- **A rehearsal in pull requests.** The same workflow runs on a pull request that changes `release.yml`, the action `.github/actions/setup` it uses, `scripts/release.ts`, `apps/macos/project.yml`, `apps/macos/package.json` or a file of `apps/macos/signing`. `check` runs `release.ts check` without a tag, which skips the tag, the history, the dated section and the keys and says so, takes the notes from the dated section of the version or else from Unreleased; `build` builds, packs, checks and uploads exactly as for a release. `test` does not start: CI runs the same `lint`, `build` and `test` on the same pull request, for what the change can break, and a second copy held a Mac for 82 to 95 minutes each time, also for every pull request that adds an adapter, since it changes `apps/macos/package.json`. `notarize`, `verify`, `sign` and `publish` do not start either, so a pull request never reaches the environment, a key or a token that writes; signing with the Developer ID first runs in a release. `bun scripts/release.ts pack apps/macos/build/Build/Products/Release/Blossom.app <folder>` does the same on a Mac.
- **Side by side.** `test` and `build` both wait only for `check`, so a release takes as long as the slower of the two and not their sum. In December 2026, when one job ran the checks and `build` waited for it, six rehearsals took 82 to 95 minutes for the checks and then 30 to 51 for `build`; the two side by side have not been measured, and `test` as a job of its own first runs in a release. Every job has a `timeout-minutes` well above what it took then, so one that hangs stops there and not at the six hours GitHub allows, and turbo streams its logs, `TURBO_LOG_ORDER=stream`, so the last lines of a job that stopped name the task that was running.
- **Runner and Xcode.** The release builds on `macos-26` with `DEVELOPER_DIR=/Applications/Xcode_26.5.app/Contents/Developer`, the runner and Xcode the `macos` job of CI builds and tests with, both pinned there too; never `macos-latest` or the default Xcode of an image, which move without a change here. Moving them is one change to both workflows and to [../architecture/pipeline.md](../architecture/pipeline.md).
- **Building needs no secret.** `CODE_SIGN_IDENTITY` is `-` in `project.yml`, and `codesign` signs ad hoc with it inside the runner that builds. The certificate reaches only `notarize`.
- **The keys** live only as secrets of the GitHub environment `release`, which the maintainer created with themselves as the required reviewer and with deployments allowed only from the branch `main`: `SPARKLE_PRIVATE_KEY`, and the five of Apple listed under "Signing with a Developer ID and notarizing". Only `notarize` and `sign` name the environment, so each waits for the maintainer's approval before a key reaches a runner, and a workflow started from another branch or a pull request never sees one. The public half of the key of Sparkle goes into `project.yml` as `SUPublicEDKey`.
- **Who can start a release.** Anyone with write access can run the workflow, and nothing it does reaches a key without the maintainer: a release needs them three times, to approve `notarize`, to approve `sign` and to publish the draft. A ruleset of the repository lets only the maintainer create, move or delete tags `v*`, so publishing, which creates the tag, is theirs too.
- **Artifacts between jobs** go through `actions/upload-artifact` and `actions/download-artifact`, pinned in the table of [../architecture/pipeline.md](../architecture/pipeline.md#actions-and-permissions).
- **One archive.** The release publishes one `Blossom-<version>.zip`, made with `ditto -c -k --keepParent` so the signature, the stapled ticket and the attributes survive, and the cask and the feed both point to it; see "The archive" below for why not a disk image.
- **Notes.** The text of a release, on GitHub, in the feed and in the dialog of Sparkle, is the section of the version in [../changelog.md](../changelog.md), and nothing else writes it. A version without its dated section fails in `check`, before anything is built. The feed carries it as Markdown, `sparkle:format="markdown"`, which Sparkle 2.10 renders; links in a section of a release must be whole addresses, since a path relative to `documentation/` leads nowhere on GitHub or in Sparkle.
- **The feed** has one item, the release it belongs to: `sparkle:version` is `CURRENT_PROJECT_VERSION`, the number Sparkle compares, `sparkle:shortVersionString` the version, `sparkle:minimumSystemVersion` the deployment target of `project.yml`, `sparkle:hardwareRequirements` `arm64`, and the enclosure the archive of that release with its length and signature. The address of the archive is the address of the feed with `latest/download/appcast.xml` replaced by `download/v<version>/Blossom-<version>.zip`, so the two cannot name different repositories.
- **The tap.** The cask is not updated by this workflow: writing to another repository needs a token, and the job that has the token would hold a secret and write at once. The maintainer updates the version and the `sha256` of the cask by hand after publishing, from the digest GitHub shows for the archive. A job of its own, with a token limited to the tap and nothing else, can do it later.
- Done when: a run on `main` for a version with its section in the changelog produces a draft with the archive and the feed, which the maintainer publishes; a run from another branch, a version already released, a version that is not the bundle's, a version without a dated section, a release with the marker of a key, a build whose `--selftest` fails and an app the notary does not accept each stop before anything is uploaded; only `notarize` and `sign` name the environment `release`, and they check out nothing; and the logs show no secret. The rehearsal of a pull request passes; a release has not been run.

#### Apple silicon only

- `crates/bridge/xcframework.sh` builds the core for arm64 and x86_64 and joins both. `project.yml` sets `ARCHS: arm64` for the configuration Release of the whole project, so the linker takes only the arm64 slice of the static library of the core, and `lipo -archs` of the executable says `arm64` alone. The x86_64 slice stays in the xcframework: a contributor on an Intel Mac still builds and runs Blossom from source in Debug, with the Bun of that Mac as the runtime, and the release never links it.
- Sparkle comes as a framework already built for both architectures, and `codesign` seals it as it is; the check of `lipo` covers the executable of the app and the runtime, not the frameworks inside.

### Updates

- Layers: platform, application, bridge, presentation, the repository workflows.
- Built. Sparkle 2.10.1, pinned with `exactVersion` in `project.yml`, verifies each update with its own EdDSA signature, which needs no Apple account. `SUFeedURL` is `https://github.com/galfrevn/blossom/releases/latest/download/appcast.xml`, the feed of the latest published release, and `SUPublicEDKey` holds the public half of the maintainer's key; a fork that has not set its own keeps the marker `the-public-key-of-the-maintainer-goes-here`, with which a build never checks.
- **Who decides.** The app reports to the core, once at launch, the signal `UpdateConditionsReported`: whether it is a release build, the key its `Info.plist` holds, and where it runs from, below. The core decides, in `UpdateConditions::refusal` in `crates/application/src/updates`: a Debug build never checks, a build whose key is the marker never checks, and an app that cannot be replaced never checks. The snapshot says `updates`: nothing until the app reported, allowed with whether to check automatically, which is the preference "Check for updates automatically", or refused with the reason. `Updater`, in `apps/macos/sources/platform/updates`, starts Sparkle only once the snapshot allows it and gives it the preference each time it changes; a refused or Debug build never starts it, so it never contacts the network.
- **The About pane** offers "Check for Updates…" while updates are allowed, and in its place, while they are refused, one sentence through the String Catalog: a development build "does not update itself", a build without the key "has no key to check updates with", and the two below for where it runs from.
- **What Sparkle asks and when.** Automatic checks follow the preference, off by default, once a day; "Check for Updates…" checks at once. Each check is one request for the feed to github.com, which redirects to its servers for release assets; Sparkle sends no profile of the system, since `SUEnableSystemProfiling` is not set. When the user accepts an update, it downloads the archive from the same release. See [../privacy.md](../privacy.md#every-connection-it-can-make).
- **A scheduled update** found while Blossom is not the active app shows its window behind the other apps without taking the keyboard; found within seconds of launch, Sparkle brings it to the front. Sparkle logs once that a background app should use gentle reminders, a badge or a toast of its own; Blossom has none yet.
- The private key is the maintainer's. It lives in the secrets of the environment `release`, in the Keychain of their Mac, and nowhere else; never in the repository, a log or a build artifact.
- Sparkle 2.10.1 installs an update that passes either the EdDSA signature against the old app's key or the old app's designated requirement, and refuses one that passes EdDSA only when its code signature is invalid. Read in its source and checked with `codesign --verify -R` on two builds signed ad hoc, not with Sparkle itself, so it is still confirmed with the first two releases, before the feed is announced. A release signed with the Developer ID has a designated requirement that names the team, so the certificate can pass the second check too; see "Sparkle" under "Signing with a Developer ID and notarizing".
- Installed with Homebrew, the app updates itself too, and the cask says `auto_updates true`, so `brew upgrade` leaves it to Sparkle unless asked with `--greedy`. One way of updating for everyone keeps one path to test, and Sparkle checks a signature that only the maintainer can make, where the cask checks a sum written in the tap. Homebrew then lists an older version than the one that runs until the cask is updated, which is how it treats every app that updates itself.
- Done when: a build of one version finds, verifies and installs the next from the feed; a build with a wrong signature is refused; with automatic checks off, nothing contacts the network. Tested: the rule of the core, the facts of the platform and the About pane in a window; the rest waits for two releases.

### Where the app runs from

- Layers: platform, application, presentation.
- An app that macOS has not seen moved by the user, opened while it still carries the quarantine of its download, runs from a random read-only copy, App Translocation. An app opened from a disk image runs from a read-only volume. An app in a folder the user cannot write cannot be replaced either. In all three, Sparkle can find an update and then cannot put it in place.
- Built. **The facts come from the platform**, `ApplicationPlace` in `apps/macos/sources/platform/updates/place.swift`, which knows the bundle and the file system and decides nothing: whether the path of the bundle has a folder `AppTranslocation`, whether its volume is mounted read only, the flag `MNT_RDONLY` of `statfs`, and whether the user may write the folder that holds it.
- The specification first named `volumeIsReadOnlyKey` of the URL of the bundle. Tried in December 2026 on macOS 26.3: it says true for a disk image mounted read only, as `statfs` does, and false for the sealed volume of the system, which `statfs` and `mount` report read only. `statfs` is the one that tells both.
- **The rule lives in the core**: with any of the three, updates cannot be installed from there. The state says so with the reason, and the About pane neither checks nor offers an update; it says, instead of the button: "Blossom cannot update itself from where it is. Move it to the Applications folder, open it from there, and check again." For a folder the user cannot write: "Blossom cannot update itself in this folder. Move it to a folder you can change, such as Applications." Automatic checks stay off while it holds, so nothing contacts the network for an update that could not be installed.
- **Under Homebrew it matters less**: `brew install` puts the app in `/Applications`, which the user can write. Whether a cask install still runs translocated at its first launch, before the user confirms it and the quarantine is cleared, is to be checked by hand with the first release; the rule above covers it either way.
- Done when: a test of the reducer shows each of the three facts turning updates off with its reason, `crates/application/src/updates/tests.rs`; a test of the platform reads each fact from a real folder, `apps/macos/tests/place.swift`; a test mounts the About pane in a window and clicks down its trailing edge, `apps/macos/tests/about.swift`; by hand, the app opened from the archive in Downloads shows the sentence, and the same app moved to Applications offers to check.

### A Homebrew tap

- Layers: a separate repository for the tap, `galfrevn/homebrew-blossom`, which the maintainer creates.
- `brew install galfrevn/blossom/blossom` installs the release build into `/Applications`. The cask names the archive of the release by its version and its `sha256`, says `depends_on arch: :arm64` and `depends_on macos: ">= :sonoma"`, the deployment target of `project.yml`, and `auto_updates true`, and its caveats say that `brew uninstall` removes only the app.
- **Taking everything out.** `brew uninstall --zap` runs the `zap` of the cask. An uninstall mode of the app itself, `Blossom --uninstall`, says what it will remove before it removes it; see [../decisions/removal.md](../decisions/removal.md). The caveats point to it, and the `zap` stays a list of paths Homebrew moves to the Trash, kept short and owned by Blossom alone: never the files of the tools whose hooks Blossom wrote, which only the app knows how to edit. The folder of its data holds the backups `--uninstall` keeps on purpose, so the `zap` trashes it rather than deleting it: they stay in the Trash until it is emptied. The other three paths are what Sparkle and the system write for the bundle identifier, `dev.blossom.macos`: its defaults, where Sparkle keeps the time of its last check, the cache it downloads updates into, and the storage of its web requests.
- The cask, `Casks/blossom.rb` in the tap, ready to paste once the first release is published, with the version and the sum of that release:

```ruby
cask "blossom" do
  version "0.1.0"
  sha256 "the sha256 of Blossom-0.1.0.zip, from the release"

  url "https://github.com/galfrevn/blossom/releases/download/v#{version}/Blossom-#{version}.zip"
  name "Blossom"
  desc "Control center for AI coding agents in the notch"
  homepage "https://github.com/galfrevn/blossom"

  auto_updates true
  depends_on arch: :arm64
  depends_on macos: ">= :sonoma"

  app "Blossom.app"

  uninstall quit: "dev.blossom.macos"

  zap trash: [
    "~/Library/Application Support/Blossom",
    "~/Library/Caches/dev.blossom.macos",
    "~/Library/HTTPStorages/dev.blossom.macos",
    "~/Library/Preferences/dev.blossom.macos.plist",
  ]

  caveats <<~EOS
    brew uninstall removes only the app. To take out the hooks Blossom wrote into
    the configuration of your agents, its data and its tokens, quit Blossom and run
    this before uninstalling:
      /Applications/Blossom.app/Contents/MacOS/Blossom --uninstall
  EOS
end
```

- Done when: `brew install` from the tap puts Blossom in Applications, and the caveats are shown at the end.

### Signing with a Developer ID and notarizing

- Layers: the repository workflows, `apps/macos/signing`.
- Built. Every release is signed with the Developer ID of the maintainer's team, `7DTXTY5KKV`, with the hardened runtime, notarized by Apple and stapled. Every other build, on a Mac, in CI and in the job `build`, stays signed ad hoc: only `notarize` signs with the certificate, and it runs no code of the repository.

What it changed, against the builds signed ad hoc before it:

| | Signed ad hoc | With the Developer ID |
|---|---|---|
| First launch | Blocked; the user allowed it once in Privacy and Security, after `brew install` too | One confirmation that the app was downloaded from the internet; nothing in System Settings |
| What is published | One archive, `.zip`, and the feed | The same `.zip`, holding the app signed with the Developer ID, notarized and stapled, and the feed |
| Jobs | `check`, `build`, `sign`, `publish` | The same four, with `notarize` and `verify` between `build` and `sign` |
| Secrets of the environment `release` | `SPARKLE_PRIVATE_KEY` | The same, and five for Apple, below |
| Homebrew | A tap of the project; the official repository refuses it | The tap, without the caveat of the first launch; the official repository becomes possible, by its own rules of notability |
| Updates | Sparkle, by its EdDSA signature | The same; see "Sparkle" below |
| Tokens of plugins | Kept by no build, see [signin.md](signin.md#the-keychain-of-an-ad-hoc-build) | Kept by a release, through the keychain group below |

**Why only `notarize` turns on the hardened runtime.** The specification first turned it on in the Release build too, still signed ad hoc, so that every rehearsal would run `--selftest` under it. Tried in December 2026 on macOS 26: an executable signed ad hoc with the hardened runtime refuses a library signed ad hoc, "mapping process and mapped file (non-platform) have different Team IDs", so that build would not start with Sparkle inside. Library validation needs one team on both sides, which only the certificate gives. So `build` signs ad hoc as before, and `verify` runs `--selftest` on what `notarize` signed.

**The jobs.** Signing with the Developer ID is a job of its own, `notarize`, not steps added to `sign`. It holds the certificate and the notary key; `sign` keeps only the key of Sparkle. A job that leaks gives away one kind of key, not all three, and the archive Sparkle signs is the one Apple already notarized. `notarize` follows the rule of `sign`: it names the environment `release`, checks out nothing, runs no code of the repository and writes nothing. Since `notarize` runs nothing of the app it signed, a job without secrets, `verify`, checks it:

| Job | Needs | Secrets | Does |
|---|---|---|---|
| `check` | | none | As before. |
| `test` | `check` | none | `lint`, `build` and `test` of every workspace, beside `build`. |
| `build` | `check` | none | As before, and uploads the archive as the artifact `built`. It also copies `application.entitlements`, `runtime.entitlements` and `developer.provisionprofile` of `apps/macos/signing` with a `sums.txt` of the three, uploads them as the artifact `signing` and hands over the SHA-256 of that `sums.txt`. |
| `notarize` | `build`, `test` | the certificate and its password, the notary key and its two identifiers | Checks both artifacts against the sums `build` handed over. Unpacks the archive. In one step, makes a keychain in `$RUNNER_TEMP` with a random password, puts it in the search list, imports the intermediate authority "Developer ID Certification Authority" G2, downloaded from apple.com and checked against the SHA-256 written in the workflow, and the certificate; signs from the inside out, below; and deletes the keychain and the files when the step ends, whatever happened. Sends a `.zip` of the app to the notary, `xcrun notarytool submit --key <file> --key-id <identifier> --issuer <issuer> --wait`, and fails unless the answer is Accepted, printing `xcrun notarytool log` when the notary took the submission and what it answered when it took none; the key is written to a file only for that step. Staples the ticket to the app, `xcrun stapler staple`, packs it with `ditto` into `Blossom.zip`, since an artifact keeps neither the links inside a framework nor the permissions of a file, and uploads it as `notarized`, with its SHA-256 as an output. |
| `verify` | `check`, `notarize` | none | Checks out the commit, downloads `notarized`, checks its sum and runs `release.ts pack` on the app inside, which packs it again, unpacks it and checks it as `build` does, `--selftest` included, and writes the feed, the notes and the sums for `sign` and `publish`; the notes must have the SHA-256 `check` handed over. Then it unpacks the archive it made, the one that ships, and checks that app: `spctl --assess --type execute -vv` prints `accepted` and `source=Notarized Developer ID`, `xcrun stapler validate` passes, and `codesign --display` shows the team of `application.entitlements` and the flag `runtime` on the app, the runtime, `Sparkle.framework` and the four pieces inside it. It uploads the archive, the feed, the notes and the sums as `release`. |
| `sign` | `verify` | `SPARKLE_PRIVATE_KEY` | As before, on what `verify` hands over. |
| `publish` | `check`, `verify`, `sign` | none | As before. |

**Signing from the inside out.** `codesign --force --timestamp --options runtime --sign <identity>`, each nested piece of code before what contains it, since signing a bundle seals the signatures inside it ([placing content in a bundle](https://developer.apple.com/documentation/xcode/embedding-nonstandard-code-structures-in-a-bundle)). `--options runtime` turns on the [hardened runtime](https://developer.apple.com/documentation/security/hardened-runtime), which notarization requires, and `--timestamp` a secure timestamp, which it requires too ([notarizing macOS software](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)). The release app holds seven pieces of code, read from a Release build in December 2026, and nothing else is Mach-O:

| Code | Entitlements | Why |
|---|---|---|
| `Contents/Frameworks/Sparkle.framework/Versions/B/XPCServices/Installer.xpc`, `Downloader.xpc` with `--preserve-metadata=entitlements`, `Autoupdate`, `Updater.app`, then `Sparkle.framework` | Their own | Sparkle ships them signed ad hoc with the hardened runtime; each is signed again with the identity of the app, in the order and with the options of [Sparkle's guide to code signing](https://sparkle-project.org/documentation/sandboxing/). The two XPC services serve sandboxed apps; Blossom is not sandboxed, and keeps them signed rather than taking them out, so the app `notarize` signs is the one `build` checked. |
| `Contents/Helpers/bun`, keeping its identifier `dev.blossom.macos.runtime` | `runtime.entitlements`: `com.apple.security.cs.allow-jit`, `allow-unsigned-executable-memory`, `disable-executable-page-protection`, `disable-library-validation`, `allow-dyld-environment-variables` | The five Bun's own signature carries, read with `codesign -d --entitlements -` on Bun 1.4.5; its JavaScript engine compiles at run time. Each one is to be dropped when the adapters run without it (*to verify*). |
| The bundle, `Contents/MacOS/Blossom`, with `Contents/embedded.provisionprofile` put in place first | `application.entitlements`: the two below, and the keychain group of "The Keychain" | The core compiles WebAssembly at run time: wasmtime 49 maps memory, writes the code and then makes it executable with `mprotect`, without `MAP_JIT` (*source*: `wasmtime-49.0.7/src/runtime/vm/sys/unix/mmap.rs`). Under the hardened runtime that takes [`com.apple.security.cs.allow-unsigned-executable-memory`](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.allow-unsigned-executable-memory). A jump to Terminal, iTerm2 or Ghostty sends them Apple Events, which under the hardened runtime takes [`com.apple.security.automation.apple-events`](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.automation.apple-events), with `NSAppleEventsUsageDescription`, already in `project.yml`, as the sentence of the dialog; see [../decisions/jumping.md](../decisions/jumping.md). |

- Nothing else needs an entitlement: the adapters are packages of JavaScript in `Contents/Resources/adapters`, sealed by the signature of the app and run by the runtime, and the processes Blossom starts, the runtime, an adapter of the user's own, `gh`, carry their own signatures. The hardened runtime limits what is loaded into Blossom's own process, not what it launches.
- The files live in `apps/macos/signing`, outside `apps/macos/resources`, whose every file Xcode copies into the bundle. No build of Xcode uses them: a Debug or Release build signed ad hoc keeps no entitlement, as before.
- **Tried before the first release**, in December 2026 on macOS 26: a Release build, packed and unpacked with `ditto` as the workflow does, signed on the maintainer's Mac with the commands of `notarize` and the real certificate. `codesign --verify --deep --strict` passes; `Blossom --selftest` passes, which starts the runtime and compiles the engine of JavaScript in wasmtime, so `allow-unsigned-executable-memory` is enough and the profile authorizes the keychain group, or the app would not start; the seven pieces show the team and the flag `runtime`; and `spctl` rejects it as `Unnotarized Developer ID`, the one step left to the notary. Not tried there: the notary, stapling, and the runner.

**The Keychain.** With a Developer ID, the data protection keychain that `apps/macos/sources/platform/keychain/keychain.swift` uses needs an access group, and "These entitlements must be authorized by a provisioning profile" ([TN3137](https://developer.apple.com/documentation/technotes/tn3137-on-mac-keychains)). So `application.entitlements` also holds [`keychain-access-groups`](https://developer.apple.com/documentation/bundleresources/entitlements/keychain-access-groups) with `7DTXTY5KKV.dev.blossom.macos`, `com.apple.application-identifier` with the same value and `com.apple.developer.team-identifier`, and the app carries the profile of type Developer ID for the App ID `dev.blossom.macos`, `apps/macos/signing/developer.provisionprofile`, as `Contents/embedded.provisionprofile`. The profile allows `7DTXTY5KKV.*` as groups and holds no secret. It is tied to the certificate: when the certificate expires, on 4 January 2028, a new profile is made with the new one. `keychain.swift` names no group, so its items go to the first group of the entitlement. That a token pasted in one release is read by the next is *to verify* with the first two releases; if it is not, the alternative is the file-based keychain that [signin.md](signin.md#the-way-that-works-the-file-based-keychain-and-a-new-paste-after-an-update) describes. A Debug build signed ad hoc keeps no token, as before.

**The archive.** It stays one `.zip`. A ticket cannot be stapled to a `.zip`; it is stapled to the app, and the app is packed again, which `verify` does. Sparkle and the cask both read the `.zip`, so a disk image would only add a window to drag the app from. It can come later as a second download for the page of the release, notarized and stapled on its own, without changing the feed or the cask.

**Sparkle.** It keeps checking the EdDSA signature. With a Developer ID it also accepts an update whose app satisfies the designated requirement of the running one, which makes the certificate a second key that can deliver an update (*source*: [signin.md](signin.md), "Sparkle would gain a second key"). Whether Sparkle 2.10.1 can be told to require EdDSA always is *to verify*; until then the certificate is guarded like the key of Sparkle, in the same environment. The first notarized release reaches builds signed ad hoc, if any is installed, through EdDSA alone.

**The cask and the first launch.** The caveat of the first launch is gone: macOS asks once whether to open an app downloaded from the internet, and Homebrew's quarantine leads to that same question. The caveat about `--uninstall` stays.

**Secrets of the environment `release`** for Apple, set by the maintainer in December 2026, read only by `notarize`:

| Secret | Holds |
|---|---|
| `DEVELOPER_ID_CERTIFICATE` | The certificate "Developer ID Application" with its private key, exported as `.p12`, in base64 |
| `DEVELOPER_ID_CERTIFICATE_PASSWORD` | The password of that `.p12` |
| `NOTARY_KEY` | The text of the `.p8` of the API key of App Store Connect |
| `NOTARY_KEY_IDENTIFIER` | Its key identifier |
| `NOTARY_ISSUER` | The issuer identifier of the team |

The team identifier is not a secret: it is in `application.entitlements`, where `verify` reads it to compare.

- Done when: a release produces a draft whose app `spctl --assess` accepts as Notarized Developer ID, opens on a clean Mac after one confirmation, runs a plugin and a plugin in JavaScript, starts its adapters, and keeps a token across an update; and `sign` still never sees the certificate, nor `notarize` the key of Sparkle. Tried by hand: everything up to the notary, above; the rest waits for the first release.

### Installing, explained

- Layers: documentation.
- Built: [../installation.md](../installation.md) gives the three ways in, the tap, the download and building from source, with what the first launch asks, then updating and removing. The README points to it.
- Done when: someone who never used Blossom gets from the README to a tile in the notch without help.

## What only the maintainer does

In order. The first four happen once, before the first release; the commands run from the root of a clean checkout of `main` with `gh` signed in as the maintainer.

1. **Make the key of Sparkle.** Build once, `bun run build`, so Xcode fetches Sparkle 2.10.1, whose tools land in `apps/macos/build/SourcePackages/artifacts/sparkle/Sparkle/bin`. Then:

   ```sh
   tools=apps/macos/build/SourcePackages/artifacts/sparkle/Sparkle/bin
   "$tools/generate_keys" --account blossom
   "$tools/generate_keys" --account blossom -x ~/Documents/blossom-sparkle.key
   ```

   The first command keeps the private key in the login Keychain and prints the public half; the second writes the private key to a file for the secret below, outside the repository. Keep a copy in a password manager: a lost key means every installed Blossom can never update again.
2. **Paste the public half.** In `apps/macos/project.yml`, replace `the-public-key-of-the-maintainer-goes-here` in `SUPublicEDKey` with the 44 characters `generate_keys` printed, and merge it in a pull request. From then on a release build checks for updates; `check` fails on the marker until this is done, and on the marker of `keys.rs` until the catalog is set up, see [catalog.md](catalog.md#what-only-the-maintainer-does).
3. **Create the environment `release` and its secret.** The maintainer is its one reviewer, may approve their own run, and only the branch `main` may deploy to it:

   ```sh
   maintainer=$(gh api user --jq .id)
   gh api --method PUT repos/galfrevn/blossom/environments/release --input - <<EOF
   {"reviewers":[{"type":"User","id":$maintainer}],"prevent_self_review":false,"deployment_branch_policy":{"protected_branches":false,"custom_branch_policies":true}}
   EOF
   gh api --method POST repos/galfrevn/blossom/environments/release/deployment-branch-policies -f name=main -f type=branch
   gh secret set SPARKLE_PRIVATE_KEY --env release --repo galfrevn/blossom < ~/Documents/blossom-sparkle.key
   rm -P ~/Documents/blossom-sparkle.key
   ```

   The same rule on the web: Settings, Environments, `release`, Deployment branches and tags, Add deployment branch or tag rule, Ref type Branch, `main`. The environment was first made for tags `v*`, when a pushed tag started a release; that rule is removed there too.
4. **Keep tags `v*` to the maintainer.** A ruleset lets only administrators of the repository create, move or delete them:

   ```sh
   gh api --method POST repos/galfrevn/blossom/rulesets --input - <<'EOF'
   {"name":"release tags","target":"tag","enforcement":"active","conditions":{"ref_name":{"include":["refs/tags/v*"],"exclude":[]}},"rules":[{"type":"creation"},{"type":"update"},{"type":"deletion"}],"bypass_actors":[{"actor_id":5,"actor_type":"RepositoryRole","bypass_mode":"always"}]}
   EOF
   ```

   `actor_id` 5 is the role Admin.
5. **Create the tap.** `gh repo create galfrevn/homebrew-blossom --public --description "Homebrew tap of Blossom"`, then in a clone of it, `Casks/blossom.rb` with the text under "A Homebrew tap", committed after step 6 fills in the version and the sum.
6. **Make a release**, all of it on the web of GitHub.
   1. In one pull request: raise `MARKETING_VERSION` and `CURRENT_PROJECT_VERSION` in `apps/macos/project.yml`, `0.1.0` and `1` for the first; in [../changelog.md](../changelog.md), rename `## [Unreleased]` to `## [0.1.0] - YYYY-MM-DD` with the day of the release, rewrite its links as whole addresses, add an empty `## [Unreleased]` above it, and at the end set `[Unreleased]: https://github.com/galfrevn/blossom/compare/v0.1.0...HEAD` and add `[0.1.0]: https://github.com/galfrevn/blossom/releases/tag/v0.1.0`. Its rehearsal must pass. Merge it.
   2. Start it: Actions, `release`, Run workflow, branch `main`, the version `0.1.0`, Run workflow.
   3. Follow the run. When `check`, `test` and `build` pass, `notarize` waits, and when `verify` passes, `sign` waits: approve each with Review deployments, `release`, Approve and deploy.
   4. Check the draft: on Releases, the draft "Blossom 0.1.0", download `Blossom-0.1.0.zip`, open the app from it and confirm the one question macOS asks, and go through "Release builds", "Where the app runs from" and step 25 of [checks.md](checks.md).
   5. Publish it: edit the draft, keep "Set as the latest release", Publish release. GitHub creates the tag `v0.1.0` on the commit it was built from, and `https://github.com/galfrevn/blossom/releases/latest/download/appcast.xml` now serves its feed.
   6. Update the cask: in the tap, set `version` and `sha256`, the digest GitHub shows for the archive, `gh release view v0.1.0 --repo galfrevn/blossom --json assets --jq '.assets[] | select(.name == "Blossom-0.1.0.zip") | .digest'` without its `sha256:`. Then `brew audit --cask galfrevn/blossom/blossom` and `brew install galfrevn/blossom/blossom` on a Mac without Blossom, and push.
7. **Every later release** is step 6 with the next version, and `CURRENT_PROJECT_VERSION` one higher.
8. **The Apple Developer account.** Done in December 2026, team `7DTXTY5KKV`. Kept for the day the certificate expires, 4 January 2028: then steps 3, 4 and 6 are done again, and the new profile replaces `apps/macos/signing/developer.provisionprofile` in a pull request before the next release.
   1. **Enroll** in the Apple Developer Program as an individual or an organization, [enroll](https://developer.apple.com/programs/enroll/); Apple confirms it, which can take a day or two. The certificate below needs the role Account Holder, which the person who enrolls has.
   2. **Write down the team identifier**, ten characters, shown under Membership details at [developer.apple.com/account](https://developer.apple.com/account). It is not a secret; it is in `apps/macos/signing/application.entitlements`.
   3. **Create the certificate "Developer ID Application"**, as [Developer ID certificates](https://developer.apple.com/help/account/certificates/create-developer-id-certificates) says: in Certificates, Identifiers & Profiles, Certificates, the add button, Developer ID, Developer ID Application, the profile type G2 Sub-CA, a certificate signing request made with Keychain Access on the Mac, download, double-click. Not Developer ID Installer: Blossom ships no installer package. On macOS 26, opening Keychain Access by name opens the app Passwords; it is still at `/System/Library/CoreServices/Applications/Keychain Access.app`. When Keychain Access says the new certificate is not trusted, the Mac lacks the intermediate authority: `curl -fsSL -o ~/Downloads/DeveloperIDG2CA.cer https://www.apple.com/certificateauthority/DeveloperIDG2CA.cer && open ~/Downloads/DeveloperIDG2CA.cer`. Then export it with its private key: in Keychain Access, My Certificates, select "Developer ID Application: <name> (<team>)", File, Export Items, format `.p12`, a new password, to `~/Documents/blossom-developer-id.p12`. Keep the `.p12` and its password in a password manager: Apple allows five such certificates, and one lost or leaked is revoked and replaced.
   4. **Register the App ID and make the profile.** In Identifiers, register an explicit App ID `dev.blossom.macos`, [register an App ID](https://developer.apple.com/help/account/identifiers/register-an-app-id); in Profiles, the add button, Distribution, Developer ID, that App ID and the certificate of step 3; download it, [profiles](https://developer.apple.com/help/account/provisioning-profiles/edit-download-or-delete-profiles). The App ID takes no capability: the profile of type Developer ID already allows the keychain groups of the team. It holds no secret: it is `apps/macos/signing/developer.provisionprofile`.
   5. **Create the key of the notary**: in App Store Connect, Users and Access, Integrations, App Store Connect API, Team Keys, a key with the access notarization needs, [creating API keys](https://developer.apple.com/documentation/appstoreconnectapi/creating-api-keys-for-app-store-connect-api). Download `AuthKey_<key identifier>.p8`, which Apple offers once, and write down the key identifier and the issuer identifier shown on that page. `notarytool` uses the three, [customizing the notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow).
   6. **Put them in the environment `release`**, then delete the files from the Mac once they are in the password manager:

      ```sh
      base64 -i ~/Documents/blossom-developer-id.p12 | gh secret set DEVELOPER_ID_CERTIFICATE --env release --repo galfrevn/blossom
      gh secret set DEVELOPER_ID_CERTIFICATE_PASSWORD --env release --repo galfrevn/blossom
      gh secret set NOTARY_KEY --env release --repo galfrevn/blossom < ~/Documents/AuthKey_<key identifier>.p8
      gh secret set NOTARY_KEY_IDENTIFIER --env release --repo galfrevn/blossom --body <key identifier>
      gh secret set NOTARY_ISSUER --env release --repo galfrevn/blossom --body <issuer identifier>
      rm -P ~/Documents/blossom-developer-id.p12 ~/Documents/AuthKey_<key identifier>.p8
      ```

      `gh secret set` without `--body` asks for the password without echoing it, and only in a terminal: `!` of an agent cannot answer it. On macOS 26 the shell of a terminal may not read `~/Downloads` until it is allowed under Files and Folders; moving the files to `~/Documents` first avoids it.

## Known only after the first release

- That the seven jobs pass in a real release, that the environment holds `notarize` and `sign` until approved, and that the logs show no secret.
- Whether the runner signs with the keychain `notarize` makes, the intermediate authority and a secure timestamp; how long the notary takes; and whether `spctl` on the runner says `source=Notarized Developer ID`.
- Whether `sign_update` of the archive of Sparkle runs on the runner, and whether `gh release download` reads back a draft.
- Whether the notarized app opens on a clean Mac after one confirmation, from the archive and from the cask, and runs a plugin and a plugin in JavaScript.
- Whether Sparkle installs an update between two notarized builds, and whether a token pasted in one release is read by the next.
- Whether an app installed by the cask runs translocated at its first launch.
- Which status the login items report for the notarized app, and the checks of "Release builds" above.

## Decisions of the maintainer

The maintainer answered the open questions of this phase in December 2026. Each row is a decision, not a guess; what it rejected is beside it.

| Question | Decision | Rejected |
|---|---|---|
| Where is the tap? | `galfrevn/homebrew-blossom`, installed with `brew install galfrevn/blossom/blossom`. | Another name, which every installation instruction would carry. |
| Which version numbers? | `0.1.0` and up, and `CURRENT_PROJECT_VERSION` grows with every release, since Sparkle compares it. | Dates. |
| Does an install from Homebrew update itself? | Yes, with Sparkle, and the cask says `auto_updates true`. | Only `brew upgrade`, a second path to test with a cask that lags behind the app. |
| Where is the feed? | One file of the latest release, `releases/latest/download/appcast.xml`. | A file in the repository; GitHub Pages. |
| Who updates the cask? | The maintainer, by hand, for the first releases. | A job with a token of the tap, one more secret. |
| Must a release carry the real key of the catalog? | Yes: `check` fails on the marker of `keys.rs`, while `--selftest` still allows it so that builds of `main` pass. | Releasing with a catalog that can never be trusted. |
| Prereleases? | No: the shape of the tag refuses them. | A channel of betas, which Sparkle and the cask would each need too. |
| One archive or a disk image? | One `.zip`, notarized. | A disk image, a window to drag the app from that the feed and the cask do not need. |
| Who may create a tag `v*` and approve the signatures? | Only the maintainer, through a ruleset of tags and the environment `release`. | Anyone with write access. |
| Which runner and Xcode? | Pinned, and the same CI builds with: `macos-26` and Xcode 26.5. | `macos-latest` and the default Xcode, which move without a change here. |
| Which Sparkle, and where does `sign_update` come from? | Sparkle with `exactVersion` in `project.yml`, 2.10.1, and `sign_update` from the archive of that same release on GitHub, checked by its SHA-256 in the workflow. | A range such as `from: 2.6.0`, which can link one version and sign with the tools of another. |
| When are the key and the environment made? | By the maintainer, before the first release. | Any key or environment made by someone else. |
| Who publishes? | The maintainer, after checking the draft the workflow leaves. | The workflow publishing by itself once its own checks pass. |
| An Apple Developer account? | Yes, decided and opened later in December 2026: every release is signed with the Developer ID and notarized, from the first. | Releasing builds signed ad hoc, which macOS blocks until the user allows them in System Settings. |
