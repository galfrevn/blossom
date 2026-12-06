# About Blossom

Blossom is a free, open source Mac app that turns the MacBook notch into a control center for AI coding agents, CI pipelines and plugins. It shows every session at a glance, says when one is done, fails or needs you, and lets you answer the requests of the agents that allow it without leaving your editor.

## Who makes it

Blossom is built in the open by [galfrevn](https://github.com/galfrevn), its maintainer, and by the people who contribute to [the repository](https://github.com/galfrevn/blossom), in their own time. No company owns it, nobody pays for it, and it sells nothing: there is no paid plan, no account and no telemetry.

## How it is made

The heart of Blossom is written in Rust and holds every rule of the app. The Mac app is written in Swift and only draws what that core decides, so the versions for Linux and Windows will share the same core rather than be written again. Each agent is connected by an adapter, a small separate program that speaks an [open protocol](architecture/protocol.md), which is why Blossom is tied to no vendor. [Architecture Overview](architecture/overview.md) says how the parts fit.

## Where it stands

Blossom is in pre-release. It runs on a Mac with Apple silicon and macOS 14 or later. Much of it was not tried by hand with the real agents yet; the guide of each adapter says how far it was tried, and the [changelog](../changelog.md) says what each version brings.

## License and names

The code is under the [MIT license](https://github.com/galfrevn/blossom/blob/main/LICENSE): you can use it, change it and share it. The logos of the agents belong to their owners, as [Trademarks](../trademarks.md) says. What Blossom reads, keeps and sends is written in [Privacy](privacy.md).

## Get in touch

[Contact](contact.md) says where to ask a question, report a bug or report a security problem.
