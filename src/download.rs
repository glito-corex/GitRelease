use crate::{
    checksum,
    model::{Asset, Release},
};
use anyhow::{Context, Result, bail};
use reqwest::blocking::{Client, Response};
use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
};

pub fn select_assets<'a>(release: &'a Release, asset_name: Option<&str>) -> Result<Vec<&'a Asset>> {
    if let Some(name) = asset_name {
        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == name)
            .with_context(|| {
                format!(
                    "Asset '{name}' was not found in release {}",
                    release.tag_name
                )
            })?;
        Ok(vec![asset])
    } else {
        Ok(release.assets.iter().collect())
    }
}

pub fn download_assets(
    client: &Client,
    assets: &[&Asset],
    output_directory: &Path,
    verify_checksum: bool,
) -> Result<()> {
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
        let destination: PathBuf = output_directory.join(file_name);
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
        drop(file);
        println!(
            "Saved: {} ({})",
            destination.display(),
            format_bytes(downloaded)
        );

        if verify_checksum {
            match asset.digest.as_deref() {
                Some(digest) => {
                    checksum::verify_sha256(&destination, digest)?;
                    println!("SHA-256 verified: {}", asset.name);
                }
                None => println!(
                    "Checksum unavailable from GitHub for {}; skipped.",
                    asset.name
                ),
            }
        }
    }
    println!("\nAll requested release assets have been downloaded.");
    println!("Downloaded files are not executed automatically.");
    Ok(())
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{size:.2} {}", UNITS[unit])
}
