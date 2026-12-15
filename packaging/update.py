"""Write the Homebrew cask and Scoop manifest for a release.

Usage: python3 packaging/update.py VERSION SHA_ARM_DMG SHA_X64_DMG SHA_WIN_ZIP
Run by .github/workflows/release.yml after the installers are uploaded.
"""
import json
import pathlib
import sys

ver, arm, x64, win = sys.argv[1:5]
root = pathlib.Path(__file__).resolve().parent.parent
repo = "https://github.com/Rudeus02/Sekra"

(root / "Casks" / "sekra.rb").write_text(f'''cask "sekra" do
  arch arm: "aarch64", intel: "x64"

  version "{ver}"
  sha256 arm:   "{arm}",
         intel: "{x64}"

  url "{repo}/releases/download/v#{{version}}/Sekra_#{{version}}_#{{arch}}.dmg"
  name "Sekra"
  desc "Local-first password manager and generator"
  homepage "{repo}"

  depends_on macos: ">= :catalina"

  app "Sekra.app"

  # The app is not notarized yet; let macOS open it without the "damaged app" warning.
  postflight do
    system_command "/usr/bin/xattr", args: ["-dr", "com.apple.quarantine", "#{{appdir}}/Sekra.app"]
  end

  # The vault in ~/Library/Application Support/Sekra is deliberately not removed.
  zap trash: [
    "~/Library/Caches/io.github.rudeus02.sekra",
    "~/Library/Saved Application State/io.github.rudeus02.sekra.savedState",
    "~/Library/WebKit/io.github.rudeus02.sekra",
  ]
end
''')

scoop = {
    "version": ver,
    "description": "Local-first password manager and generator",
    "homepage": repo,
    "license": "MIT",
    "architecture": {
        "64bit": {"url": f"{repo}/releases/download/v{ver}/Sekra_{ver}_x64_portable.zip", "hash": win}
    },
    "shortcuts": [["sekra.exe", "Sekra"]],
    "checkver": "github",
    "autoupdate": {
        "architecture": {
            "64bit": {"url": f"{repo}/releases/download/v$version/Sekra_$version_x64_portable.zip"}
        }
    },
}
(root / "bucket" / "sekra.json").write_text(json.dumps(scoop, indent=2) + "\n")
print(f"Updated cask and Scoop manifest for {ver}")
