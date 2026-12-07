# The notch

How each mode looks. When each mode appears is in [../product/notch.md](../product/notch.md).

## Shape

Black, flush with the top of the screen, with square top corners. The hardware notch is measured; on a screen without one the virtual notch is 190 wide and as tall as the menu bar of that screen, centered. The design said 32 tall, which let a wide live reach below a menu bar of 24; how the height is measured is in [../product/notch.md](../product/notch.md).

The ear continues the notch to the right at the same height. With an ear, the notch keeps its bottom-left radius and the ear takes the bottom-right one, so both read as one shape.

Every other shape is centered on the notch: toasts, panels and the command bar grow evenly to both sides, and live grows to both, each side as wide as what it holds. Going from one to another, the shape changes size and never slides sideways. See [../decisions/centered.md](../decisions/centered.md).

## Idle

- Nothing running: only the hardware. Blossom draws nothing.
- Agents running: the ear, with 3 leading and 10 trailing padding and 6 between items, holding the stack, the count and the badge.

## Live

One session, promoted. The notch grows to both sides, each as wide as what it holds, and stays as tall as the menu bar, so it covers no window.

- Left of the hardware: the agent's tile at 20, against the notch. While other sessions work too, `+N` follows the tile, as the overflow of the ear, in secondary at label size, with digits that roll.
- Right of the hardware: the elapsed time in secondary with tabular figures, then the badge. When the agent reports a measurable step, the progress as `118 / 240` and a ring replace the time. What the session is doing is not drawn: a long activity took most of the side, and the maintainer rejected it. VoiceOver still reads it; peek shows it on the second line of the row of the session, and detail the steps of its turn.
- The time is as wide as `59:59` from its first second, aligned to the badge, so it does not grow at ten minutes; past an hour it grows once.

The content is laid out evenly around the notch, as wide as the side that needs more room, and the shape is cut at the outer edge of each side, so each side is as wide as what it holds. Neither side grows past a third of the space beside the notch.

## Toast

The notch and the ear grow downward into one shape, 360 wide with a 16 radius.

- First strip: the height of the notch. The agent's tile and the badge sit at the right edge, never in the middle.
- Below: a title at title size and one secondary line at caption size, both centered.
- **A toast of done that offers a reply.** For a session whose agent the user turned acting on for, the title is followed by the reply icon, `arrowshape.turn.up.left` at caption size in secondary, 6 after it. The whole toast is then a button that opens the reply panel, see [panels.md](panels.md#reply), and it grows a little under the pointer like every pressed control. It takes the pointer, never the keys.
- A toast at a plan limit carries the badge of "needs you": "Codex used 82% of its 5 h limit", then "It resets in 2 hr 10 min".
- **The toast of Automation refused.** After a jump to Terminal, iTerm2 or Ghostty without the permission: "Allow Blossom to control the terminal", then "System Settings › Privacy & Security › Automation". No tile, no badge, no sound and no tap; held six seconds, once for each terminal while Blossom runs.
- **The toast of a plugin.** A plugin granted Alerts can show one, see [../architecture/plugins.md](../architecture/plugins.md). It is drawn so it can never be taken for the toast of an agent or for a request: at the right edge the plugin's tile, neutral like every plugin tile, and no badge; below, a first line with the plugin's name in secondary and a neutral chip that says "Plugin", then its title at title size and its detail at caption size, all centered. No state color, no button, no keycap. It holds and leaves like any toast and takes neither the pointer nor the keys.
- A toast for "needs you" says what the agent wants in its secondary line. It has no hint at the trailing edge. Until the protocol carries why a session waits, the line is a fixed sentence, see the built choices in [tokens.md](tokens.md). It is not the step before the request panel: a request opens its panel by itself, see [../decisions/opening.md](../decisions/opening.md).

## Hidden

Nothing is drawn, even with agents working. Amber and red bring the ear back; green does not. In a full screen app the same rule applies.

## Context menu

Right-clicking the ear opens a menu that continues the ear downward, as wide as the ear and at least 220.

| Item | Shortcut |
|---|---|
| Settings | `⌘,` |
| Dismiss finished sessions, with their count | |
| Hide until something needs you | |
| a hairline | |
| Quit Blossom | `⌘Q` |

Items are 28 tall with radius 6 at body size. The item under the pointer takes the raised fill. This menu and the command bar are the ways into settings and out of the app from the notch: Blossom has no menu bar item, and a Dock icon only while the settings window is open. While that window is open its main menu offers both too.
