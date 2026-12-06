import AppKit
import Bridge
import Carbon.HIToolbox
import SwiftUI
import Testing

@testable import Platform
@testable import Presentation

@MainActor
struct WhatChangedTests {
  private let jump = Intent.jumpToTerminal(sessionIdentifier: "aurora-session")

  @Test func whatChangedDrawsItsCountsInTheirColorsAboveTheField() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false)) { $0.showsTheReply() }
    let height = bench.height

    try await bench.update(ReplyBench.reply(isWorking: false, changes: Self.changes(count: 3))) {
      $0.showsTheReply() && $0.height > height
    }
    try await Eventually.wait(every: Eventually.drawing) { hasRemovedLines(in: bench) }

    #expect(hasRemovedLines(in: bench))
    #expect(
      ReplyChangesView.spoken(Self.changes(count: 3).files[1])
        == "reducer1.rs, 48 lines added, 12 removed, new")
    #expect(
      ChangesTallyView.spoken(Self.changes(count: 3))
        == "3 files, 144 lines added, 36 removed, not committed")
  }

  @Test func withoutChangesThereIsNoBlock() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false, changes: Self.changes(count: 3))) {
      $0.showsTheReply()
    }
    let height = bench.height

    try await bench.update(ReplyBench.reply(isWorking: false)) {
      $0.showsTheReply() && $0.height < height
    }

    try await Eventually.wait(every: Eventually.drawing) {
      hasDrawnTheTile(in: bench) && !hasRemovedLines(in: bench)
    }
    #expect(bench.height < height)
    #expect(hasDrawnTheTile(in: bench))
    #expect(!hasRemovedLines(in: bench))
  }

  @Test func twoHundredFilesScrollInsideAPanelThatStaysInTheWindowAndTheFieldStillTakesAReply()
    async throws
  {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false, changes: Self.changes(count: 200))) {
      $0.showsTheReply()
    }

    let region = try #require(bench.region?.frame)
    let field = try #require(bench.field)
    #expect(bench.canvas.contains(region))
    #expect(field.minY >= 0 && field.maxY <= bench.canvas.height)
    _ = try #require(bench.editor)
    bench.type("Run the tests")
    bench.press(kVK_Return, "\r")
    #expect(
      bench.sent == [
        .act(intent: .reply(sessionIdentifier: "aurora-session", prompt: "Run the tests"))
      ])
  }

  @Test(arguments: [true, false])
  func theControlOfWhatChangedGoesWhereTheSessionRunsOnlyWhenItCan(canJump: Bool) async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(
      ReplyBench.reply(
        isWorking: false, changes: Self.changes(count: 3), canJumpToTerminal: canJump)
    ) { $0.showsTheReply() }

    try await Eventually.click(
      in: bench.panel, within: { bench.region?.frame },
      along: {
        Eventually.down($0.maxX - ThemeSpacing.panelEdge - ThemeSizes.control / 2, of: $0)
      },
      avoiding: {
        bench.field.map { CGRect(x: 0, y: 0, width: bench.canvas.width, height: $0.maxY) }
      },
      until: { !bench.sent.isEmpty }
    )

    #expect(bench.sent == (canJump ? [jump] : []))
  }

  private static func changes(count: Int) -> SessionChanges {
    let files = (0..<count).map { index in
      ChangedFile(
        name: "reducer\(index).rs",
        kind: index == 1 ? .added : .modified,
        added: 48,
        removed: 12
      )
    }
    return SessionChanges(
      files: files,
      unlisted: 0,
      fileCount: UInt32(count),
      added: UInt32(48 * count),
      removed: UInt32(12 * count),
      commits: 0
    )
  }

  private func bitmap(of bench: ReplyBench) -> NSBitmapImageRep? {
    guard let view = bench.panel.contentView,
      let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds)
    else { return nil }
    view.cacheDisplay(in: view.bounds, to: bitmap)
    return bitmap
  }

  private func hasRemovedLines(in bench: ReplyBench) -> Bool {
    hasRed(in: bench) { $0.minY + bench.model.notchSize.height..<$0.maxY }
  }

  private func hasDrawnTheTile(in bench: ReplyBench) -> Bool {
    hasRed(in: bench) { $0.minY..<$0.minY + bench.model.notchSize.height }
  }

  private func hasRed(in bench: ReplyBench, between band: (CGRect) -> Range<CGFloat>) -> Bool {
    guard let region = bench.region?.frame, let bitmap = bitmap(of: bench) else { return false }
    let scale = CGFloat(bitmap.pixelsWide) / bench.canvas.width
    let columns = Int(region.minX * scale)..<Int(region.maxX * scale)
    let rows = Int(band(region).lowerBound * scale)..<Int(band(region).upperBound * scale)
    return rows.contains { row in
      columns.contains { column in
        guard let pixel = bitmap.colorAt(x: column, y: row)?.usingColorSpace(.deviceRGB) else {
          return false
        }
        return pixel.redComponent > 0.75 && pixel.greenComponent < 0.5
          && pixel.blueComponent < 0.45
      }
    }
  }
}
