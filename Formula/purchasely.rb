class Purchasely < Formula
  desc "Purchasely Management CLI"
  homepage "https://cli.purchasely.io"
  version "1.1.0"
  on_macos do
    on_arm do
      url "https://github.com/Purchasely/cli/releases/download/v1.1.0/purchasely-1.1.0-darwin-arm64.tar.gz"
      sha256 "2511e00529328cf13b56f84586b564f8236426b2511d3b8e786d0fe0519358ef"
    end
    on_intel do
      url "https://github.com/Purchasely/cli/releases/download/v1.1.0/purchasely-1.1.0-darwin-x64.tar.gz"
      sha256 "e12d763490cb1530e05dda4206ba8cd88d089f32ab16fbd2e937317b6aeb400c"
    end
  end
  on_linux do
    on_arm do
      url "https://github.com/Purchasely/cli/releases/download/v1.1.0/purchasely-1.1.0-linux-arm64.tar.gz"
      sha256 "a7920f3653b6e9567a348d8ac9089b94dcaf50f785444d7df01a2f9aa8fbb407"
    end
    on_intel do
      url "https://github.com/Purchasely/cli/releases/download/v1.1.0/purchasely-1.1.0-linux-x64.tar.gz"
      sha256 "e24b2882b87b04d58e15d9c957ee631be5ce697661882a60de8ffb462172b46e"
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
