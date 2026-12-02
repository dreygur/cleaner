cask "cleaner" do
  version "0.3.0"
  sha256 "52c51bc0827c4960f48cff8115be6d9f08d17b2cf957f89896b160b115d82293"

  url "https://github.com/dreygur/cleaner/releases/download/v#{version}/Cleaner-#{version}-macos.zip"
  name "Cleaner"
  desc "Frees disk space by deleting build output and caches that tools can rebuild"
  homepage "https://github.com/dreygur/cleaner"

  depends_on arch: :arm64
  depends_on macos: :big_sur

  app "Cleaner.app"
  binary "#{appdir}/Cleaner.app/Contents/MacOS/cleaner"

  # The app is signed ad hoc, not with a Developer ID, so Gatekeeper would
  # refuse to open a downloaded copy. Clearing the quarantine flag lets it run.
  postflight_steps do
    run "/usr/bin/xattr", args: ["-dr", "com.apple.quarantine", "{{appdir}}/Cleaner.app"]
  end

  zap trash: "~/.config/cleaner"
end
