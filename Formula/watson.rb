class Watson < Formula
  desc "Check username existence across websites, with a false-positive filter"
  homepage "https://codeberg.org/likecaptalism/watson"
  license "MIT"
  head "https://codeberg.org/likecaptalism/watson.git", branch: "master"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    system "#{bin}/watson", "--help"
  end
end
