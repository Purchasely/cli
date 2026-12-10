class Purchasely < Formula
  desc "Purchasely Management CLI"
  homepage "https://cli.purchasely.io"
  version "1.2.0"
  on_macos do
    on_arm do
      url "https://github.com/Purchasely/cli/releases/download/v1.2.0/purchasely-1.2.0-darwin-arm64.tar.gz"
      sha256 "0792b37886b5bcf7be1ee058bf2cb2274344f865b131f4f7dfa89e24f3210369"
    end
    on_intel do
      url "https://github.com/Purchasely/cli/releases/download/v1.2.0/purchasely-1.2.0-darwin-x64.tar.gz"
      sha256 "41c088f0560abe86b79d12b7e4f6489e0fb25e31f9b2b1ba2a1d846576e6f48d"
    end
  end
  on_linux do
    on_arm do
      url "https://github.com/Purchasely/cli/releases/download/v1.2.0/purchasely-1.2.0-linux-arm64.tar.gz"
      sha256 "12223bf22208384cab65e47a7611213bc798dead734120b2849bf855b0facd7e"
    end
    on_intel do
      url "https://github.com/Purchasely/cli/releases/download/v1.2.0/purchasely-1.2.0-linux-x64.tar.gz"
      sha256 "a397c3be62003fe267ca0eb5ca9de124c35b92c7318c6873c888a18a1cdfb6f6"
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
