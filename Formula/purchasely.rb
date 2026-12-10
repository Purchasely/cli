class Purchasely < Formula
  desc "Purchasely Management CLI"
  homepage "https://cli.purchasely.io"
  version "1.2.1"
  on_macos do
    on_arm do
      url "https://github.com/Purchasely/cli/releases/download/v1.2.1/purchasely-1.2.1-darwin-arm64.tar.gz"
      sha256 "9542b8dc55996ecdb73e03fcdb571deb63a74a0bfab88577faab99fa81fac3ec"
    end
    on_intel do
      url "https://github.com/Purchasely/cli/releases/download/v1.2.1/purchasely-1.2.1-darwin-x64.tar.gz"
      sha256 "abe36c9a43a44c06f0fbf7af0ae8903d2c5b4978a6583b2b5af82d147ec36fdb"
    end
  end
  on_linux do
    on_arm do
      url "https://github.com/Purchasely/cli/releases/download/v1.2.1/purchasely-1.2.1-linux-arm64.tar.gz"
      sha256 "f76db9fdb9a3fbdd628000ec6cb7a1f131e1c9142bea6a9336e7d16592781548"
    end
    on_intel do
      url "https://github.com/Purchasely/cli/releases/download/v1.2.1/purchasely-1.2.1-linux-x64.tar.gz"
      sha256 "53abfd870b122639ec0bbc9433b6db48aa0473197aee771be2d2aff04b53ab61"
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
