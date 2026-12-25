#!/bin/sh
# Installs elume from GitHub Releases into ~/.elume/bin.
# Usage: curl -fsSL https://raw.githubusercontent.com/elainable/elume/main/install.sh | sh
# A version can be given: ... | sh -s v0.1.0
# On WSL it installs the Windows build, which opens native windows.
# ELUME_TARGET=linux keeps the Linux build on WSL.
set -eu

case "$(uname -s)-$(uname -m)" in
	Darwin-arm64) target=aarch64-apple-darwin ;;
	Darwin-x86_64) target=x86_64-apple-darwin ;;
	Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
	*) echo "elume has no build for $(uname -s) $(uname -m)" >&2; exit 1 ;;
esac

if [ "$target" = x86_64-unknown-linux-gnu ] \
	&& [ "${ELUME_TARGET:-}" != linux ] \
	&& grep -qi microsoft /proc/version 2>/dev/null; then
	target=x86_64-pc-windows-msvc
fi

case "$target" in
	*windows*) file="elume-$target.zip" ;;
	*) file="elume-$target.tar.gz" ;;
esac

if [ $# -gt 0 ]; then
	url="https://github.com/elainable/elume/releases/download/$1/$file"
else
	url="https://github.com/elainable/elume/releases/latest/download/$file"
fi

bin="$HOME/.elume/bin"
mkdir -p "$bin"
rm -f "$bin/elume" "$bin/elume.exe"

case "$target" in
	*windows*)
		if ! command -v unzip >/dev/null; then
			echo "the Windows build for WSL needs unzip" >&2
			exit 1
		fi
		zip="$(mktemp)"
		curl -fsSL "$url" -o "$zip"
		unzip -qo "$zip" -d "$bin"
		rm -f "$zip"
		chmod +x "$bin/elume.exe"
		ln -s elume.exe "$bin/elume"
		echo "installed $bin/elume (Windows build for WSL)"
		echo "it reads relative paths, not Linux absolute paths like /home/..."
		;;
	*)
		curl -fsSL "$url" | tar -xz --no-same-owner -C "$bin"
		echo "installed $bin/elume"
		;;
esac

case ":$PATH:" in
	*":$bin:"*) ;;
	*) echo "add it to PATH:  export PATH=\"$bin:\$PATH\"" ;;
esac
