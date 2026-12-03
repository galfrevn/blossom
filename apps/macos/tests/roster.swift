import AppKit
import Bridge
import Foundation
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct IntroductionRosterTests {
  private static let tallestNotch: CGFloat = 38

  @Test(.timeLimit(.minutes(1)))
  func theAgentsStepFitsUnderTheNotchWithEveryAgentBlossomIncludes() async throws {
    let folder = FileManager.default.temporaryDirectory
      .appending(path: "blossom-roster-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }
    let core = try Core.start(
      configurationPath: folder.appending(path: "configuration.json").path,
      applicationPath: folder.path,
      homePath: folder.path
    )
    var snapshots = core.snapshots().makeAsyncIterator()
    core.send(intent: .continueIntroduction)
    var agents: [IntroducedAgent] = []
    while agents.isEmpty, let snapshot = await snapshots.next() {
      if case .panel(.introduction(let introduction)) = snapshot.mode,
        introduction.step == .agents
      {
        agents = introduction.agents
      }
    }
    let roster = IntroductionRosterView(
      agents: agents,
      accent: .bloom,
      mark: { _, _, _ in },
      bringOwnAgent: {},
      proceed: { _ in }
    )
    .frame(width: ThemeSizes.panelWidth)

    let hosting = NSHostingView(rootView: roster)
    try await Eventually.wait {
      hosting.layoutSubtreeIfNeeded()
      return hosting.fittingSize.height > ThemeSizes.introductionListLimit
    }
    let height = hosting.fittingSize.height

    #expect(agents.count == 22)
    #expect(height > ThemeSizes.introductionListLimit)
    #expect(height + Self.tallestNotch <= ThemeSizes.canvas.height)
  }
}
