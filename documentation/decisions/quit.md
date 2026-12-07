# `⌘Q` does not quit Blossom while the notch has the keyboard

**Status:** accepted

## Context

Blossom has no menu bar item, and a Dock icon only while the settings window is open, so its main menu shows only while Blossom is the active app, which it is while the user is in the settings window and, for a moment, after it closes. That window opens from the context menu of the ear, and also when Blossom is opened again while it runs. Its key equivalents still reach it whenever one of its windows has the keyboard, and the notch panel has it while the pointer armed it or the command bar holds it, see [keys.md](keys.md). The user is then in another app, with the pointer resting on a request. A `⌘Q` meant for that app would quit Blossom, and with it every adapter and every pending request.

## Decision

The maintainer decided two things: quitting is an explicit action, and `⌘Q` does not quit Blossom while the notch has the keyboard. Today the way to quit is the main menu, which shows while the settings window is open; the context menu of the ear and the command bar offer it too, chosen with a click or with `↩` on the selected item.

How that is built:

- The main menu has "Quit Blossom". Its key is `⌘Q`; whether it has one is provisional, see the consequences.
- The item is on only while Blossom is the active app and the notch panel is not the key window. It also checks that the settings window is open: closing that window gives activation to the last app other than Blossom that became active, but Blossom can stay active for a moment, or longer if that app is gone. So the item is off in every other state, also the ones not foreseen here.
- The platform layer does not know which window is the notch. The composition root tells the menu whether it may quit.

| State | `⌘Q` |
|---|---|
| The settings window has the keyboard | Quits |
| The settings window is open and no window of Blossom has the keyboard | Quits |
| The notch panel has the keyboard, with the settings window open or closed | Does nothing |
| Nothing of Blossom is open or has the keyboard | Never reaches Blossom; if it did, it would do nothing |

## Consequences

- A `⌘Q` pressed over an armed request panel is lost. The menu takes the press, because Blossom has the keyboard, and does not act on it: a test presses the key on a menu that may not quit and sees it reported as handled, with nothing quit. So it does not reach the app in front either. Whether the Mac plays its alert sound then is not tried by hand. Leaving the panel gives the keyboard back.
- With the settings window open and the pointer armed on a request panel, `⌘Q` does not quit until the pointer leaves the panel.
- [keys.md](keys.md) says that being key is not trusted alone: a key posted straight to the process reaches the last key window after it resigned. Such a `⌘Q` finds Blossom not active and does nothing, which is why the item asks for both.
- With the settings window in front `⌘Q` quits. This is provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).
- The design of the context menu draws `⌘Q` next to "Quit Blossom", in a menu that opens on the notch. The menu is built without the key: it follows the rule above, and a click or return on the item quits. That is provisional too, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).
- Rejected: an item that is off only while the notch panel is the key window. It is on in every state the table does not list.
- Rejected: an item that works whenever Blossom is the active app. Blossom is active while the settings window is open, and the pointer can arm the notch panel then.
- Rejected: an item that works only while the settings window is the key window. The settings window can be open and active with no window of Blossom key: when the panel armed with nothing key and resigned, when the keyboard was lost, or after a pointer armed a request panel and left, if giving the keyboard back does not work as [keys.md](keys.md) reasons. The item would be off there, also for a click.
