import AppKit
import Bridge
import Testing

@testable import Platform
@testable import Presentation

@MainActor
struct SettingsWindowTests {
  private let size = CGSize(width: 880, height: 560)
  private let farFromEveryScreen = CGPoint(x: -30000, y: -30000)

  private let preferences = Preferences(
    opensAtLogin: false,
    screen: .main,
    hidesInFullScreen: true,
    countsAppsThatFillTheScreen: false,
    hidesUntilNeeded: false,
    scheme: .light,
    accent: .sky,
    playsNeedsYouSound: true,
    playsFailedSound: false,
    playsDoneSound: true,
    playsHaptics: false,
    doneThreshold: .any,
    limitThreshold: .off,
    asksCommandLinesForLimits: false,
    commandShortcut: Shortcut(
      key: "Space",
      holdsCommand: false,
      holdsControl: false,
      holdsOption: true,
      holdsShift: false
    ),
    checksForUpdates: false,
    showsWhatRequestsWouldDo: true,
    showsWhatSessionsChanged: true,
    peekGrouping: .agent
  )

  @Test func itCanTakeTheKeyboard() {
    let window = SettingsWindow(title: "Blossom Settings", size: size)

    #expect(window.canBecomeKey)
  }

  @Test func itIsBuiltClosedAndCannotBeResizedOrMinimized() {
    let window = SettingsWindow(title: "Blossom Settings", size: size)

    #expect(!window.isVisible)
    #expect(window.styleMask.isDisjoint(with: [.resizable, .miniaturizable]))
    #expect(window.title == "Blossom Settings")
  }

  @Test func itShowsBlossomAsAnApplicationFromOpeningUntilItCloses() {
    var shown: [Bool] = []
    let window = SettingsWindow(title: "Blossom Settings", size: size) { shown.append($0) }
    window.alphaValue = 0
    window.ignoresMouseEvents = true

    window.close()
    #expect(shown.isEmpty)

    window.open()
    window.setFrameOrigin(farFromEveryScreen)
    #expect(window.isVisible)
    #expect(shown == [true])

    window.open()
    #expect(shown == [true, true])

    window.close()
    window.close()
    #expect(!window.isVisible)
    #expect(shown == [true, true, false])
  }

  @Test func itKeepsTheSizeOfTheDesignAndPaintsAllOfItOnceItIsOnScreen() async throws {
    let window = SettingsWindow(title: "Blossom Settings", size: ThemeSizes.settingsWindow)
    let model = SettingsModel(
      version: "0.1.0",
      send: { _ in },
      record: { _ in },
      revealConfiguration: {},
      pickPlugin: { _ in },
      keepCredential: { _, _, _ in },
      pickFolder: { _ in },
      copy: { _ in },
      checkUpdates: {}
    )
    model.show(preferences)
    window.show(SettingsView(model: model))

    window.alphaValue = 0
    window.ignoresMouseEvents = true
    window.setFrameOrigin(farFromEveryScreen)
    window.orderFront(nil)
    window.setFrameOrigin(farFromEveryScreen)
    let contentView = try #require(window.contentView)
    let painted: () -> NSBitmapImageRep? = {
      guard let bitmap = contentView.bitmapImageRepForCachingDisplay(in: contentView.bounds)
      else { return nil }
      contentView.cacheDisplay(in: contentView.bounds, to: bitmap)
      return bitmap
    }
    try await Eventually.wait(every: Eventually.drawing) {
      painted().map { isOpaque(row: 0, of: $0) && isOpaque(row: $0.pixelsHigh - 1, of: $0) }
        ?? false
    }
    let bitmap = try #require(painted())
    window.orderOut(nil)

    #expect(window.frame.size == size)
    #expect(contentView.frame.size == size)
    #expect(isOpaque(row: 0, of: bitmap))
    #expect(isOpaque(row: bitmap.pixelsHigh - 1, of: bitmap))
  }

  private func isOpaque(row: Int, of bitmap: NSBitmapImageRep) -> Bool {
    (0..<bitmap.pixelsWide).allSatisfy { column in
      bitmap.colorAt(x: column, y: row)?.alphaComponent == 1
    }
  }
}
