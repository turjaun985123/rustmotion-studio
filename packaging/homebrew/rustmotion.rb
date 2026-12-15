# Homebrew formula manifest (validated in CI; publishing
# to a tap is external and not claimed).
class Rustmotion < Formula
  desc "Deterministic, agent-authorable 3D video production"
  homepage "https://github.com/turjaun985123/rustmotion-studio"
  url "https://github.com/turjaun985123/rustmotion-studio/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "0000000000000000000000000000000000000000000000000000000000000000"
  license "MIT"
  version "0.1.0"

  depends_on "ffmpeg"
  depends_on "rust" => :build

  def install
    system "cargo", "build", "--release", "--locked", "-p", "rm-cli", "--bin", "rustmotion"
    bin.install "target/release/rustmotion"
  end

  test do
    assert_match "rustmotion", shell_output("#{bin}/rustmotion --help")
  end
end
