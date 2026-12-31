class Purchasely < Formula
  desc "Purchasely Management CLI"
  homepage "https://cli.purchasely.io"
  version "1.4.0"
  on_macos do
    on_arm do
      url "https://github.com/Purchasely/cli/releases/download/v1.4.0/purchasely-1.4.0-darwin-arm64.tar.gz"
      sha256 "adfc668df131c9e6c1da91a3a5d28c106aac9dc507577406986cbdab592367ca"
    end
    on_intel do
      url "https://github.com/Purchasely/cli/releases/download/v1.4.0/purchasely-1.4.0-darwin-x64.tar.gz"
      sha256 "e4e1a115fc607ee067615dd2752d8cc6b80e3af98ea5691193dfb81e99eccede"
    end
  end
  on_linux do
    on_arm do
      url "https://github.com/Purchasely/cli/releases/download/v1.4.0/purchasely-1.4.0-linux-arm64.tar.gz"
      sha256 "fe7890679cd843976fd640e626ee25e05ee18c45c5a810369aaa84d78635b922"
    end
    on_intel do
      url "https://github.com/Purchasely/cli/releases/download/v1.4.0/purchasely-1.4.0-linux-x64.tar.gz"
      sha256 "47a0c68e7e61a7112d17f67ca3af7acf737741ebd8b0a1f122abab15f95a4aa4"
    end
  end
  def install
    bin.install "bin/purchasely"
    man1.install "man/purchasely.1"
  end
  test do
    assert_match version.to_s, shell_output("#{bin}/purchasely --version")
  end
end
