class Purchasely < Formula
  desc "Purchasely Management CLI"
  homepage "https://cli.purchasely.io"
  version "1.3.0"
  on_macos do
    on_arm do
      url "https://github.com/Purchasely/cli/releases/download/v1.3.0/purchasely-1.3.0-darwin-arm64.tar.gz"
      sha256 "0a4199ed5927d0ef444fa826c5a8289962d6b48c644708c23e56d9a91509afb8"
    end
    on_intel do
      url "https://github.com/Purchasely/cli/releases/download/v1.3.0/purchasely-1.3.0-darwin-x64.tar.gz"
      sha256 "3d2bc80e6cf918acd2e1b22e407f1b46476769d139814d2d8307f3f86b6df744"
    end
  end
  on_linux do
    on_arm do
      url "https://github.com/Purchasely/cli/releases/download/v1.3.0/purchasely-1.3.0-linux-arm64.tar.gz"
      sha256 "4a618adffb2f16bba6e3b7eba39db3e35680f75e643a8f4996e9557f2749ecf1"
    end
    on_intel do
      url "https://github.com/Purchasely/cli/releases/download/v1.3.0/purchasely-1.3.0-linux-x64.tar.gz"
      sha256 "9717454dbffe388165794ca431d56873b039ba7aa5d4bab00d907c6a0219c7ef"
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
