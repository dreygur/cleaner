cask "cleaner" do
  version "0.3.1"
  sha256 "139177fcac107b4f3160a4f7c4ac2e394556f1fc6c70628dcf68f69a53b0a3f9"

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
  postflight do
    system_command "/usr/bin/xattr", args: ["-dr", "com.apple.quarantine", "#{appdir}/Cleaner.app"]
  end

  zap trash: "~/.config/cleaner"
end
