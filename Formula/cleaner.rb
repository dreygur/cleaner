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
    # The desktop session's PATH has no Homebrew in it.
    inreplace share/"applications/com.dreygur.cleaner.desktop",
              "Exec=cleaner-ui", "Exec=#{opt_bin}/cleaner-ui"
  end

  def caveats
    <<~EOS
      Desktop launchers do not look in #{HOMEBREW_PREFIX}/share. To find
      Cleaner in the app search, link its launcher and icon:
        mkdir -p ~/.local/share/applications ~/.local/share/icons/hicolor/512x512/apps
        ln -sf #{opt_share}/applications/com.dreygur.cleaner.desktop ~/.local/share/applications/
        ln -sf #{opt_share}/icons/hicolor/512x512/apps/com.dreygur.cleaner.png ~/.local/share/icons/hicolor/512x512/apps/
    EOS
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/cleaner --version")
  end
end
