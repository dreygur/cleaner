# Linux only; macOS installs the app through the cask of the same name.
class Cleaner < Formula
  desc "Frees disk space by deleting build output and caches that tools can rebuild"
  homepage "https://github.com/dreygur/cleaner"
  url "https://github.com/dreygur/cleaner/releases/download/v0.3.1/cleaner-0.3.1-linux-x86_64.tar.gz"
  # Stated, since Homebrew reads 86.64 out of x86_64 in the URL.
  version "0.3.1"
  sha256 "aae64cb0d17e5071ee0a58d6135b0b8bbdc41fdafdfa4076f6fe5fb468905c47"
  license "MIT"

  depends_on arch: :x86_64
  depends_on :linux

  def install
    bin.install "bin/cleaner", "bin/cleaner-ui"
    share.install "share/applications", "share/icons"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/cleaner --version")
  end
end
