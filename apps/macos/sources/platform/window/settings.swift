import AppKit
import SwiftUI

public final class SettingsWindow: NSWindow {
  private let showAsAnApplication: (Bool) -> Void
  private var lastOtherApplication = SettingsWindow.otherThanBlossom(
    NSWorkspace.shared.frontmostApplication
  )

  public convenience init(title: String, size: CGSize) {
    self.init(title: title, size: size) { isShown in
      NSApplication.shared.setActivationPolicy(isShown ? .regular : .accessory)
      if isShown {
        NSApplication.shared.activate()
      }
    }
  }

  init(title: String, size: CGSize, showAsAnApplication: @escaping (Bool) -> Void) {
    self.showAsAnApplication = showAsAnApplication
    super.init(
      contentRect: CGRect(origin: .zero, size: size),
      styleMask: [.titled, .closable, .fullSizeContentView],
      backing: .buffered,
      defer: true
    )
    self.title = title
    titleVisibility = .hidden
    titlebarAppearsTransparent = true
    isReleasedWhenClosed = false
    acceptsMouseMovedEvents = true
    center()
    Task { [weak self] in
      let activations = NSWorkspace.shared.notificationCenter.notifications(
        named: NSWorkspace.didActivateApplicationNotification
      ).map { @Sendable activation in
        let application =
          activation.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
        return application?.processIdentifier
      }
      for await processIdentifier in activations {
        self?.remember(processIdentifier.flatMap(NSRunningApplication.init(processIdentifier:)))
      }
    }
  }

  public func show(_ content: some View) {
    let hostingView = NSHostingView(rootView: content)
    hostingView.sizingOptions = []
    contentView = hostingView
  }

  public func open() {
    showAsAnApplication(true)
    orderFrontRegardless()
    makeKey()
  }

  public override func close() {
    let wasVisible = isVisible
    super.close()
    guard wasVisible else { return }
    showAsAnApplication(false)
    guard let lastOtherApplication else { return }
    NSApplication.shared.yieldActivation(to: lastOtherApplication)
    lastOtherApplication.activate()
  }

  private func remember(_ application: NSRunningApplication?) {
    lastOtherApplication = Self.otherThanBlossom(application) ?? lastOtherApplication
  }

  private static func otherThanBlossom(
    _ application: NSRunningApplication?
  ) -> NSRunningApplication? {
    let isBlossom = application?.processIdentifier == ProcessInfo.processInfo.processIdentifier
    return isBlossom ? nil : application
  }
}
