# Adapter protocol

An adapter is a process Blossom launches. Both sides exchange JSON-RPC 2.0 messages over stdio.

Names and shapes follow the [Agent Client Protocol](https://agentclientprotocol.com) where they overlap. Blossom takes the role ACP calls the client and the adapter the role of the agent.

## Transport

- One message per line, UTF-8, no embedded newlines. A line is 1 MiB at most, without its end of line. The host skips a longer line, and one that is not UTF-8, like any message it does not know; an answer to `initialize` among them leaves the adapter starting until thirty seconds from its launch pass, see Version.
- Standard output carries protocol messages only. Adapters log to standard error.
- Object keys are `camelCase`; discriminator values are `snake_case`.
- Request identifiers are unsigned integers.
- The host skips messages it does not know, so adapters that use later additions keep working.
- When the host closes standard input, the adapter exits. That is how the host ends an adapter the user turned off or removed, and every adapter when Blossom quits; it kills one that is still there two seconds later.
- An adapter reads what the host writes. When more than 4 MiB of it wait unread, not counting what the pipe already holds, the host closes its input, kills it with its group and marks it stopped for that.
- The host reads 500 lines a second at most from one adapter, after a burst of 1000 that fills again while the adapter is quiet. An adapter that writes faster waits on its own standard output; nothing is lost.
- An adapter lists 128 sessions at most and has 32 pending requests at most, a question counting as a request. A dismissed session does not count until it is listed again. A `session/started`, an update that brings a dismissed session back or a request past either limit is not taken: Blossom stops the adapter with that reason, keeps its sessions as for an adapter that exits, and ends it.
- A manifest brings 16 agents at most. One with more is not taken: Blossom stops the adapter with that reason and ends it, as for a manifest it cannot read.
- Each adapter runs in a process group of its own. When its own process exits, or is killed, the host kills what is left of that group: the processes the adapter started and that stayed in it. A process that must outlive the adapter leaves the group, for example with `setsid`.

## Version

`protocolVersion` is a single integer that only changes on breaking changes. The current version is `1`.

The host sends the latest version it supports. The adapter answers with the same version if it supports it, otherwise with the latest it does. On a mismatch the host kills the adapter and marks it stopped, with that reason. An adapter that has not answered within thirty seconds of its launch is killed and marked stopped too, for not introducing itself.

An addition does not change the version. The status `requires_action`, `session/closed`, `$/cancel_request`, the `logo` of an agent, the `reason` of a status, the updates `session_info_update`, `activity_update`, `stages_update`, `subagents_update`, `context_update`, `plan` and `output_update`, the `branch`, the `project` and the `terminal` of `session_info_update`, the `url` of a session, `elicitation/create` with its several questions and its typed answers, the `kind` and the `content` of a tool call with `takesNote` on an option and `note` in its answer, and the `capabilities` of an agent with `session/new`, `session/prompt`, `session/cancel` and `session/close` and their answers and errors were added within version `1`.

Each of these is optional on both sides. A host that does not know a field skips it, as it skips any field, so an adapter that sends a terminal, what a request would do or an option that takes a note is shown by an older host as before; and an older host answers `cancel` to several questions or to a question without options, as to any question it cannot ask, so the agent asks in its own interface. An adapter that does not send them is never sent a note or a typed answer.

The requests that act on a session did not change it either, though they go from the host to the adapter: the host sends them only to an agent whose manifest declares the capability, so an adapter written before them never receives one and keeps working as it did, and an adapter that declares them against an older host is announced as without them, since that host skips the field.

The `limits` of an agent and the request `limits/read` were added the same way: the host asks only an agent whose manifest offers its limits.

## Messages

| Method | Direction | Kind | Origin |
|---|---|---|---|
| `initialize` | host → adapter | request | ACP |
| `session/started` | adapter → host | notification | Blossom |
| `session/update` | adapter → host | notification | ACP |
| `session/closed` | adapter → host | notification | Blossom |
| `session/request_permission` | adapter → host | request | ACP |
| `elicitation/create` | adapter → host | request | ACP |
| `$/cancel_request` | adapter → host | notification | ACP |
| `session/new` | host → adapter | request | ACP |
| `session/prompt` | host → adapter | request | ACP |
| `session/cancel` | host → adapter | notification | ACP |
| `session/close` | host → adapter | request | ACP |
| `limits/read` | host → adapter | request | Blossom |

### initialize

```json
{ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": { "protocolVersion": 1 } }
```

```json
{
  "jsonrpc": "2.0",
  "id": 0,
  "result": {
    "protocolVersion": 1,
    "manifest": {
      "displayName": "Mock",
      "agents": [
        {
          "agentId": "aurora",
          "displayName": "Aurora Code",
          "colors": { "background": "#d97757", "foreground": "#ffffff" },
          "logo": { "catalog": "jenkins" }
        }
      ]
    }
  }
}
```

One adapter may bring several agents. Colors are `#rrggbb` and identify the agent; they never carry state. The `displayName` of the manifest and of each agent is treated as a line, like a title, and cut to 40; one that is then blank makes the manifest unusable, like a color that is not one. The request panel names the adapter by its `displayName` under the header of each request, and marks an agent whose name, logo or colors look like those of an agent of another adapter; see "Which adapter asks" in [../product/notch.md](../product/notch.md).

The adapter of a CI/CD service announces the service in `agents`, with the same fields, and reports its runs as sessions of it. The host treats an agent and a service the same way; what makes a session a run is that it carries stages, see `stages_update` below. Why there is one list and not two is in [../decisions/services.md](../decisions/services.md).

`logo` is optional and has two forms. It carries exactly one of them. What a logo is and which names exist is in [../design/logos.md](../design/logos.md).

| Form | Meaning |
|---|---|
| `{ "catalog": "jenkins" }` | A logo Blossom ships, by its name: one lowercase word of letters and digits, 32 characters at most. A name the catalog does not have is not an error; the tile shows initials. |
| `{ "path": "M12 2a10 10 0 1 0 0 20z" }` | A logo the adapter sends: path data for a 24 by 24 box, as SVG writes the `d` attribute of a path. |

Path data is checked before it is kept. It must follow the grammar SVG gives path data: begin with a move, hold only the commands of a path (`M`, `L`, `H`, `V`, `C`, `S`, `Q`, `T`, `A`, `Z` and their lowercase forms), each with the numbers it takes, with white space or one comma between two numbers. It must also be 8192 characters long at most and hold no number above 1 000 000 in size. The radius of an arc is zero or at least 0.000001. It is one shape in one color, filled with the nonzero rule, the default of SVG: there is no fill, no stroke and no transform to send.

A logo the host cannot use does not cost the agent: the logo is dropped, the agent is announced and its tile shows initials. That covers path data that fails the check, a name that is not one word, a `logo` with both forms at once, and a `logo` in a form the host does not know. Nothing is logged. The message itself must still be JSON the host can read: an answer to `initialize` that the host cannot read as one, an error among them, and a manifest with a color that is not `#rrggbb`, get the adapter killed and marked stopped for its manifest.

`limits` is optional: the agent offers the usage limits of its plan, and says how it reads them. `files` reads them from files on the Mac, with no process and no network. `command` starts the agent's own command line, which reaches its provider: the host asks such an agent only while the user turned on "Start command lines to read limits", off by default. A value the host does not know, or one that is not a string, is dropped like an unknown logo, and the agent is announced without limits. See `limits/read` below.

```json
{ "agentId": "codex", "displayName": "Codex", "colors": { "background": "#f2f2f0", "foreground": "#000000" }, "limits": "files" }
```

The Agent Client Protocol has no logo for an agent. Its second version gives an `Icon` to resource links: a URI to an image, `https:` or `data:`, with a media type and sizes. Blossom does not reuse that shape, because it draws only a shape it was handed and never loads or decodes a file; see [../decisions/logos.md](../decisions/logos.md).

### session/started

In ACP the client creates sessions. Blossom observes sessions that agents start on their own, so the adapter announces them.

A session identifier, like an agent identifier, only has to be unique within its adapter. The host keeps the identifiers of each adapter apart, so two adapters can use the same ones, and an adapter can only name the sessions it started and the agents it announced: a message about a session it did not start is ignored like one about a session the host does not know, and a request in one is answered `cancelled`. Nothing of this travels on the wire.

```json
{ "jsonrpc": "2.0", "method": "session/started", "params": { "sessionId": "aurora-refactor", "agentId": "aurora" } }
```

`url` is optional: the page of the session in its own service, such as the page of a run on GitHub, where the user re-runs or cancels it. Blossom opens it in the browser and never loads it. Only an `https:` address of 2048 characters at most, with a host, written in printable ASCII with no space, is kept, so no invisible or reordering character can make it read as another; any other is dropped and the session starts without one. It must still be a string.

```json
{ "jsonrpc": "2.0", "method": "session/started", "params": { "sessionId": "nimbus-main", "agentId": "nimbus", "url": "https://ci.example.com/runs/1" } }
```

### session/update

The ACP notification, with a Blossom variant of `sessionUpdate`.

```json
{
  "jsonrpc": "2.0",
  "method": "session/update",
  "params": {
    "sessionId": "aurora-refactor",
    "update": { "sessionUpdate": "status_update", "status": "completed" }
  }
}
```

| Status | Meaning |
|---|---|
| `working` | The agent is doing something. |
| `requires_action` | The agent waits for the user and raised no request. ACP gives that state the same name. The session needs you, like one with a pending request. |
| `completed` | The agent finished what it was asked and it is the user's turn: the end of a turn, `end_turn` in ACP. The session is still open. |
| `failed` | The agent stopped on an error. |

A later update replaces the status, whichever it was, also for a session the user dismissed: the notch keeps it and shows it when the session comes back, which `working` and `requires_action` make it do at once. The notch remembers the hundred sessions dismissed last. One dismissed before them is treated as a session the host does not know: an update of it is ignored, and a request of it is answered `cancelled` at once, see `session/request_permission` below. The activity of a dismissed session is not kept; send it after the status that brings the session back. No status ends a session: `session/closed` does.

A run of a CI/CD service is a session like any other, and its status means the same: `working` while it runs, `completed` when it passed, `failed` when it failed. A run that waits for a manual approval raises a `session/request_permission`, like an agent. A run cancelled in the service is closed with `session/closed`.

A status may say why, in the agent's own words:

```json
{ "sessionUpdate": "status_update", "status": "failed", "reason": "The build broke" }
```

`reason` is optional. The host shows it next to a session that waits or failed, and forgets it with the next status. The host also notes the moment each status arrives, with its own clock: that is where the time a session has been working comes from.

The same notification names a session, with the update ACP calls `session_info_update`:

```json
{
  "jsonrpc": "2.0",
  "method": "session/update",
  "params": {
    "sessionId": "aurora-refactor",
    "update": { "sessionUpdate": "session_info_update", "title": "Refactor the reducer" }
  }
}
```

Blossom adds an optional `branch` to it: the branch the session works on, or the run runs for. Peek shows it after the title, in secondary. Blossom also adds an optional `project`: the repository or folder the session belongs to, as short as the adapter can make it, such as the name of a repository without its owner. Where a session is named alone Blossom shows it before the title, `blossom · ci`, and two or more sessions of one agent with the same project stack in one row of peek and of the command bar, which already says the project, so their rows show the title alone. Every field is optional, a field that is missing or blank changes nothing, and each one replaces the one before. The host cleans `project` as a line, like the title.

```json
{ "sessionUpdate": "session_info_update", "title": "ci", "branch": "main", "project": "blossom" }
```

`project` did not change the version: it is an addition, an adapter that does not send it is shown as before, and a host that does not know it skips it, as it skips any field it does not know.

`terminal`, also Blossom's own and optional, says where the session runs, so the user can go to it from the notch. It is an object of optional fields, each kept only when it passes its check, and a later one replaces the one before. The host shows none of it and keeps it in memory with the session; see [../decisions/place.md](../decisions/place.md).

```json
{
  "sessionUpdate": "session_info_update",
  "terminal": {
    "device": "/dev/ttys004",
    "processes": [4821, 4790, 702],
    "program": "iTerm.app",
    "bundleIdentifier": "com.googlecode.iterm2",
    "itermSession": "w0t1p0:6F0E5C1A-2B3D-4E5F-8A9B-0C1D2E3F4A5B",
    "tmuxSocket": "/private/tmp/tmux-501/default",
    "tmuxPane": "%3"
  }
}
```

| Field | Holds | Kept when |
|---|---|---|
| `device` | The terminal device of the session | `/dev/tty` and 1 to 16 lowercase letters and digits |
| `processes` | The processes from the parent of the hook upward, nearest first | Positive numbers of 32 bits; the first 16 |
| `program` | `TERM_PROGRAM` | 1 to 128 of letters, digits and `. _ - : % @ , + =` |
| `bundleIdentifier` | `__CFBundleIdentifier`, the application that started the shell | 1 to 128 of letters, digits, `.` and `-` |
| `itermSession` | `ITERM_SESSION_ID` | As `program` |
| `tmuxSocket`, `tmuxPane` | The socket of `TMUX`, before its first comma, and `TMUX_PANE` | A socket is an absolute path of 256 characters at most of letters, digits and `/ . _ - @ , + =`, with no `..`; a pane as `program` |
| `weztermSocket`, `weztermPane` | `WEZTERM_UNIX_SOCKET` and `WEZTERM_PANE` | As for tmux |
| `kittySocket`, `kittyWindow` | The path of a `unix:` address in `KITTY_LISTEN_ON`, and `KITTY_WINDOW_ID` | As for tmux |
| `zellijSession`, `zellijPane` | `ZELLIJ_SESSION_NAME` and `ZELLIJ_PANE_ID`, sent only when `ZELLIJ` is set | As `program` |
| `cmuxSurface` | `CMUX_SURFACE_ID` | As `program` |
| `zed` | Whether `ZED_TERM` is `true` | A boolean |

A field that fails its check is dropped alone; a terminal with nothing left, or one that is not an object of these types, is dropped and the rest of the update stays. When the user asks to go to the terminal of a session, the host goes to its tab or its pane where it can, and otherwise brings its application forward; see [../decisions/jumping.md](../decisions/jumping.md).

A session says what it is doing with a Blossom variant, `activity_update`:

```json
{
  "sessionUpdate": "activity_update",
  "activity": "Running the tests",
  "progress": { "completed": 118, "total": 240 }
}
```

`activity` is one short line in the agent's own words. The host treats it, like the title and the reason of a session, as a line. White space, line and paragraph separators and control characters separate words, and the words are joined by single spaces. The characters that hide or reorder text are dropped: the soft hyphen, the zero width space, the direction marks, embeddings, overrides and isolates, the invisible operators, the interlinear annotation characters and the tag characters. The joiners that shape an emoji or a script are kept; the flag of a region, such as the one of Scotland, is drawn without its tags, as a plain black flag. What draws nothing at the start of a line is dropped before the line is cut. A line longer than 240 Unicode scalar values is cut to at most 239, without the spaces, fillers and joiners at the end of the cut, and ends in an ellipsis. A line with nothing to draw, only spaces, fillers such as the braille blank, joiners, variation selectors or characters the system ignores, counts as blank, also when it is long enough to be cut. The codes of a terminal, such as the ones that color text, are not understood: their escape character separates words like any control character, so `build\u{1b}[31mfailed` reads `build [31mfailed`. `progress` is optional and only for a step that can be counted: two unsigned integers, a `total` above zero and a `completed` that does not pass it. A progress of two unsigned integers that do not make sense together, a total of zero or a completed above the total, is ignored and the activity stays. A progress that is not two unsigned integers of 64 bits, a negative number, a fraction, a string, a missing member or a number above that range, makes the message invalid, and the host drops the whole message like any other invalid one: the activity before it stays on screen. A later update replaces both, and an update whose activity is blank withdraws them, for an agent that is thinking again. A status that differs from the one before forgets them too; repeating the same status does not, so send the status first and the activity after it. Live shows them for the working session it shows, and peek shows the progress of a working row.

The title is what a list of sessions shows. A later one replaces it, and a session that never sends one is listed as untitled. An update without a title changes nothing.

#### stages_update

A Blossom variant of `sessionUpdate` that gives a run its stages, in order. It takes after the `plan` update of ACP: every update carries the whole list, and the host replaces the stages it had with it. An empty list takes them away.

```json
{
  "jsonrpc": "2.0",
  "method": "session/update",
  "params": {
    "sessionId": "nimbus-main",
    "update": {
      "sessionUpdate": "stages_update",
      "stages": [
        { "name": "build", "status": "completed" },
        { "name": "test", "status": "in_progress" },
        { "name": "deploy", "status": "pending" }
      ]
    }
  }
}
```

| Stage status | Meaning |
|---|---|
| `pending` | The stage has not started. The name and the meaning are those of ACP. |
| `in_progress` | The stage runs. The name and the meaning are those of ACP. |
| `completed` | The stage passed. |
| `failed` | The stage failed. |
| `skipped` | The stage did not run, or did not run to its end, and did not fail: it was skipped by a condition, or cancelled after another failed. |

ACP has no `failed` and no `skipped` for an entry of a plan, and its entries carry a priority that a stage has none of, so the update is Blossom's own. The stages do not decide the status of the run: the adapter reports both. A stage whose status is a string the host does not know is read as `pending`, a stage that waits: it counts among the stages of the run and can be the stage the run is at, and a status added later shows on an older host as a stage that waits. A status that is not a string, and a stage without one, make the update invalid, and the host skips it whole like any message it cannot read. An adapter still maps what its service says onto these five, as GitHub's `cancelled` becomes `skipped`. The host puts no limit on the number of stages or on the length of a name. An update for a session the host does not know is ignored.

#### What detail shows

Four more variants of `sessionUpdate` give the detail panel and peek what a session does: how many subagents it runs, its context, the steps of its turn and the lines it printed. They are specified in [../roadmap/detail.md](../roadmap/detail.md), and this section says what the host does with them. An update for a session the host does not know is ignored; one for a session the user dismissed is kept, and shown when the session comes back.

Each carries the whole of what it describes, except output, which is appended. A message whose shape is wrong, a member missing or of the wrong type, a number outside its range or a status the host does not know, is dropped whole, and what was shown stays. A list longer than its limit is not an error: the host cuts it.

What a turn forgets: a status `working` for a session that was `completed` or `failed` starts a new turn and forgets the steps and the output, and keeps the context and the number of subagents. No other status forgets anything, so the steps and the output of a turn that failed can still be read. `session/closed` forgets all of it, and so does a second `session/started` for the same session. A turn is only what the statuses say: a session that stays `working` from one prompt to the next runs the steps and the output of both together.

```json
{ "sessionUpdate": "subagents_update", "running": 2 }
```

`running` is how many subagents of the session work now, an unsigned integer of 32 bits; zero withdraws it. Peek shows it as a chip on the row of a session while the session works and has no request, and never while it is done, failed or needs you, see [../decisions/subagents.md](../decisions/subagents.md).

```json
{ "sessionUpdate": "context_update", "context": ["blossom", "macos/detail"] }
```

`context` is a list of short labels, such as the folder and the branch, in the order to draw them, and an empty list withdraws them. Each label is cleaned as a line, like a title, and cut to 40, a label that is then blank is skipped, and the first 4 that remain are kept. The host does not know what a label is.

```json
{
  "sessionUpdate": "plan",
  "entries": [
    { "content": "Read the reducer", "priority": "medium", "status": "completed" },
    { "content": "Write the tests", "priority": "medium", "status": "in_progress" },
    { "content": "Run them", "priority": "medium", "status": "pending" }
  ]
}
```

The `plan` of the Agent Client Protocol: the steps of the turn, in order, each replacing the list before. `status` is `pending`, `in_progress` or `completed`, as in ACP, or `failed`, which Blossom adds. `priority` may be missing and may be any string, and the host does not read it. Each content is cleaned as a line and cut to 240, an entry that is then blank is skipped, and the last 50 are kept. The host notes, with its own clock, when a step began, the first plan in which it was `in_progress`, and when it ended, the first in which it was `completed` or `failed`. A step of the new list keeps the moments of the step before with the same content, paired in order, wherever it moved; one that goes back to `pending` loses both, and one that goes back to `in_progress` loses its end. A step that arrives finished has no beginning, and detail shows it no time.

```json
{ "sessionUpdate": "output_update", "text": "running 62 tests\ntest result: ok\n" }
```

`text` is appended to what the session printed in this turn, and an empty one adds nothing. The host keeps the last 64 KiB of a longer text, marks it cut and drops its first line, which may be half of one. It removes what a terminal reads and does not print: a control sequence, an escape and `[` up to the first character from `@` to `~`; a string command, an escape and `]`, `P`, `_`, `^` or `X`, up to a bell or an escape and `\`; any other escape with the character after it; a sequence the end of a text leaves unfinished, up to that end; and every control but the line feed and the carriage return, the ones from U+0080 to U+009F too. A tab becomes four spaces, and a line or paragraph separator a line feed. A line feed ends a line, a carriage return and a line feed are one line feed, also split between two texts, and a carriage return alone starts the line again, so a progress bar shows its last state. The characters that hide or reorder text are dropped. A line keeps its first 240 characters and its indentation, never wraps and is never given an ellipsis; a blank line is dropped. Detail shows the last 12 lines and the line being written.

Nothing of this is shown unless the user opens the detail of the session, and peek shows the number of subagents.

### session/closed

The counterpart of `session/started`: the user ended the session in the agent's own interface. ACP has `session/close`, a request the client sends. Here the adapter reports it, so only the word is shared.

```json
{ "jsonrpc": "2.0", "method": "session/closed", "params": { "sessionId": "aurora-refactor" } }
```

The host removes the session at once, with nothing left for the user to dismiss, and answers `cancelled` to each of its requests that was still pending. A session the host does not know is ignored. The message carries no reason: the host does the same whatever the reason.

### session/request_permission

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "session/request_permission",
  "params": {
    "sessionId": "borealis-tests",
    "toolCall": { "toolCallId": "borealis-tests-run", "title": "bun run test --filter notch" },
    "options": [
      { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
      { "optionId": "reject", "name": "Reject", "kind": "reject_once" }
    ]
  }
}
```

`toolCall.title` is what the user approves, shown first in the request panel, in a code block; what the call would do, below, is shown under it as an aid. So `title` says what the agent wants to do, in the agent's own words, with the command or the path in it: `rm -rf build`, not `Run a command`. ACP agents write it the same way. The command or the path still belongs in the title, also when `content` repeats it. It is what the user approves, so the host shows it as it would run: line breaks, tabs and spaces as they are, and every other character that acts, hides, reorders or draws nothing, such as a control character, a right-to-left override, a joiner, a filler or a space other than the plain one, by its code, `\u{202e}`, which the panel draws shaded so that the same six characters typed by the agent read differently. Every other character outside ASCII, an accented letter, a letter of Cyrillic or Greek that draws like a Latin one, a quote or a slash that looks like the ASCII one, a combining mark or a letter of a right-to-left script, is drawn as it is, underlined and isolated, so it cannot reorder what is around it. Past 8192 characters the host cuts the title and the request can still be rejected, put off or answered in the agent, never allowed in Blossom. The block scrolls; while it holds more than it shows, a line under it says so and the request cannot be allowed, by key or by click, until its end has been shown. Write the command first. The name of each option is treated as a line, like a title, and cut to 40. A request offers one to four options of four different kinds, each with an `optionId` of 1 to 128 characters, sent back as it is, and no two with the same `optionId` or with names that draw the same once what draws nothing is left out. The kind, not the name, gives an option its key, its place in the rows and whether it is drawn as the primary button: an adapter that names an `allow_once` option "Reject" gets a filled button that says Reject and answers to `A`. A request that breaks any of this, an option with a blank name or no option included, is answered `cancelled` at once and never shown, as a question Blossom cannot ask is: the agent asks in its own interface instead.

#### What a request would do

A tool call may also carry the `kind` and the `content` of ACP, so the panel shows what the call would do and not only its title. Both are optional.

```json
{
  "toolCallId": "edit-1",
  "title": "Edit /Users/you/blossom/src/main.rs",
  "kind": "edit",
  "content": [
    { "type": "diff", "path": "/Users/you/blossom/src/main.rs", "oldText": "fn a() {}", "newText": "fn b() {}" },
    { "type": "diff", "path": "/Users/you/blossom/src/new.rs", "oldText": null, "newText": "pub mod b;" }
  ]
}
```

```json
{
  "toolCallId": "plan-1",
  "title": "Leave plan mode and start on this plan",
  "kind": "switch_mode",
  "content": [{ "type": "content", "content": { "type": "text", "text": "## Refactor\n1. Split the reducer" } }]
}
```

| Content | Shown as |
|---|---|
| Entries of type `diff` | The changes of files, each named by the last part of its `path`, with the text before, or none for a new file, and after |
| Entries of type `content` holding a text, with the `kind` `execute` | The command, the texts joined by line breaks |
| The same, with the `kind` `switch_mode` | A plan, in Markdown |

Diffs come first: a call with diffs shows its diffs and no text. A text with another kind, or no kind, is not shown. `kind` is one of the ten of ACP, `read`, `edit`, `delete`, `move`, `search`, `execute`, `think`, `fetch`, `switch_mode` and `other`; a kind the host does not know counts as none. An entry the host cannot read, such as the `terminal` of ACP or an image, is dropped, and `content` that is not a list counts as empty; neither costs the request.

The host keeps 65,536 characters of it in all, line breaks left out, 2,000 lines and 1,000 characters on a line, cuts the rest and says it cut it. It shows every control character but the line feed and the tab, and every character that hides or reorders text, by its code, and turns a carriage return and a line feed into one line feed. It keeps it only while the request is pending, only in memory, and shows it only in the panel of that request; the user can turn it off, and then it is dropped as it arrives. The title is still what the user approves: a cut content does not stop an approval, a cut title still does. See [../decisions/content.md](../decisions/content.md).

An option may also say that its answer can carry a note for the agent, such as why a plan should change:

```json
{ "optionId": "keep", "name": "Keep planning", "kind": "reject_once", "takesNote": true }
```

The answer to that option may then carry `note`, what the user typed, never blank and 8 KiB at most. It is sent only with an option that takes one:

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "outcome": { "outcome": "selected", "optionId": "keep", "note": "Keep the tests in Rust" } } }
```

#### The answer

The host keeps the request pending until the user resolves it with one of the options it offered. Then it answers the adapter that asked, with the `id` of the request and the chosen option:

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "outcome": { "outcome": "selected", "optionId": "allow" } } }
```

The host gives every request an identifier of its own and matches the answer to the adapter and the `id` the request arrived with. `toolCallId` only has to mean something to the adapter: two pending requests may carry the same one.

A request that stops being pending without the user resolving it gets the other outcome ACP defines, which an adapter must accept:

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "outcome": { "outcome": "cancelled" } } }
```

The host sends it in three cases:

- The request names a session the host does not know: one the adapter never announced or one it closed. The host answers at once and the request is never pending. A session the user dismissed is known, if it is one of the hundred dismissed last: its request brings it back to the notch.
- The adapter closes the session with `session/closed` while the request is pending.
- The adapter cancels the request with `$/cancel_request`.

So a request the host could read gets exactly one response for as long as its adapter is there to read it. A request the host cannot read is skipped like any other message it does not know. When the standard output of the adapter ends, or when the host drops the adapter, the host drops the requests of that adapter that were still pending and sends nothing.

### elicitation/create

The ACP request that asks the user for something, which Blossom shows as one to four questions. Blossom reads form mode, scoped to a session, with one to four properties, each a question: a single choice of one to four options, titled with `oneOf` or untitled with `enum`, which the user may also answer by typing when the property says `takesText`; or a string property with no options, which the user answers by typing. Why this shape is in [../decisions/questions.md](../decisions/questions.md).

```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "elicitation/create",
  "params": {
    "sessionId": "aurora-session",
    "mode": "form",
    "message": "Which database should I use?",
    "requestedSchema": {
      "type": "object",
      "properties": {
        "answer": {
          "type": "string",
          "oneOf": [
            { "const": "postgres", "title": "Postgres" },
            { "const": "sqlite", "title": "SQLite" },
            { "const": "files", "title": "Keep the JSON files" }
          ]
        }
      },
      "required": ["answer"]
    }
  }
}
```

With one property, `message` is the question. The host reads it as a line, like a title, and cuts it to 240; the `title` of each option, or its value when it is untitled, is read the same way and cut to 40. The `const` is sent back as it is, so it means something only to the adapter; it is 128 characters at most. `toolCallId`, `required`, the `title` and `description` of a single property and the `description` of an option are not read.

Several properties are several questions asked together. `message` is then a line above them, and the `title` of each property is its question, read as a line and cut to 240. The host asks them in the order of the names of their properties, so name them in order, such as `answer1` to `answer4`:

```json
{
  "message": "Database · Table",
  "requestedSchema": {
    "type": "object",
    "properties": {
      "answer1": {
        "type": "string",
        "title": "Which database should I use?",
        "oneOf": [{ "const": "1", "title": "Postgres" }, { "const": "2", "title": "SQLite" }],
        "takesText": true
      },
      "answer2": { "type": "string", "title": "What should the table be called?" }
    },
    "required": ["answer1", "answer2"]
  }
}
```

`takesText` is Blossom's own: ACP and the schema it borrows have no way to offer options and a typed answer at once. An older host skips it and asks the choice alone.

The host keeps the question pending until the user answers every question it holds, and answers with the value of each option chosen, or what the user typed, 8 KiB at most and never blank, under the name of its property. A typed answer equal to the value of an option reads as that option:

```json
{ "jsonrpc": "2.0", "id": 2, "result": { "action": "accept", "content": { "answer": "sqlite" } } }
```

```json
{ "jsonrpc": "2.0", "id": 3, "result": { "action": "accept", "content": { "answer1": "2", "answer2": "users" } } }
```

In every case where a permission is answered `cancelled`, a question is answered `cancel`, the response ACP gives for a request dismissed without a choice:

```json
{ "jsonrpc": "2.0", "id": 2, "result": { "action": "cancel" } }
```

The host never answers `decline`. It also answers `cancel` at once, and shows nothing, when it can read the request and cannot ask it: another mode, such as `url`; a request scoped with `requestId` and no session; no property or more than four; several properties one of which has no title or a blank one; a property that is not a string, or that has both `oneOf` and `enum`; more than four options; a property name longer than 128; two options with the same value, or with names that draw the same once read and once what draws nothing is left out, such as a joiner or a blank braille cell; a blank question or name; or a value longer than 128. A request it cannot read at all is skipped like any other message it does not know. The host does not advertise `clientCapabilities.elicitation` in `initialize`.

### $/cancel_request

The ACP notification that cancels a request, sent by the side that sent the request. An adapter sends it to withdraw a permission request or a question the user answered somewhere else, such as the agent's own terminal. `requestId` is the `id` of that `session/request_permission` or `elicitation/create`.

```json
{ "jsonrpc": "2.0", "method": "$/cancel_request", "params": { "requestId": 1 } }
```

The request stops being pending and, as ACP requires, still gets its response, with the `cancelled` outcome, or `cancel` for a question:

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "outcome": { "outcome": "cancelled" } } }
```

A `requestId` that names no pending request of that adapter is ignored: one the host never saw, one it already answered, or one another adapter sent. So when a cancellation crosses the answer of the user, the adapter gets that answer and nothing else.

### Acting on a session

The host may ask an adapter to act on a session: start one, send it a prompt, cancel its turn and close it. These are the requests of the Agent Client Protocol in the other direction from the rest of this page: here the host sends and the adapter answers, as an editor and an agent do in ACP. Why Blossom acts at all, and where the user turns it on, is in [../decisions/acting.md](../decisions/acting.md); what each agent allows is in [../roadmap/acting.md](../roadmap/acting.md).

The host sends none of them unless two things hold: the agent of the session declared the capability in the manifest, and the user turned acting on for that agent, which is off by default. An adapter that declares nothing never receives one.

#### Capabilities

Each agent of the manifest may carry `capabilities`, each one a boolean that is `false` when missing:

```json
{
  "agentId": "aurora",
  "displayName": "Aurora Code",
  "colors": { "background": "#d97757", "foreground": "#ffffff" },
  "capabilities": { "start": true, "prompt": true, "cancel": true }
}
```

| Capability | The adapter takes |
|---|---|
| `start` | `session/new` for this agent, and `session/prompt` and `session/close` for the sessions it started that way |
| `prompt` | `session/prompt` for a session of this agent that Blossom did not start, such as one the user began in a terminal |
| `cancel` | `session/cancel` for any session of this agent |

A capability the host does not know is skipped. `capabilities` that is not an object of booleans counts as none, and the agent is announced as without it. The host reads the capabilities again with each manifest, so an adapter that stops declaring one loses it at its next start.

#### session/new

Start a session of an agent in a folder, as ACP, with the agent and how it asks before acting. `cwd` is an absolute folder the user chose; the host sends it after resolving its links, and only when it is an existing folder that is neither `/` nor the home folder. ACP's `mcpServers` is not sent.

```json
{ "jsonrpc": "2.0", "id": 1, "method": "session/new", "params": { "agentId": "aurora", "cwd": "/Users/you/blossom", "approval": "ask_before_commands" } }
```

| `approval` | The agent asks the user before |
|---|---|
| `ask_before_commands` | Running a command; edits may go without asking |
| `ask_before_edits` | Every edit and every command |

There is no value that asks nothing. Each adapter maps the two onto its tool, and the user's own allow rules of that tool still apply.

The adapter announces the session with `session/started`, as any session, and then answers with its identifier:

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "sessionId": "aurora-owned-1" } }
```

A session that arrives after the answer, or an identifier the adapter never announced, is shown as a session Blossom did not start, and the prompt that was to start it is not sent. The host waits thirty seconds for this answer; past them it counts the start as failed and drops a late answer, and the session the adapter may still announce is shown as one Blossom did not start.

#### session/prompt

Send what the user typed to a session, as ACP: a list of content blocks, of which Blossom sends one of type `text`, 64 KiB at most.

```json
{ "jsonrpc": "2.0", "id": 2, "method": "session/prompt", "params": { "sessionId": "aurora-owned-1", "prompt": [{ "type": "text", "text": "Run the tests" }] } }
```

The adapter reports the turn as any other, with `session/update`, and its permission requests and questions as any other. It answers when the turn ends, with ACP's `stopReason`: `end_turn`, `max_tokens`, `max_turn_requests`, `refusal` or `cancelled`.

```json
{ "jsonrpc": "2.0", "id": 2, "result": { "stopReason": "end_turn" } }
```

A turn may last as long as it needs: nothing times this answer out. The host sends one prompt at a time to a session, and, but for the first prompt of a session it just started, only to a session that finished its turn, `completed` or `failed`; what the user sends meanwhile waits in Blossom, in order, and leaves when the session stops. An adapter whose agent keeps a queue of its own may use it behind the same request.

#### session/cancel

Stop the turn a session is working on, as ACP. A notification, with no answer:

```json
{ "jsonrpc": "2.0", "method": "session/cancel", "params": { "sessionId": "aurora-owned-1" } }
```

The host sends it for any session of the agent that is working, whether or not a `session/prompt` of its own is pending: a turn the user started in a terminal is cancelled the same way. The adapter ends the turn and answers the pending `session/prompt`, if one is, with `stopReason: "cancelled"`. As ACP asks of a client, the host answers `cancelled` to every permission request and `cancel` to every question of that session still pending, at once. The session stays: a cancel ends a turn, not a session.

#### session/close

Close a session Blossom started, as ACP. Never sent for a session Blossom did not start: closing the user's terminal is not Blossom's.

```json
{ "jsonrpc": "2.0", "id": 3, "method": "session/close", "params": { "sessionId": "aurora-owned-1" } }
```

The adapter ends the agent, sends `session/closed`, and answers with an empty result:

```json
{ "jsonrpc": "2.0", "id": 3, "result": {} }
```

As for `session/new`, the host waits thirty seconds for the answer.

#### Errors

An adapter that cannot do what it was asked answers with a JSON-RPC error. The host reads the code; the message is for the adapter's own log, and the host does not show it.

```json
{ "jsonrpc": "2.0", "id": 2, "error": { "code": -32010, "message": "The terminal holds this session" } }
```

| Code | Meaning |
|---|---|
| `-32601` | The agent cannot do this, the method not found of JSON-RPC |
| `-32002` | The session is unknown, the resource not found of ACP |
| `-32010` | Another process holds the session, such as the terminal it is open in, and writing into it would fork its history; Blossom's own, in the range JSON-RPC keeps for servers |
| any other | Refused for another reason |

An answer the host cannot read as the result or the error of its request counts as refused. When the adapter stops, every request it had not answered fails with it, and nothing is sent again by itself.

### limits/read

The host asks an agent that offers its limits how much of them is used. ACP has nothing like it, so the request is Blossom's. The core decides when, never more than once a minute for an agent, see [../roadmap/limits.md](../roadmap/limits.md#when-the-core-asks), and only an adapter that announced `limits` for that agent is asked. Its identifier comes from the same count as the requests that act on a session, above zero, `0` being the one of `initialize`.

```json
{ "jsonrpc": "2.0", "id": 3, "method": "limits/read", "params": { "agentId": "codex" } }
```

The adapter answers with one of three statuses:

```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "result": {
    "status": "read",
    "windows": [
      { "bucket": "codex", "usedPercent": 62.4, "windowMinutes": 300, "resetsAt": 1796131800 },
      { "bucket": "codex", "usedPercent": 31, "windowMinutes": 10080, "resetsAt": 1796428800 }
    ]
  }
}
```

| Status | Meaning | The host |
|---|---|---|
| `read` | The windows of the plan as the adapter read them. | Keeps them in place of the ones before |
| `unavailable` | The plan has no limits to read: no sign-in, a key of an API, or nothing written yet. | Forgets the windows and asks again only after a session of that agent reports |
| `failed` | They could not be read now. | Keeps the windows and asks again after 5, then 15, then 30 minutes |

A window is the `bucket` it belongs to, a name of the agent's own such as `codex` or `five_hour`, cleaned as a line and cut to 40; `usedPercent`, a number that may have a fraction and may pass 100; `windowMinutes`, its length, an unsigned integer above zero; and `resetsAt`, when it resets, in Unix seconds. The host rounds the share to a whole number and caps it at 100, and drops a window with a blank bucket, a negative share, no length or a reset that has passed; the rest of the answer stays. The adapter maps what its source says onto this shape: a reset written as a date becomes seconds, a share written as a fraction becomes a percentage. An answer the host cannot read is skipped, and an answer that does not come within thirty seconds, as for `session/new`, counts as `failed`; one that comes later is ignored. An adapter that stops leaves its reads unanswered, and the host asks it again once it runs.

## JSON Schema

`bun run generate` writes the schema of every message to `crates/protocol/generated/schema.json`. Use it to write an adapter in a language without an SDK.

## TypeScript SDK

```ts
import { serve } from "@blossom/adapter";

await serve(manifest, (host) => {
  host.startSession({ sessionId: "first", agentId: "aurora" });
  host.updateSession("first", "completed");
});
```

| Method of `host` | Sends |
|---|---|
| `startSession(session)` | `session/started` |
| `updateSession(sessionId, status, reason)` | `session/update` with `status_update`. `reason` is optional |
| `nameSession(sessionId, title, branch, project)` | `session/update` with `session_info_update`. Each of the three is optional, so a change of branch can be sent without the title |
| `placeSession(sessionId, terminal)` | `session/update` with `session_info_update` and its `terminal` alone. Optional in the type, so a double of `Host` written before it still compiles |
| `reportActivity(sessionId, activity, progress)` | `session/update` with `activity_update`. `progress` is optional |
| `updateStages(sessionId, stages)` | `session/update` with `stages_update` |
| `reportSubagents(sessionId, running)` | `session/update` with `subagents_update` |
| `reportContext(sessionId, context)` | `session/update` with `context_update`, cut to the limits of the host |
| `reportPlan(sessionId, entries)` | `session/update` with `plan`, cut to the limits of the host, and only when it differs from the plan sent last in the turn: a status makes the SDK forget it |
| `reportOutput(sessionId, text)` | `session/update` with `output_update`, at most four times a second for a session: what is printed in between is joined and sent at the next quarter of a second, or before the next status of the session, and dropped when it closes |
| `closeSession(sessionId)` | `session/closed` |
| `requestPermission(request, withdrawal)` | `session/request_permission`, with its `content` cut to a little more than the limits of the host, so the message stays small and the host still says it was cut. The promise resolves with the outcome the host answers, with the `note` the user typed when the option takes one. |
| `askQuestion(question, withdrawal)` | `elicitation/create` in form mode, with the question as `message` and its options as one titled single choice named `answer`. The promise resolves with the option chosen, `{ outcome: "selected", optionId }`, or with `{ outcome: "cancelled" }` for any other answer. |
| `askQuestions(request, withdrawal)` | `elicitation/create` with one property for each of one to four questions, `answer` for one and `answer1` to `answer4` for several, each with its options and `takesText`. The promise resolves with `{ outcome: "answered", answers }`, one `{ optionId }` or `{ text }` for each question in order, or with `{ outcome: "cancelled" }`. Optional in the type, like `placeSession` |

`withdrawal` is an optional `AbortSignal`, for both. When it aborts, the SDK sends `$/cancel_request` for that request. The promise still resolves with the answer of the host, normally `cancelled`.

An adapter that acts on sessions declares `capabilities` on each agent of its manifest and passes a third argument to `serve`, an object with the handlers of what it declared; an adapter that offers the limits of a plan passes `readLimits` in the same object, and one that has something to tidy before it exits passes `stop`:

```ts
await serve(manifest, onReady, {
  newSession: async ({ agentId, cwd, approval }) => "aurora-owned-1",
  prompt: async ({ sessionId, text }, cancellation) => "end_turn",
  cancelTurn: async ({ sessionId, isPromptAborted }) => {},
  closeSession: async (sessionId) => {},
  stop: async () => {},
});
```

| Handler | Answers | Notes |
|---|---|---|
| `newSession(request)` | `session/new`, with the identifier it resolves with | Call `host.startSession` for it before resolving |
| `prompt(prompt, cancellation)` | `session/prompt`, with the `stopReason` it resolves with | `text` joins the text blocks of the prompt. `cancellation` aborts when the host sends `session/cancel` for that session; resolve with `"cancelled"` then |
| `cancelTurn(cancellation)` | Nothing: `session/cancel` is a notification | Called for every `session/cancel`, with the `sessionId` and `isPromptAborted`. Stop the turn of that session, whoever started it. When a `prompt` of that session is in flight, the SDK aborts its `cancellation` first, synchronously, and then calls `cancelTurn` with `isPromptAborted: true`, so an adapter whose `prompt` already stops the turn on abort does nothing more. A promise that rejects, or a throw, is written on standard error and changes nothing else |
| `closeSession(sessionId)` | `session/close`, with an empty result once it resolves | Call `host.closeSession` for it before resolving |
| `readLimits(agentId)` | `limits/read`, with the reading it resolves with | For an agent that offers `limits`. A promise that rejects answers `failed`, and an adapter without it answers `unavailable` |
| `stop()` | Nothing | Called once, when the host closes standard input, before the adapter exits: interrupt the turns of the sessions the adapter started, end a process it started. `serve` waits one second at most, under the two seconds the host waits before it kills the adapter, then exits whatever the promise does; a promise that rejects or does not settle in time is written on standard error. A handler that blocks the thread is killed by the host |

A handler that throws `new SessionRefusal(reason, message)` answers the error of its reason: `"unable"`, `"unknown"` or `"held"`. Any other error answers `-32603`, and a request without its handler `-32601`. An agent that declares `cancel` needs `cancelTurn` or `prompt`: with neither, `serve` throws before it reads anything, and the adapter does not start. With `prompt` alone, a cancel reaches only a turn that a prompt of Blossom started. `adapters/mock/source/steering.ts` implements every handler of acting and `stop`.

`adapters/mock` is a complete example: `source/main.ts` for agents and `source/pipeline.ts` for a CI/CD service.

An adapter whose agent reports through hooks that post to a socket, such as `adapters/claude`, `adapters/codex`, `adapters/gemini`, `adapters/cursor`, `adapters/copilot`, `adapters/antigravity`, `adapters/grok`, `adapters/kiro`, `adapters/kimi`, `adapters/vibe`, `adapters/qoder`, `adapters/qwen`, `adapters/zcode`, `adapters/devin`, `adapters/codebuddy`, `adapters/droid`, `adapters/codewhale`, `adapters/hermes`, `adapters/trae`, `adapters/qoderwork` and `adapters/qwenwork`, takes the rest from the SDK too. `listenForHooks` claims a Unix socket in a folder of the user with the rules of [../decisions/socket.md](../decisions/socket.md), answers an observation at once with nothing, and holds the one event that awaits a decision until the adapter decides or the time is over; `adapters/gemini`, `adapters/cursor`, `adapters/antigravity`, `adapters/grok`, `adapters/kimi`, `adapters/vibe`, `adapters/codewhale`, `adapters/hermes`, `adapters/trae`, `adapters/qoderwork` and `adapters/qwenwork` have no such event and hold nothing. A body of the type `application/x-www-form-urlencoded`, which `adapters/codewhale` posts, reaches `read` as an object of its fields, each a string; any other body is read as JSON. `processExists`, `withEveryCharacterVisible` and `isRecord` are the checks these adapters make. `terminalCapture` is the shell, as text, that finds where the session runs, and `terminalHeaders` the arguments of `curl` that send it, `Blossom-Terminal-Device`, `Blossom-Tmux-Pane` and the others; a hook that puts the first before its `curl` and the second among its arguments gets, from `listenForHooks`, the terminal its headers name, checked, as the third argument of `read`. Both name every variable with a default and print nothing. `adapters/claude`, `adapters/kimi` and `adapters/vibe` use them in the hook of a prompt. `SessionNames` names their sessions the same way: it takes the folder and the title of the prompt at each event of a session, reads the repository and the branch of the folder with `readRepository`, at most once every five seconds, and sends only what changed; `titleOfPrompt` takes the title out of a prompt, and `labelOfTool`, `shortLine` and `fileNameOf` make the words of a step. The rules are in [../decisions/names.md](../decisions/names.md).

The format of the hooks of Claude Code, which other agents copied, is read by one piece of the SDK, `sdks/adapter/source/format`, for `adapters/claude`, `adapters/qoder`, `adapters/qwen`, `adapters/zcode`, `adapters/devin`, `adapters/codebuddy`, `adapters/droid`, `adapters/trae`, `adapters/qoderwork` and `adapters/qwenwork`. `readHookEvent` takes a payload of that format, with `session_id`, `hook_event_name` and `transcript_path`, and drops it otherwise; `listenForHookEvents` listens for it and holds `PermissionRequest`. `HookSessionTracker` turns its events into sessions, turns, steps and subagents, holds a permission request until it is answered, withdrawn or out of time, and answers with `allow` or `deny` in `hookSpecificOutput.decision`. It takes a `HookAgent`: the identifier of the agent and `AgentTools`, the names of its tools that run a command, edit or write a file, and the words of the step of each, from which `titleOfToolCall` makes the title of a request and the request carries what the call would do. An agent with requests of its own, such as the questions and plans of Claude Code, adds `questionTools` and `requestIn`. `hookTemplate` writes the template of such hooks, so the test of an adapter compares the file it ships with it. The terminal a hook of a prompt finds is sent with `SessionPlaces`, as for the other adapters with hooks. An agent that changed the format takes a `HookDialect` as the last argument of `listenForHookEvents` and `readHookEvent`: whether a payload needs `transcript_path`, whether a `PostToolUse` whose `tool_response.success` is `false` is a failure, and the shape of the answer of a permission, as for Devin CLI; and, when the agent names its waits in words of its own, `notificationTypes`, which type of notification of the format each of its types is, and `eventsThatNotify`, the events of the agent that stand for a notification, as for Trae, QoderWork and QwenWork. Such an event reaches the tracker as a `Notification`, so a `PermissionRequest` named there makes the session need you and is never held. The default is the dialect of Claude Code. A template that names the variable of a folder in `folder` sends it in the header `Blossom-Folder`, kept in the shell only as an absolute path of plain characters, and `listenForHooks` checks it again and gives it to `read` as its fourth argument, the folder of a payload without `cwd`.

The SDK types in `sdks/adapter/source/protocol/` are written by hand. A change to a message in `crates/protocol` changes them in the same commit. Generating them from the JSON Schema becomes worth its dependency once the protocol outgrows a handful of messages.
