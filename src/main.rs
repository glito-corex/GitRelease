use anyhow::{Context, Result, bail};
use clap::Parser;
use dialoguer::{Select, theme::ColorfulTheme};
use reqwest::blocking::{Client, Response};
use serde::Deserialize;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Parser)]
#[command(
    name = "git-release",
    version,
    about = "Browse and download releases published on a GitHub repository"
)]
struct Args {
    /// GitHub repository URL (HTTPS or SSH URL)
    #[arg(value_name = "URL", required_unless_present = "dir_option")]
    dir: Option<String>,

    /// GitHub repository URL (alternative to the positional URL)
    #[arg(long = "dir", value_name = "URL", conflicts_with = "dir")]
    dir_option: Option<String>,

    /// Maximum number of releases to retrieve (1-100)
    #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u8).range(1..=100))]
    limit: u8,

    /// Download assets from the selected release
    #[arg(long)]
    install: bool,

    /// Select the latest release automatically
    #[arg(long, requires = "install")]
    last: bool,

    /// Download only the asset with this exact filename (requires --install)
    #[arg(long, value_name = "NAME", requires = "install")]
    asset: Option<String>,

    /// Directory where downloaded assets will be saved (requires --install)
    #[arg(long, value_name = "PATH", requires = "install")]
    output: Option<PathBuf>,

    /// Hide release details and show only essential download output
    #[arg(long)]
    quiet: bool,
}

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Debug, Deserialize)]
struct Asset {
    name: String,
    size: u64,
    download_count: u64,
    browser_download_url: String,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("\nError: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = Args::parse();
    let repository_url = args
        .dir
        .as_deref()
        .or(args.dir_option.as_deref())
        .context("A GitHub repository URL is required")?;
    let (owner, repository) = parse_repository_url(repository_url)?;

    if !args.quiet {
        println!("GitRelease v{}", env!("CARGO_PKG_VERSION"));
        println!("Repository: {owner}/{repository}");
        println!("Fetching releases from GitHub...\n");
    }

    let client = Client::builder()
        .user_agent(concat!("GitRelease/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(20))
        .build()
        .context("Could not initialize the HTTP client")?;

    let endpoint = format!(
        "https://api.github.com/repos/{owner}/{repository}/releases?per_page={}",
        args.limit
    );

    let response = client
        .get(endpoint)
        .send()
        .context("Could not contact the GitHub API")?;
    let status = response.status();
    if !status.is_success() {
        let details = response.text().unwrap_or_default();
        bail!("GitHub API returned {status}. {details}");
    }

    let releases: Vec<Release> = response
        .json()
        .context("GitHub returned an invalid response")?;
    if releases.is_empty() {
        if !args.quiet {
            println!("No published releases were found for this repository.");
        }
        return Ok(());
    }

    let selected_release = if args.last {
        if !args.quiet {
            println!("Latest release selected automatically.");
        }
        0
    } else {
        let choices: Vec<String> = releases
            .iter()
            .map(|release| {
                let title = release
                    .name
                    .as_deref()
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or(&release.tag_name);
                if release.prerelease {
                    format!("{}  —  {} [pre-release]", release.tag_name, title)
                } else {
                    format!("{}  —  {}", release.tag_name, title)
                }
            })
            .collect();

        let selected = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select a release to inspect")
            .items(&choices)
            .default(0)
            .interact_opt()
            .context("Could not read the selection")?;

        let Some(index) = selected else {
            if !args.quiet {
                println!("Selection cancelled.");
            }
            return Ok(());
        };
        index
    };

    let release = &releases[selected_release];

    if !args.quiet {
        println!(
            "\nRelease: {}",
            release.name.as_deref().unwrap_or(&release.tag_name)
        );
        println!("Tag: {}", release.tag_name);
        if let Some(date) = &release.published_at {
            println!("Published: {date}");
        }
        println!("GitHub: {}", release.html_url);

        if let Some(body) = release
            .body
            .as_deref()
            .filter(|body| !body.trim().is_empty())
        {
            println!("\nDescription:\n{body}");
        }

        println!("\nAssets ({}):", release.assets.len());
        if release.assets.is_empty() {
            println!("No downloadable files attached to this release.");
        } else {
            for (index, asset) in release.assets.iter().enumerate() {
                println!("\n{}. {}", index + 1, asset.name);
                println!("   Size: {}", format_bytes(asset.size));
                println!("   Downloads: {}", asset.download_count);
                println!("   URL: {}", asset.browser_download_url);
            }
        }
    }

    if args.install {
        let assets_to_download = if let Some(asset_name) = args.asset.as_deref() {
            let asset = release
                .assets
                .iter()
                .find(|asset| asset.name == asset_name)
                .with_context(|| {
                    format!(
                        "Asset '{asset_name}' was not found in release {}",
                        release.tag_name
                    )
                })?;
            vec![asset]
        } else {
            release.assets.iter().collect()
        };

        let output_directory = args
            .output
            .as_deref()
            .unwrap_or_else(|| Path::new("GitRelease-downloads"));
        download_assets(&client, &assets_to_download, output_directory)?;
    }

    Ok(())
}

fn download_assets(client: &Client, assets: &[&Asset], output_directory: &Path) -> Result<()> {
    if assets.is_empty() {
        bail!("The selected release has no assets to download");
    }

    std::fs::create_dir_all(output_directory).with_context(|| {
        format!(
            "Could not create output directory {}",
            output_directory.display()
        )
    })?;

    println!(
        "\nDownloading {} asset(s) to {}...",
        assets.len(),
        output_directory.display()
    );

    for asset in assets {
        let file_name = Path::new(&asset.name)
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .context("GitHub returned an invalid asset filename")?;
        let destination = output_directory.join(file_name);

        println!("\nDownloading {}...", asset.name);
        let mut response: Response = client
            .get(&asset.browser_download_url)
            .send()
            .with_context(|| format!("Could not download {}", asset.name))?;
        response
            .error_for_status_ref()
            .with_context(|| format!("Download failed for {}", asset.name))?;

        let mut file = File::create(&destination)
            .with_context(|| format!("Could not create {}", destination.display()))?;
        let downloaded = io::copy(&mut response, &mut file)
            .with_context(|| format!("Could not save {}", asset.name))?;

        println!(
            "Saved: {} ({})",
            destination.display(),
            format_bytes(downloaded)
        );
    }

    println!("\nAll requested release assets have been downloaded.");
    println!("Downloaded files are not executed automatically.");
    Ok(())
}

fn parse_repository_url(input: &str) -> Result<(String, String)> {
    let cleaned = input.trim().trim_end_matches('/');
    let path = cleaned
        .strip_prefix("https://github.com/")
        .or_else(|| cleaned.strip_prefix("http://github.com/"))
        .or_else(|| cleaned.strip_prefix("git@github.com:"))
        .context("Invalid GitHub URL. Expected https://github.com/owner/repository")?;
    let path = path.trim_end_matches('/').trim_end_matches(".git");

    let mut parts = path.split('/');
    let owner = parts
        .next()
        .filter(|part| !part.is_empty())
        .context("Missing repository owner in URL")?;
    let repository = parts
        .next()
        .filter(|part| !part.is_empty())
        .context("Missing repository name in URL")?;
    if parts.next().is_some() {
        bail!("The URL must point directly to a repository, not a subdirectory or page");
    }
    if !owner
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '-')
        || !repository.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || character == '-'
                || character == '_'
                || character == '.'
        })
    {
        bail!("Invalid characters in repository URL");
    }
    Ok((owner.to_owned(), repository.to_owned()))
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{size:.2} {}", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::parse_repository_url;

    #[test]
    fn parses_https_repository_url() {
        assert_eq!(
            parse_repository_url("https://github.com/glito-corex/GitRelease.git").unwrap(),
            ("glito-corex".to_owned(), "GitRelease".to_owned())
        );
    }

    #[test]
    fn parses_ssh_repository_url() {
        assert_eq!(
            parse_repository_url("git@github.com:glito-corex/GitRelease").unwrap(),
            ("glito-corex".to_owned(), "GitRelease".to_owned())
        );
    }

    #[test]
    fn rejects_non_repository_url() {
        assert!(parse_repository_url("https://example.com/owner/repo").is_err());
    }
}
