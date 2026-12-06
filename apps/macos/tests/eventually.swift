import AppKit

@MainActor
enum Eventually {
  private static let patience = Duration.seconds(10)
  static let interval = Duration.milliseconds(20)
  static let drawing = Duration.milliseconds(500)
  private static let step: CGFloat = 4

  static func wait(every pause: Duration = interval, until isDone: () -> Bool) async throws {
    let deadline = ContinuousClock.now + patience
    while !isDone(), ContinuousClock.now < deadline {
      try await Task.sleep(for: pause)
    }
  }

  @discardableResult
  static func click(
    in window: NSWindow,
    within region: () -> CGRect?,
    along points: (CGRect) -> [CGPoint],
    avoiding avoided: () -> CGRect? = { nil },
    until isDone: () -> Bool
  ) async throws -> CGPoint? {
    let deadline = ContinuousClock.now + patience
    var last: CGPoint?
    while !isDone(), ContinuousClock.now < deadline {
      for point in region().map(points) ?? [] where !isDone() {
        let height = window.contentView?.frame.height ?? window.frame.height
        let clicked = CGPoint(x: point.x, y: height - point.y)
        if avoided()?.contains(clicked) != true {
          click(in: window, at: clicked)
          last = clicked
          try await Task.sleep(for: interval)
        }
      }
      try await Task.sleep(for: interval)
    }
    return last
  }

  static func down(_ column: CGFloat, of frame: CGRect) -> [CGPoint] {
    stride(from: frame.minY, through: frame.maxY, by: step).map { CGPoint(x: column, y: $0) }
  }

  static func up(_ column: CGFloat, of frame: CGRect) -> [CGPoint] {
    down(column, of: frame).reversed()
  }

  static func leftward(_ row: CGFloat, of frame: CGRect) -> [CGPoint] {
    stride(from: frame.maxX, through: frame.minX, by: -step).map { CGPoint(x: $0, y: row) }
  }

  static func click(in window: NSWindow, at point: CGPoint) {
    guard !isInAnEditor(point, of: window) else { return }
    for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
      let event = NSEvent.mouseEvent(
        with: type, location: point, modifierFlags: [],
        timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
        context: nil, eventNumber: 0, clickCount: 1, pressure: 1)
      if let event {
        window.sendEvent(event)
      }
    }
  }

  private static func isInAnEditor(_ point: CGPoint, of window: NSWindow) -> Bool {
    var view = window.contentView?.superview?.hitTest(point)
    while let current = view {
      if current is NSTextView {
        return true
      }
      view = current.superview
    }
    return false
  }
}
