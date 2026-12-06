# Trademarks

The notice for the logos Blossom ships, where each one comes from, and how to ask for one to be taken out. What a logo is and how it is used is in [design/logos.md](design/logos.md).

This file is the source. A shorter form of it ships inside the app, as `trademarks.txt` in its resources, with the license texts and the credit that the licenses of two shapes ask for.

## Notice

Blossom is an open source tool for the community of people who use coding agents and pipelines. It shows the logo of each tool it supports so that the user can tell at a glance which tool a session belongs to, next to the sessions of that tool. The website of Blossom shows the logos of tools it includes an adapter for, in the same tile and next to the name of each tool, to say which tools Blossom works with. It shows them for nothing else.

- Every logo, and the name it stands for, is a trademark of its holder.
- Blossom is not affiliated with any of these holders, and showing a logo does not claim that the holder endorses or sponsors Blossom.
- The MIT license of Blossom covers the code of Blossom. It grants no right to any of these marks.

The website draws the shapes of the catalog of the app, so a logo taken out of the catalog leaves the website in the same change. The marks of its own are listed below.

## Marks of the website alone

Some marks of the website are files of `apps/landing/public/logos`, drawn on a white tile, for tools whose mark has colors of its own or has no shape in the catalog. Each is a trademark of its holder, and the notice above applies to it. The `<title>` of each file was removed.

- **GitHub Actions** (`actions.svg`) is `githubactions` of [Simple Icons](https://simpleicons.org) version 16.39.0, released under CC0 1.0, filled with `#2088ff`.
- **The others** come from [LobeHub Icons](https://github.com/lobehub/lobe-icons), the package `@lobehub/icons-static-svg` version 1.107.0, whose drawings are under the MIT license: `mistral-color` (`vibe.svg`), `qwen-color` (`qwen.svg`), `kimi-color` (`kimi.svg`) and `hermesagent` (`hermes.svg`).

A holder who wants one of them out is answered as below: its file is deleted, with its mention in `apps/landing/src/lib/data/adapters.ts`, and its tile shows initials.

## Asking for a logo to be taken out

A trademark holder who wants its logo out of Blossom, or wants it shown differently, can [open an issue](https://github.com/galfrevn/blossom/issues/new) in the repository, naming the logo and what it asks for. The project does not publish an email address for this; the issues of the repository are the contact.

The project takes a logo out when its holder asks. Technically that is one entry:

1. Delete the entry from `apps/macos/resources/logos/catalog.json` and its name from the list in `apps/macos/tests/catalog.swift`.
2. Delete its row from the table below, write the new hash of the catalog file here, and move its row in [design/logos.md](design/logos.md) to the products without a logo to ship. If `apps/macos/resources/logos/trademarks.txt` names it, take it out there too.

Nothing else changes. An adapter that names a logo the catalog no longer has keeps working: its tile shows initials, as [architecture/protocol.md](architecture/protocol.md) says.

## Where the shapes come from

Every shape is in `apps/macos/resources/logos/catalog.json`, as path data for a 24 by 24 box. The SHA-256 of that file is `9caae3d0b93499873ec4c6fd055e557832276817be15336013e2a0cb2cbde204`, and it changes with every change to the catalog.

**Simple Icons.** All but one are copied, character for character, from [Simple Icons](https://simpleicons.org) version 16.39.0, the package `simple-icons-16.39.0.tgz` of the npm registry, whose SHA-256 is `8100207849683a5f4f7ae633283a67c4f8117a0810cda58492752f17d3b78234`. Simple Icons draws each mark in one color from the official assets of its brand, and releases its collection under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). CC0 waives copyright and no trademark right. Where an icon has a license of its own, or its brand publishes guidelines, the data file of the package records it; the table below repeats what that file records at the pinned version, and "none" means the file records nothing.

**Codex.** Simple Icons does not carry the logo of OpenAI at that version. The shape is OpenAI's Blossom logo, from the logo kit OpenAI links on its brand page, <https://openai.com/brand/>: the file `OpenAI-logos/SVGs/OAI_OpenAI-Blossom_Black.svg` of <https://cdn.openai.com/brand/openai-logos.zip>, downloaded on 30 November 2026, with SHA-256 `c54e85ab5884228f89f0230dd8effa8d588cad78166fe954135f4afa553222db` for the archive. That kit holds the Blossom logo and the wordmark, and no separate mark for Codex.

The file draws the mark in the middle of a box of 716, about half as wide as the box. Its one path was scaled as a whole, by about 0.0676678, which is 24 over the extent of the mark, and moved by about -12.214 on both axes, so that the mark fills the 24 box as every other shape of the catalog does; coordinates were rounded to four decimals. No point moved relative to another. The margin the file leaves around the mark is not kept, and a tile draws the mark in the foreground color its adapter declares.

## The logos

| Name | Product | Simple Icons entry | Where Simple Icons took it | License it records | Guidelines it records |
|---|---|---|---|---|---|
| `claude` | Claude Code | `claude`, Claude | <https://claude.ai> | none | none |
| `gemini` | Gemini CLI | `googlegemini`, Google Gemini | <https://gemini.google.com> | none | none |
| `cursor` | Cursor | `cursor`, Cursor | <https://cursor.com/brand> | none | none |
| `copilot` | GitHub Copilot | `githubcopilot`, GitHub Copilot | <https://primer.style/foundations/icons/copilot-24> | MIT | none |
| `windsurf` | Windsurf | `windsurf`, Windsurf | <https://windsurf.com/brand> | none | <https://windsurf.com/brand> |
| `cline` | Cline | `cline`, Cline | <https://cline.bot/assets/branding/logos/cline-wordmark-black.svg> | none | none |
| `zed` | Zed | `zedindustries`, Zed Industries | <https://github.com/zed-industries/zed/blob/ccc939124fa2f366b3029926447fd0a0c46a85c7/assets/icons/logo_96.svg> | none | none |
| `jetbrains` | JetBrains AI | `jetbrains`, JetBrains | <https://www.jetbrains.com/company/brand/logos/> | none | <https://www.jetbrains.com/company/brand/> |
| `replit` | Replit Agent | `replit`, Replit | <https://repl.it> | none | none |
| `opencode` | OpenCode | `opencode`, OpenCode | <https://github.com/anomalyco/opencode/blob/1251a870cb384543c150c4a72fb101b55eec971b/packages/identity/mark.svg> | none | none |
| `warp` | Warp | `warp`, Warp | <https://warp.dev> | none | none |
| `qwen` | Qwen Code, QwenWork | `qwen`, QWen | <https://qwen.ai> | none | none |
| `mistral` | Mistral, Mistral Vibe | `mistralai`, Mistral AI | <https://chat.mistral.ai> | none | none |
| `v0` | v0 | `v0`, v0 | <https://v0.dev> | none | none |
| `codex` | Codex | not in Simple Icons at that version | <https://openai.com/brand/> | none | <https://openai.com/brand/> |
| `kimi` | Kimi Code | `kimi`, Kimi | <https://moonshotai.github.io/Branding-Guide> | none | <https://moonshotai.github.io/Branding-Guide> |
| `codebuddy` | CodeBuddy Code | `codebuddy`, CodeBuddy | <https://www.codebuddy.cn> | none | none |
| `trae` | Trae | `trae`, TRAE | <https://www.trae.ai> | none | none |
| `pi` | Pi | `pi`, Pi | <https://pi.dev> | none | none |
| `github` | GitHub | `github`, GitHub | <https://github.com/logos> | none | <https://github.com/logos> |
| `actions` | GitHub Actions | `githubactions`, GitHub Actions | <https://github.com/features/actions> | none | none |
| `gitlab` | GitLab CI | `gitlab`, GitLab | <https://about.gitlab.com/press/press-kit/> | none | <https://handbook.gitlab.com/handbook/marketing/brand-experience/trademark-guidelines/> |
| `circleci` | CircleCI | `circleci`, CircleCI | <https://circleci.com/press> | none | none |
| `jenkins` | Jenkins | `jenkins`, Jenkins | <https://get.jenkins.io/art/> | CC BY-SA 3.0 | <https://www.jenkins.io/press/> |
| `buildkite` | Buildkite | `buildkite`, Buildkite | <https://buildkite.com/brand-assets> | none | <https://buildkite.com/brand-assets> |
| `bitbucket` | Bitbucket Pipelines | `bitbucket`, Bitbucket | <https://atlassian.design/resources/logo-library> | none | <https://atlassian.design/foundations/logos> |
| `travis` | Travis CI | `travisci`, Travis CI | <https://travis-ci.com/logo> | none | none |
| `teamcity` | TeamCity | `teamcity`, TeamCity | <https://www.jetbrains.com/company/brand/logos> | none | <https://www.jetbrains.com/company/brand> |
| `drone` | Drone | `drone`, Drone | <https://github.com/drone/brand/tree/f3ba7a1ad3c35abfe9571ea9c3ea93dff9912955> | none | none |
| `argo` | Argo | `argo`, Argo | <https://github.com/cncf/artwork/blob/c2e619cdf85e8bac090ceca7c0834c5cfedf9426/projects/argo/icon/black/argo-icon-black.svg> | none | none |
| `vercel` | Vercel | `vercel`, Vercel | <https://vercel.com/geist/brands> | none | <https://vercel.com/geist/brands> |
| `netlify` | Netlify | `netlify`, Netlify | <https://www.netlify.com/about/#brand-assets> | none | <https://www.netlify.com/about/#brand-assets> |
| `cloudflare` | Cloudflare | `cloudflare`, Cloudflare | <https://www.cloudflare.com/logo/> | none | <https://www.cloudflare.com/trademark/> |
| `railway` | Railway | `railway`, Railway | <https://railway.app> | none | none |
| `render` | Render | `render`, Render | <https://render.com> | none | none |
| `codemagic` | Codemagic | `codemagic`, Codemagic | <https://codemagic.io> | none | none |
| `bitrise` | Bitrise | `bitrise`, Bitrise | <https://www.bitrise.io/presskit> | none | none |
| `fastlane` | fastlane | `fastlane`, Fastlane | <https://github.com/fastlane/fastlane.tools/blob/19ff41a6c0f27510a7a7879e6944809d40ab382e/assets/img/logo-mobile.svg> | none | none |
| `xcode` | Xcode Cloud | `xcode`, Xcode | <https://developer.apple.com/develop> | none | none |
| `docker` | Docker | `docker`, Docker | <https://www.docker.com/company/newsroom/media-resources/> | none | <https://www.docker.com/company/newsroom/media-resources/> |

Two of them carry a license of their own, and `trademarks.txt` carries what each asks for:

- **GitHub Copilot.** From GitHub's Octicons, under the MIT license, whose text ships in `trademarks.txt`. That license covers the drawing; the mark stays a trademark of GitHub.
- **Jenkins.** Adapted to one color by Simple Icons from the Jenkins logo, which is by the Jenkins project, <https://jenkins.io>, under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). The shape in the catalog stays under that license.
