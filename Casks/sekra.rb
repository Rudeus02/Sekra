cask "sekra" do
  arch arm: "aarch64", intel: "x64"

  version "1.0.0"
  sha256 arm:   "0000000000000000000000000000000000000000000000000000000000000000",
         intel: "0000000000000000000000000000000000000000000000000000000000000000"

  url "https://github.com/Rudeus02/Sekra/releases/download/v#{version}/Sekra_#{version}_#{arch}.dmg"
  name "Sekra"
  desc "Local-first password manager and generator"
  homepage "https://github.com/Rudeus02/Sekra"

  depends_on macos: ">= :catalina"

  app "Sekra.app"

  # The app is not notarized yet; let macOS open it without the "damaged app" warning.
  postflight do
    system_command "/usr/bin/xattr", args: ["-dr", "com.apple.quarantine", "#{appdir}/Sekra.app"]
  end

  # The vault in ~/Library/Application Support/Sekra is deliberately not removed.
  zap trash: [
    "~/Library/Caches/io.github.rudeus02.sekra",
    "~/Library/Saved Application State/io.github.rudeus02.sekra.savedState",
    "~/Library/WebKit/io.github.rudeus02.sekra",
  ]
end
