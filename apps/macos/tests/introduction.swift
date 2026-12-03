import Bridge
import Foundation
import Testing

struct IntroductionTests {
  @Test(.timeLimit(.minutes(1)))
  func aNotchWithoutAConfigurationIntroducesItselfOnceAndConnectsOnlyWhatIsMarked() async throws {
    let folder = FileManager.default.temporaryDirectory
      .appending(path: "blossom-introduction-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appending(path: "configuration.json")
    let core = try Core.start(
      configurationPath: file.path, applicationPath: folder.path, homePath: folder.path)
    var snapshots = core.snapshots().makeAsyncIterator()
    func introduction(when isReached: (Introduction?) -> Bool) async -> Introduction? {
      while let snapshot = await snapshots.next() {
        let shown = Self.introduction(of: snapshot)
        if isReached(shown) {
          return shown
        }
      }
      return nil
    }

    let welcome = await introduction { $0 != nil }
    #expect(welcome?.step == .welcome)
    #expect(welcome?.position == 1)
    #expect(welcome?.count == 3)
    #expect(FileManager.default.fileExists(atPath: file.path))

    core.send(intent: .continueIntroduction)
    let agents = await introduction {
      $0?.step == .agents && $0?.agents.allSatisfy { $0.installation != .looking } == true
    }
    #expect(
      agents?.agents.map(\.tile.displayName)
        == [
          "Claude Code", "Codex", "Gemini CLI", "Cursor", "OpenCode", "Copilot CLI",
          "Antigravity CLI", "Grok Build", "Kiro CLI", "Kimi Code", "Mistral Vibe", "Qoder CLI",
          "Qwen Code", "ZCode", "Devin CLI", "CodeBuddy Code", "Droid", "Codewhale", "Hermes Agent",
          "Trae", "QoderWork", "QwenWork",
        ]
    )
    #expect(agents?.agents.allSatisfy { $0.isMarked == ($0.installation == .found) } == true)
    let marked = agents?.agents.filter(\.isMarked) ?? []
    for agent in marked {
      core.send(intent: .manageConnection(intent: .mark(adapter: agent.adapter, isMarked: false)))
    }
    let unmarked =
      marked.isEmpty
      ? agents : await introduction { $0?.agents.allSatisfy { !$0.isMarked } == true }
    #expect(unmarked?.chosen.isEmpty == true)

    core.send(intent: .continueIntroduction)
    let keyboard = await introduction { $0?.step == .keyboard }
    #expect(keyboard?.shortcut.key == "Space")
    #expect(keyboard?.shortcut.holdsOption == true)
    #expect(keyboard?.chosen.isEmpty == true)

    core.send(intent: .toggleCommandBar)
    _ = await introduction { $0 == nil }

    let restarted = try await Self.firstSnapshot(
      of: Core.start(
        configurationPath: file.path, applicationPath: folder.path, homePath: folder.path)
    )
    #expect(restarted?.mode == .idle)
    #expect(restarted?.adapters.isEmpty == true)
    #expect(!FileManager.default.fileExists(atPath: folder.appending(path: ".claude").path))
  }

  @Test(.timeLimit(.minutes(1)))
  func anIntroductionThatIsClosedDoesNotComeBack() async throws {
    let folder = FileManager.default.temporaryDirectory
      .appending(path: "blossom-introduction-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appending(path: "configuration.json")
    let core = try Core.start(
      configurationPath: file.path, applicationPath: folder.path, homePath: folder.path)
    #expect(await Self.firstSnapshot(of: core).flatMap(Self.introduction) != nil)

    core.send(intent: .closeIntroduction)

    let closed = await Self.firstSnapshot(of: core)
    #expect(closed?.mode == .idle)
    let restarted = try await Self.firstSnapshot(
      of: Core.start(
        configurationPath: file.path, applicationPath: folder.path, homePath: folder.path)
    )
    #expect(restarted?.mode == .idle)
  }

  private static func firstSnapshot(of core: Core) async -> Snapshot? {
    for await snapshot in core.snapshots() {
      return snapshot
    }
    return nil
  }

  private static func introduction(of snapshot: Snapshot) -> Introduction? {
    guard case .panel(.introduction(let introduction)) = snapshot.mode else { return nil }
    return introduction
  }
}
