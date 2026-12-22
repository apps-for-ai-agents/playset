# Changelog

Each release has a section headed `## <version> - <date>`. The release workflow copies the
section whose version matches the pushed tag (`v0.1.0` reads `## 0.1.0`) into the GitHub release
notes and appends the SHA-256 checksums of every asset.

## Unreleased

## 0.1.0 - unreleased

First release.

- `playset` binary for Linux x86_64, Windows x86_64, macOS arm64 and macOS x86_64.
- `playset export` turns a game into one self-contained web page (WebGPU with a WebGL2 fallback); the web runtime is built into every binary.
