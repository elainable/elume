#!/bin/sh
# Installs elume from GitHub Releases into ~/.elume/bin.
# Usage: curl -fsSL https://raw.githubusercontent.com/elainable/elume/main/install.sh | sh
# A version can be given: ... | sh -s v0.1.0
set -eu

case "$(uname -s)-$(uname -m)" in
	Darwin-arm64) target=aarch64-apple-darwin ;;
	Darwin-x86_64) target=x86_64-apple-darwin ;;
	Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
	*) echo "elume has no build for $(uname -s) $(uname -m)" >&2; exit 1 ;;
esac

if [ $# -gt 0 ]; then
	url="https://github.com/elainable/elume/releases/download/$1/elume-$target.tar.gz"
else
	url="https://github.com/elainable/elume/releases/latest/download/elume-$target.tar.gz"
fi

bin="$HOME/.elume/bin"
mkdir -p "$bin"
curl -fsSL "$url" | tar -xz -C "$bin"
echo "installed $bin/elume"

case ":$PATH:" in
	*":$bin:"*) ;;
	*) echo "add it to PATH:  export PATH=\"$bin:\$PATH\"" ;;
esac
