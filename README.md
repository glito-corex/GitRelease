# GitRelease

A lightweight Rust command-line tool for browsing and downloading GitHub releases.

## Features

- Official GitHub REST API integration; no token required for public repositories.
- Interactive release selection or automatic selection with --last.
- Select an exact release using --tag.
- List releases non-interactively using --list.
- Filter to pre-releases using --pre-release.
- Display release details without downloading using --info.
- Download all assets with --install or one exact filename with --asset.
- Choose a destination with --output.
- Verify SHA-256 checksums with --checksum when GitHub provides a digest.
- Reduce output with --quiet.
- HTTPS and SSH repository URLs are supported.

## Usage

Basic interactive selection: git-release https://github.com/owner/repository

List releases: git-release https://github.com/owner/repository --list

Select a release: git-release https://github.com/owner/repository --tag v1.2.0

Show release details: git-release https://github.com/owner/repository --info --tag v1.2.0

Show latest release details: git-release https://github.com/owner/repository --info --last

List only pre-releases: git-release https://github.com/owner/repository --pre-release --list

Download latest release: git-release https://github.com/owner/repository --install --last

Download and verify one asset: git-release https://github.com/owner/repository --install --last --asset app-windows-x64.zip --checksum

Choose a download directory: git-release https://github.com/owner/repository --install --last --output ./downloads

Use --quiet to hide the banner and release metadata while keeping download messages and errors.

Downloaded files are saved in GitRelease-downloads by default. GitRelease never executes downloaded files.

## Build locally

Run cargo build --release.

## GitHub Actions

The workflow builds Windows x64, Linux x64, macOS Intel, and macOS Apple Silicon binaries. Pushing a tag beginning with v creates a GitHub Release and attaches the compiled archives.

## API

GitRelease uses GET /repos/{owner}/{repo}/releases. Public repositories do not require authentication. GitHub's unauthenticated API rate limits apply.

## License

MIT. See LICENSE for details.
