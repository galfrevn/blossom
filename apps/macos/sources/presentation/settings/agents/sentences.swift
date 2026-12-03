import Bridge
import SwiftUI

enum AdapterSentences {
  static func leftAlone(_ fault: HooksFault) -> LocalizedStringKey {
    switch fault {
    case .notJson:
      "Its configuration file is not plain JSON, so Blossom left it as it was."
    case .notToml:
      "Its configuration file is not valid TOML, so Blossom left it as it was."
    case .notYaml:
      "Its configuration file is not valid YAML, so Blossom left it as it was."
    case .turnedOff:
      "Its configuration file turns its hooks off, so Blossom left it as it was."
    case .notUnderstood:
      "Its configuration file has a shape Blossom does not know, so Blossom left it as it was."
    case .tooLarge:
      "Its configuration file is too large for Blossom to change."
    case .hardLinked:
      "Its configuration file has other hard links, so Blossom left it alone."
    case .notAFile:
      "Its configuration file is a folder or a link to nothing, so Blossom left it alone."
    case .notYours:
      "Its configuration file belongs to another user, so Blossom left it alone."
    case .readOnly:
      "Its configuration file is read-only, so Blossom left it as it was."
    case .unreadable:
      "Blossom could not read its configuration file."
    case .changedMeanwhile:
      "Its configuration file changed while Blossom was writing it, so nothing was written."
    case .notWritten:
      "Blossom could not write its configuration file, so it is as it was."
    case .missingTemplate:
      "Blossom could not find the files of this adapter."
    }
  }

  static func repair(_ hooks: Hooks) -> LocalizedStringKey? {
    switch hooks {
    case .absent: "Its hooks are not in place, so its sessions do not reach Blossom."
    case .partial: "Some of its hooks are missing."
    case .outdated: "Its hooks are not the ones this Blossom installs."
    case .unknown, .notNeeded, .complete, .leftAlone: nil
    }
  }

  static func requirement(of adapter: IncludedAdapter) -> LocalizedStringKey? {
    switch adapter {
    case .claude: "Claude Code runs its hooks only in folders you trusted in it."
    case .codex: "Codex runs these hooks once you trust them: open /hooks in Codex."
    case .gemini: "Gemini CLI runs its hooks only in folders you trusted in it."
    case .codeBuddy:
      "CodeBuddy Code runs changed hooks once you review them: open /hooks in CodeBuddy Code."
    case .cursor:
      "If its sessions do not show, your Cursor may read hooks only from a project: put them in its .cursor/hooks.json."
    case .hermes:
      "Hermes asks once before it runs each of these hooks: start hermes chat in a terminal and allow them."
    case .trae:
      "In Trae, open Settings > Hooks, turn its global hooks on and choose Run Automatically Locally: in its sandbox they may not reach Blossom."
    case .qoderWork:
      "QoderWork reads its hooks only when it starts: quit it and open it again."
    case .qwenWork:
      "QwenWork reads its hooks only when it starts: quit it and open it again."
    case .openCode, .copilot, .antigravity, .grok, .kiro, .kimi, .vibe, .qoder, .qwen, .zCode,
      .devin, .droid, .codewhale,
      .actions:
      nil
    }
  }
}
