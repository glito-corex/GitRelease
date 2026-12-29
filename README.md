# GitRelease

A lightweight Rust command-line tool for browsing releases published on GitHub repositories.

## Features

- Fetches release information directly from the official GitHub REST API.
- Works with public repositories without a GitHub token.
- Interactive release selection.
- Displays release notes and downloadable asset links, sizes, and download counts.
- Supports HTTPS and SSH repository URLs.

## Usage

Run the executable directly:

```bash
git-release --dir https://github.com/owner/repository
```

GitRelease is also designed as an external Git subcommand. Put `git-release.exe` (or the matching platform binary) in a directory available through `PATH`, then run:

```bash
git release --dir https://github.com/owner/repository
```

SSH URLs are also supported:

```bash
git release --dir git@github.com:owner/repository.git
```

Limit the number of releases retrieved (1 to 100):

```bash
git release --dir https://github.com/owner/repository --limit 10
```

## Build locally

```bash
cargo build --release
```

The executable is created in `target/release/` (`git-release.exe` on Windows).

## GitHub Actions

The workflow builds Windows x64, Linux x64, macOS Intel, and macOS Apple Silicon binaries. Pushing a tag beginning with `v` also creates a GitHub Release and attaches the compiled archives.

```bash
git tag v0.1.0
git push origin v0.1.0
```

## API

GitRelease uses the public GitHub REST API endpoint `GET /repos/{owner}/{repo}/releases`. Public repositories do not require authentication. GitHub's unauthenticated API rate limits apply.
