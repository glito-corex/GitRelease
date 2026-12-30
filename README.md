# GitRelease

A lightweight Rust command-line tool for browsing and downloading releases published on GitHub repositories.

## Features

- Fetches release information directly from the official GitHub REST API.
- Works with public repositories without a GitHub token.
- Interactive release selection.
- Automatically selects the latest release with `--last`.
- Downloads all assets from a release with `--install`.
- Downloads one specific asset with `--asset`.
- Chooses a custom download directory with `--output`.
- Hides release details with `--quiet`, keeping essential download output.
- Displays release notes and downloadable asset links, sizes, and download counts by default.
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

Download all assets from the interactively selected release:

```bash
git-release --install https://github.com/owner/repository
```

Automatically download all assets from the latest release:

```bash
git-release --install --last https://github.com/owner/repository
```

Download only one asset by its exact filename:

```bash
git-release --install --asset app-windows-x64.zip https://github.com/owner/repository
```

Choose a custom output directory:

```bash
git-release --install --output ./downloads https://github.com/owner/repository
```

Combine both options to download one asset to a specific directory:

```bash
git-release --install --asset app-windows-x64.zip --output ./downloads https://github.com/owner/repository
```

Use `--quiet` to hide the banner, release metadata, description, and asset list. Download progress, errors, and the final result remain visible:

```bash
git-release https://github.com/owner/repository --install --last --quiet
```

By default, downloaded files are saved in the `GitRelease-downloads` directory in the current working directory. GitRelease does not execute downloaded files.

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

## License

GitRelease is licensed under the MIT License. See [LICENSE](LICENSE) for details.
