# Panels

A panel grows from the notch, centered on it, black, 380 wide with an 18 radius below. It is one shape with the notch.

## Frame

- **First strip:** as tall as the notch. A caption on the left in secondary; on the right the stack and the badge, as in the ear, at the right end of the strip with the side margin of the panel. They are the ear's: they slide there as the panel opens and back beside the notch as it closes. The hardware hides the middle. When not everything fits, because the notch is wide or the ear is full, the caption on the left gives way first; after it the stack shows fewer tiles and a larger count. This is decided and not built.
- **Content:** 10 top, 12 sides, 12 bottom, 12 between blocks. Lists use 6 by 8 padding and 8 between groups.
- **Footer:** see [components.md](components.md).

## Peek

Opens when the pointer rests on the ear. Until then the ear answers the pointer by growing a little, 10 points on its side and 5 below, without changing the region the pointer is in. Caption: the number of sessions.

Sessions grouped by agent. Each group has a header and its rows. An agent that offers the limits of its plan has, under its header, the plan limits of [components.md](components.md): `5 h 62% · week 31%` in tertiary, a window past the threshold as a chip of "needs you". A row shows the status icon, the session, and at the trailing edge its time, its progress, or a state chip. A session that needs you or failed uses a two-line row, with the reason on the second line. The row that needs you has the raised fill. A session running subagents shows their number as a neutral chip before its trailing value, such as `3 subagents`.

Under the first strip, 6 below it and with the side margin of the panel, "Grouped by" at label size in secondary and, at the trailing edge, a segmented control with Agent and Project: the track in the raised fill, the selected item in the primary fill with dark text, as a light button is.

Footer: `↑↓` move, `↩` open, `G` group and `esc` close, and `R` rename after `↩` open while a session row is selected. `N`, which opens the new session, is not in the footer: with `R` the six keys need 391 points and the panel has 380, so it is the one key the footer leaves out; see [../decisions/keys.md](../decisions/keys.md). The hint "Opened by hovering the ear" gave its place to the keys: with `G` the five keys and the hint do not fit the 380 of the panel. While a name is typed: "Typing a name", then `↩` save and `esc` cancel.

### Peek by project

Built from the approved design "Peek by project". Caption: `3 projects`, not counting "No project". The design says `3 projects · 6 sessions`, which does not fit beside a hardware notch: a side of the strip of 380 beside a notch of 185 holds 85 points after its margin, so the count of sessions gives way, as the caption gives way first, and each project says its own count.

- **Plan limits:** one line per agent that offers them, above the first project: the tile at 20, the name at label size in secondary, and the plan limits of [components.md](components.md) at the trailing edge.
- **Project:** its name at body size, semibold, then in secondary the branch most of its sessions are on and the count, `main · 3`, with the row edge padding. Its rows follow it with the 2 between rows, and projects are 8 apart, as groups are.
- **Row:** the row of peek, with the tile of its agent at 20 in place of the status icon, the title of the session alone, its branch in secondary when it is not the one of the project, and the same trailing value: the time, the progress or the stage while it works, or the chip of its state.
- **Folded project:** a row of 32 that is a button, a chevron in tertiary, the project semibold and `1 session, done yesterday` in secondary. It opens in place like the project row, its chevron turned down, and takes the raised fill and the accent border when selected. Times are written with the words of the catalog: `done 12 min ago`, `done yesterday`, `done 3 days ago`.
- **No project:** the sessions without a project, under that name, last.
- The folder of a project, drawn at the trailing edge of its header in the design, is not drawn: the core does not know it. "N new here" of the design is the key `N`, which opens the new session, see below; it is not in the footer, as said above.

### Renaming

The title of the selected row becomes a field of one line at body size on the same row, which keeps its raised fill and its accent border; the rest of the row stays. Empty, it shows "Leave empty for the automatic name" in tertiary.

Two or more sessions of one agent with the same project are one row, the project row of [components.md](components.md): `blossom · 5 runs` and a chevron, the most urgent state at the trailing edge. `↩` or a click opens it in place, and its sessions follow it, indented, each by its title and branch.

### Pipelines in peek

A run is a two-line row: its status icon, its name with the branch in secondary, and on the second line a stage bar. At the trailing edge, the current stage and its position, such as `Test · 3 of 4`. A failed run says where it stopped on the second line and carries a Failed chip.

The stage bar is one segment per stage, 30 by 3 with a radius of 2 and 3 between segments: finished in the text color, running at half strength, waiting at white 16%. It never uses a state color.

### Indicators in peek

Below the list, under a hairline, one neutral chip per plugin: the label in secondary and the value in primary, with tabular figures. Chips wrap. A plugin with nothing to say shows no chip.

A chip whose indicator carries a timer draws the timer in place of the value, see Timer in [components.md](components.md): `Focus 18:42` going down, or a time counting up. A countdown that reaches its moment stops and shows the value the plugin sent.

## Request

Opens by itself when a request arrives, showing the request that arrived: after another was put off with later the caption reads "Request 2 of 2" and `Tab` reaches the one put off. It never takes keyboard focus by itself. Caption: "Request 1 of N".

1. **Header:** the agent's tile at 28, "<agent> needs permission" at title size, and a "Needs you" state chip at the trailing edge.
   - **Source:** under the title, aligned with it and 2 below the header, the adapter the request comes from at caption size in secondary: "From adapter <n> in Agents settings, “<adapter>”", where `n` is the place of its row in the Agents pane, counted from the top, and the name is the one its manifest gives, in quotes. When the agent is a look-alike, see [../product/glossary.md](../product/glossary.md), a "Look-alike" chip in the failed color comes first and the line starts with "An agent of another adapter looks the same.". The line wraps. A request whose adapter the core cannot name is a look-alike, with "From an adapter Blossom cannot name".
2. **What it wants:** the agent's description in a code block, at the request code size, 160 at its tallest and then scrolling inside its block. A character shown by its code has the shaded fill under its code in secondary; a character outside ASCII is underlined. Under the block, at caption size in secondary and 2 below it, one line for each that applies: "Too long to show whole, so it cannot be allowed here. Answer it in the agent." for a description the core cut; "More below. Allow waits until you scroll to the end." while the block holds more than it shows and its end was not shown; "A shaded code stands for a character that would not show. An underlined letter may not be what it looks like." when anything is shaded or underlined. A key that allows, pressed while "More below" shows, turns that line primary for a moment instead of sounding. Until then the answers that allow are drawn at half strength, with no keycap, and Allow once is not drawn as the primary button; so are options that cannot be chosen at all. With VoiceOver on, a click on them still answers.
3. **What it would do:** when the request carries it, 12 below the lines of the title, a block with the fill, the border and the radius of the code block, at most 200 tall and then scrolling inside, never shorter than 48 when the canvas is short. Once drawn it does not shrink. Under it, 2 below, "Cut: the rest is in the terminal" at caption size in secondary when the core cut it.
   - **Diff:** a block per file, one under the other with a hairline between them. Its first line is a button: a `chevron.down`, or `chevron.right` while folded, at caption size in tertiary, the name of the file in Geist Mono at code size in the text color, cut in its middle, "new" in tertiary for a new file, and at the trailing edge `+2` in the done color and `−1` in the failed color at label size. Then its lines in Geist Mono at code size, wrapping: a removed line with `−` and its text in the failed color over the failed color at 12%, an added one with `+` in the done color over the done color at 12%, an unchanged one in secondary, and a fold, "12 unchanged lines", at caption size in tertiary. 6 between the sign and the text, 12 at the sides, 6 above and below the block.
   - **Command:** its lines in Geist Mono at the request code size in the text color, wrapping.
   - **Plan:** its blocks, 12 at the sides: a heading of level 1 or 2 at 13 semibold, deeper at 12 semibold; a paragraph at body size; an item with its marker, `•`, `1.` or a `square` or `checkmark.square` symbol for a task, in secondary 6 before its text, 14 more to the right at each level; code in a block of Geist Mono at code size on the raised fill with radius 6; a quote 14 to the right in secondary with a bar of 2 in tertiary; a rule as a hairline; a table on a grid, its first row at 12 semibold and a hairline between rows. Inside a line, strong at 12 semibold, emphasis in italics, code in Geist Mono at code size on white 10%, struck text struck and a link underlined. 6 more above a heading, a paragraph, code or a table.
4. **Answers:** one button per option the agent offered, each 32 tall with its keycap. "Allow once" is the primary button. Up to three options share one row when their whole labels fit. More than three, or three that do not fit, take two rows, 6 apart: the options that allow above, the options that reject below, so the four options of the table are two rows of two. The buttons of a row share its width, and no label of the table is truncated: three of them that do not fit one row, such as "Allow once", "Always allow" and "Always reject", take the second row.

| Option | Key |
|---|---|
| Allow once | `A` |
| Always allow | `⇧A` |
| Reject | `D` |
| Always reject | `⇧D` |
| Next request | `Tab` |
| Later | `esc` |
| Scroll what it would do | `↑` `↓` |

An option that takes a note carries the `square.and.pencil` symbol at caption size between its label and its keycap. Choosing it puts a field in the place of the answers: 32 tall, the raised fill, a 2 point border in the accent, radius 6, 8 at the sides, the same symbol in secondary, the text at body size with "Tell the agent what to change" in tertiary until something is typed, and the `↩` keycap at the trailing edge. A note that was not sent says "Not sent: write something, 8 KiB at most." under it at caption size in secondary.

With more requests pending, a 36 tall strip under a hairline shows the other agent's tile at 20, "<agent> is also waiting" in secondary, and the `Tab` keycap. `Tab` shows the next request; a click on the strip opens the inbox.

Footer: "Keys answer only after you hover or click", then `↑↓` scroll while the request shows what it would do, and `esc` later, or `esc` back while a note is open, after the first of several questions, or when the request was opened from the inbox.

A hover arms the keys once the pointer has stayed inside the panel for 400 ms; a click arms them at once. When the shown request changes, answers pause for 500 ms: neither a key nor a click on a button answers, while `Tab` and `esc` keep working. A request that appears, the next one after an answer and the one `Tab` shows all start the pause. Nothing in the panel marks the dwell or the pause. Both durations are motion tokens in [tokens.md](tokens.md).

The content of a request waits for the first 35% of the arrival of the panel, as content does in every shape. When the shown request changes, what belonged to the earlier one fades out at once; the header, the code block, the answers, the waiting strip and the footer of the new one start to fade in 154 ms after the change, growing from 86% of their size, and are complete at 304 ms. Between the two the panel is its first strip over an empty shape. It is the same for a request that appears, the next one after an answer and the one `Tab` shows. The caption of the first strip changes in place. With Reduce Motion the panel cross-fades to its new size and its content with it, in 100 ms.

Later closes the panel and leaves the request pending; the badge stays amber and hovering the ear opens it again.

### Question

The same panel, frame, caption, waiting strip, footer and motion as a permission. Drawn after the "Question" view of the teaser, with the values the request panel already has; see [../roadmap/questions.md](../roadmap/questions.md).

1. **Header:** the agent's tile at 28, aligned with the top of the text; "<agent> asks" at caption size in secondary; under it the question at title size, wrapping; and the "Needs you" chip at the trailing edge. The source line of a permission follows it, the same.
2. **Options:** one row per option, the full width of the panel, 6 apart: raised fill, hairline border, radius 6, 8 horizontal and 6 vertical padding, at least 32 tall. The name at body size, medium, on two lines at most, and the keycap of its number at the trailing edge: `1` to `4`. No row is primary and none is selected.
3. **Typing:** for a question that takes text, a row like the field of a note, 6 under the options: "Type an answer" in tertiary and the keycap of the next digit at the trailing edge, with the hairline border; its key or a click makes it the field, with the accent border and `↩`.

Several questions are asked one at a time. The header says "<agent> asks: <message>" at caption size in secondary, on two lines at most, over the question shown. Over its options, "Question 2 of 3" at caption size in tertiary, after a `chevron.left` in secondary that goes back from the second on, with the `←` keycap at the trailing edge.

There is no code block. With Reduce Motion and without it, the content changes as it does for a permission.

## Inbox

Built from the approved design "One list of what needs you". The standard frame, 380 wide. Opens by itself with two or more things waiting, as a request does, and from the strip of the other requests and the command bar. Caption: "Needs you · 4", the number of rows; the stack and the badge of the ear on the right, as in every panel.

- **List:** 8 above and below, 6 at the sides, rows 4 apart. Past 320 points it scrolls inside and follows the selection, as peek.
- **Row:** 8 padding, radius 10, a border of 1.5. The tile at 20, aligned with the top; then the sentence at body size, medium, in the text color, and under it, 2 below, the project and the title at caption size in secondary, one line each; at the trailing edge how long ago at caption size in secondary: "now" under a minute, then "2 min", "1 hr 5 min", the words of the toast. Under the pointer: the raised fill. Selected: the raised fill and the border in the accent.
- **Open row:** the selected row grows in place, 8 under its first line. A permission answered in the row shows the command, or its title, in Geist Mono at code size on the raised fill, radius 6, 6 by 8 padding, wrapping; under it, 8 below, its options on one line, 6 apart and sharing the width, each 28 tall, radius 6, its label at body size medium and its keycap at the trailing edge; Allow once is the light button and the others have the hairline border on the notch color. A question shows the question at body size and its options the same way with `1` to `4`. A request that opens in the request panel shows its title in secondary, three lines at most, and `↩` "open to answer" at caption size in tertiary. A session that waits or failed shows its reason in secondary, three lines at most.
- **Working:** under the list, "2 sessions work without you. Peek lists them." at caption size in secondary, 12 at the sides and 10 below, while a session works.
- **Footer:** "Oldest last", then `↑↓` move, `↩` open, `⌫` later and `esc` close.

The design writes the keys `1` to `3` on the options of a permission, where the row keeps `A` and `D` of the request panel, and shows "finished, nothing committed · 3 files to review", which Blossom cannot know: a finished row says "Aurora Code finished". The content arrives as the content of a request does, and a row that opens grows with the spring of the panel.

## Detail

Opens from a row in peek. Caption: a back chevron and "All sessions".

1. **Header:** the tile at 28, the session at title size, the agent and its status in secondary, the elapsed time at the trailing edge.
2. **Context:** neutral chips in Geist Mono, such as the folder and the branch.
   **Plan limits:** one line per window of the agent, its length and share, then "resets in 2 hr 10 min" in caption and secondary.
3. **Steps:** rows 28 tall, each with a status icon, what happened, and its time. Finished steps are secondary; the current one is primary.
4. **Output:** the latest lines in a code block, the newest in primary.

Footer: "Opened from a row in peek", then `←` `esc` back and `⌫` dismiss. A session the core can jump to adds, last, `↩` and the icon of a terminal, `apple.terminal` in the text color of the footer, with no word: VoiceOver and the tooltip read "Go to the terminal". It takes the place of `↩` open, which a session with a terminal does not show.

The steps of a run are built from its stages, without their time. The steps of an agent are the plan of its turn: a step that has not started has no icon and no time, one in progress counts from when it began while the session works, and a finished one shows how long it took. The list shows four steps and the output four lines before they scroll, so that a detail with a long reason still fits the canvas; the output opens scrolled to its newest line. A context label that does not fit is cut in its middle.

For a pipeline, the steps are its stages, each with its time; a stage that has not started shows a small tertiary dot and "waiting". The footer offers `↩` to open the run in the browser.

A session the user can reply to adds `R` and the reply icon, `arrowshape.turn.up.left` in the text color of the footer, with no word, before the icon of a terminal.

## Reply

Built from the approved designs "Reply to a finished session" and "Steer a session that works", with the changes the maintainer asked for: icons with short words instead of long buttons, three quick replies at most and on one line, and the three buttons of the steering form on one line. One panel, 380 wide, in two forms; when each shows is in [../product/notch.md](../product/notch.md#reply). The first strip has no caption: the tile of the agent and the badge stay at its right end.

1. **Header:** no tile, since the strip has it. The session at title size, and under it at caption size in secondary "Done in 12 min · main", "Failed after 12 min · main", "Working · main" or "Needs you · main". At the trailing edge the state chip, Done or Failed, or while it works the time it has been working, at title size in secondary with tabular figures.
2. **Steps:** in the steering form only, the rows of detail, 28 tall, three before they scroll, opened at the step in progress.
3. **Queue:** in the steering form only, when something waits. "Sent when it stops · 1" at label size in secondary, then each prompt on the raised fill with radius 10, 4 above and below, 10 before and 6 after, at body size on two lines at most, and at its trailing edge an `xmark` at caption size in secondary in a square of 28: "Remove from the queue" for VoiceOver and the tooltip. Past two prompts the list scrolls, 76 at most.
4. **Field:** "Reply to <agent>" or "Say something to <agent>" at label size in secondary, 6 above a field on the raised fill with radius 10 and a border of 1.5 in the accent, 68 tall in the reply form and 52 in the steering form, the text at body size 10 from its edges and 9 from its top, scrolling inside once it is longer. Empty, it shows "What should it do next?" or "Queue the next instruction, or interrupt with it" in tertiary.
5. **Reply form, under the field:** the quick replies, 6 apart on one line: each at label size in the text color, on the raised fill with radius 5, 4 by 8 padding. Then "Continues this session in the background. Its requests come here." at caption size in secondary.
6. **Steering form, under the field:** one line, 6 apart, each button 28 tall with radius 6, a symbol at caption size and a word at body size, medium, 9 at its sides: Stop on the left, `stop.fill`, its word and symbol in the failed color with the border of the failed chip and no fill, "Press again to stop" after a first press; then at the trailing edge Interrupt, `bolt.fill`, secondary; and Queue, `text.append`, primary.
7. **Not sent:** a line at caption size in secondary under everything else, wrapping.

Footer, with no hint: `↩` send, `⇧↩` line and `esc` back in the reply form; `↩` queue, `⌘↩` interrupt, `⌘.` stop and `esc` back in the steering form, without the two in the middle for an agent that cannot cancel. `↩` and `esc` are buttons. Without acting, the panel shows its header and what failed, with no field, no buttons and only `esc` back.

The design's "What changed" block, the files with `+48 −12`, "3 files · not committed" and the two icons to open the diff and the editor, is not built: see [../roadmap/acting.md](../roadmap/acting.md). Neither is the hint "Opened from its toast": the panel opens from the toast and from detail, and the core does not keep which.

## New session

Built from the approved design "Start a session from the notch". The standard frame, 380 wide, where the design is 440: with "Works in" not built, "Asks you before" takes a line of its own and the rest fits. Caption: "New session"; the stack and the badge of the ear on the right, as in every panel. The content has the margins of the frame and 12 between blocks; each block has its label at label size in secondary, 6 above what it names.

1. **What should it do:** the field of the reply form, 68 tall on the raised fill with radius 10 and a border of 1.5 in the accent, the text at body size, scrolling inside once it is longer. No placeholder: the label says what goes in it.
2. **Agent:** one button per agent, 6 apart, wrapping: the tile at 20, 6, the name at body size medium in the text color; 5 above, below and before, 9 after; the raised fill and radius 6; the chosen one with a border of 1.5 in the accent.
3. **Project:** one row per folder, 2 apart, then "Choose a folder…" at body size in secondary. A row is a button with 7 above and below and 8 at the sides: the name of the folder at body size medium, and under it, 2 below, its path with `~` for the home folder at caption size in secondary, cut in its middle, followed by "· 2 sessions now" while Blossom started sessions there that are open. The chosen row has the raised fill, radius 6, and a `checkmark` at caption size at its trailing edge. A remembered folder has, last, an `xmark` at caption size in tertiary in a square of 28: "Forget this folder" for the tooltip, "Forget <folder>" for VoiceOver. The list is as tall as its rows up to 138 and then scrolls inside; when the window is short it gives way first, down to 44.
4. **Asks you before:** on one line, the label on the left and, at the trailing edge, the segmented control of peek's "Grouped by" with Commands and Every edit.
5. **Under everything:** at caption size, the line of what did not start in the text color, then "Runs in the background. Its requests come to the notch." in secondary, or "Starting…" while the agent has not answered. In the design the sentence sits in the footer as its hint; beside the keys it does not fit 380, so it closes the content, as the line of the reply form does.

Footer, with no hint: `⌘↩` start and `esc` close, both buttons.

Not built: "Works in" with "The folder" and "A new worktree", and the branch beside the path of a folder; see [../roadmap/acting.md](../roadmap/acting.md).

## Command

Opens with the global shortcut, so it may take the keyboard. 440 wide. Caption: "Command".

- **Input:** 40 tall, a search icon, text at title size, a hairline below.
- **Results:** grouped under tertiary captions. "Waiting for you" comes first, then "Sessions", then "Blossom".
- A result is a row: a tile or an icon, the action, and a keycap or a count at the trailing edge. The selected result has the raised fill and the accent border.
- A plugin's commands form their own group, named after the plugin and placed after "Waiting for you". Each result carries the plugin's tile.
- With nothing typed, the sessions of a project are one project row, as in peek, that opens in place. Once something is typed every session is a result of its own, named `blossom · ci`.

Footer: "Opened with the global shortcut", then `↑↓` move and `esc` close.

## Plugin panel

Opened from a plugin's command or indicator. The standard frame, with the plugin's name as the caption.

A header with the plugin's tile at 28, a title and one secondary line. Then blocks, and only these: rows, chips, a code block, buttons, meters, links and timers. The plugin describes them and Blossom draws them, so a plugin panel looks like every other panel.

The last two, and the state of a row, are built from parts the design already has; [../roadmap/blocks.md](../roadmap/blocks.md) says why these and no others, and the measures are built choices in [tokens.md](tokens.md).

- **A row with a state** starts with the status icon of a step of a run in detail: the working ring, the green check, the red cross, or the small tertiary dot for one waiting or skipped. A plugin never shows "needs you".
- **A meter** is a row with its label and its value, and under it a bar as long as the block, in the colors of the stage bar: the part done in the text color over white 16%. An amount that is not known is the whole bar at half strength, still.
- **A timer** is a row whose trailing value is a timer, see Timer in [components.md](components.md): the title, an optional secondary line, and the time at caption size in secondary, counting down to a moment or up from one. A countdown stops at `0:00`.
- **A link** is a raised line, like a secondary button as wide as the block: its label, and under it the whole address in Geist Mono, never cut. It opens the address in the browser.

None of them takes a state color but the status icon, none is light like the primary button, and none carries a keycap: a plugin panel never looks like a request.

## First launch

There is no onboarding window. Blossom introduces itself from the notch, in three panels of 380 with the standard frame and no footer of keys. The values are in [tokens.md](tokens.md).

The caption is never cut. Beside the hardware notch each side of the strip is half of what the notch leaves, 95 beside a notch of 190, and "Keyboard · 3 of 3" needs 91 after the margin of 12. So the panel of the introduction grows, on both sides, by what its caption needs: 396 beside a notch of 190, 391 beside 185, never less than 380. The stack of tiles stays on the other side and loses nothing. A test measures the three captions beside notches of 185 and 190.

1. **Welcome · 1 of 3.** The mark at 44 in the accent, "Blossom lives up here" at the welcome title size, the paragraph "While an agent works, you will see it next to the notch. When one needs you, it says so. The rest of the time this is just your notch." in secondary, and a primary button "Find my agents", 32 high, with the `↩` keycap.
2. **Agents · 2 of 3.** One row of 42 per agent: its tile at 20 with its logo, its name, "Found on this Mac" or "Not installed" on a second line, and a checkbox. A found agent starts checked; one that is not installed has its name in secondary, its second line in tertiary and its checkbox at half strength, and cannot be checked. The first strip stacks the tiles of the checked agents where the ear's would be. Footer, under a hairline: a link "Bring your own agent" and a primary "Continue", 28 high, with the `↩` keycap.
3. **Keyboard · 3 of 3.** "Press" at the welcome title size followed by the shortcut in large keycaps, the sentence "Blossom never takes your keyboard by itself. This shortcut is how you hand it over, from any app.", and a field 32 high on the raised fill with a 2 point accent border, a turning ring and "Waiting for you to press it". The first strip stacks the tiles of the agents being connected. Pressing the shortcut finishes. Footer: links "Use another shortcut" and "Skip".

Built as drawn. The differences, each listed in [../roadmap/README.md](../roadmap/README.md#provisional-decisions):

- The keycap on a light button keeps the color of the label, as on the request panel, not the grey of the design.
- The tile of Gemini CLI takes the colors its adapter announces, `#8E75B2`, not the blue of the design.
- The agents step has twenty-two rows: OpenCode, Copilot CLI, Antigravity CLI, Grok Build, Kiro CLI, Kimi Code, Mistral Vibe, Qoder CLI, Qwen Code, ZCode, Devin CLI, CodeBuddy Code, Droid, Codewhale, Hermes Agent, Trae, QoderWork and QwenWork join the four drawn, and the fourth is named "Cursor", as drawn, for the Cursor CLI.
- Until Blossom has looked, a row says "Looking on this Mac" and cannot be checked.
- Past eight rows and a half the list scrolls, so the footer stays in the window; a test of the app measures the step with every agent Blossom includes.
- The ring stands still under Reduce Motion.

Sound and haptics are not asked here. They keep their defaults and live in settings. Opening at login is not asked either; it is in the General pane, see [../decisions/login.md](../decisions/login.md).
