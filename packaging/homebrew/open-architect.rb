# Homebrew cask for Open Architect, rendered by `cargo xtask release-assets`
# (packaging/README.md). Until the app is signed and notarised it belongs in
# the project's own tap (m33ga/homebrew-tap), not in homebrew/cask.
cask "open-architect" do
  version "@VERSION@"
  sha256 "@SHA256:macos-universal.dmg@"

  url "https://github.com/m33ga/open-architect/releases/download/v#{version}/open-architect_#{version}_macos-universal.dmg"
  name "Open Architect"
  desc "Open source UML modeling tool with a built-in MCP server"
  homepage "https://github.com/m33ga/open-architect"

  livecheck do
    url :url
    strategy :github_latest
  end

  auto_updates true
  depends_on macos: ">= :big_sur"

  app "Open Architect.app"
  binary "#{appdir}/Open Architect.app/Contents/MacOS/open-architect"

  zap trash: [
    "~/Library/Application Support/Open Architect",
    "~/Library/Application Support/org.openarchitect.desktop",
    "~/Library/Caches/org.openarchitect.desktop",
    "~/Library/Preferences/org.openarchitect.desktop.plist",
    "~/Library/Saved Application State/org.openarchitect.desktop.savedState",
    "~/Library/WebKit/org.openarchitect.desktop",
  ]
end
