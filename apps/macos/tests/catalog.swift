import Bridge
import Foundation
import Testing

@testable import Presentation

struct LogoCatalogTests {
  private static let agents = [
    "claude", "gemini", "cursor", "copilot", "windsurf", "cline", "zed", "jetbrains", "replit",
    "opencode", "warp", "qwen", "mistral", "v0", "codex", "kimi", "codebuddy", "trae",
  ]
  private static let pipelines = [
    "github", "actions", "gitlab", "circleci", "jenkins", "buildkite", "bitbucket", "travis",
    "teamcity",
    "drone", "argo", "vercel", "netlify", "cloudflare", "railway", "render", "codemagic", "bitrise",
    "fastlane", "xcode", "docker",
  ]
  private static let location = URL(filePath: #filePath)
    .deletingLastPathComponent()
    .deletingLastPathComponent()
    .appending(path: "resources/logos/catalog.json")

  @Test func theCatalogShipsTheseLogosAndNoOther() throws {
    let shipped = try JSONDecoder().decode(
      [String: String].self,
      from: Data(contentsOf: Self.location)
    )

    #expect(shipped.keys.sorted() == (Self.agents + Self.pipelines).sorted())
  }

  @Test func everyLogoIsAShapeTheAppCanDrawInsideItsBox() throws {
    let catalog = try LogoCatalog(contentsOf: Self.location)

    for name in Self.agents + Self.pipelines {
      let pathData = try #require(catalog.pathData(named: name), "\(name)")
      let outline = try #require(LogoOutline(pathData: pathData), "\(name)")
      let bounds = outline.path.boundingRect
      let isInsideItsBox = LogoOutline.box.insetBy(dx: -0.05, dy: -0.05).contains(bounds)
      let reachesAcrossItsBox = max(bounds.width, bounds.height) > 23.9
      #expect(isInsideItsBox && reachesAcrossItsBox, "\(name) spans \(bounds)")
    }
  }

  @MainActor
  @Test func aLogoIsTheSameShapeEveryTimeItIsDrawn() throws {
    let catalog = try LogoCatalog(contentsOf: Self.location)
    let pathData = try #require(catalog.pathData(named: "jenkins"))
    let jenkins = try #require(LogoOutline(pathData: pathData))
    let mark = "M2 2h20v20H2z"

    for _ in 0..<2 {
      #expect(catalog.outline(of: .catalog(name: "jenkins"))?.path == jenkins.path)
      #expect(catalog.outline(of: .path(data: mark))?.path == LogoOutline(pathData: mark)?.path)
      #expect(catalog.outline(of: .path(data: "not a path")) == nil)
      #expect(catalog.outline(of: .catalog(name: "absent")) == nil)
    }
  }

  @Test func aNameTheCatalogDoesNotHaveIsNoShape() throws {
    let catalog = try LogoCatalog(contentsOf: Self.location)

    #expect(catalog.pathData(named: "absent") == nil)
    #expect(catalog.pathData(named: "") == nil)
  }
}
