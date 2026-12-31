use crate::model::Release;
use anyhow::{Context, Result};
use dialoguer::{Select, theme::ColorfulTheme};

pub fn select_release(releases: &[Release]) -> Result<usize> {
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
    Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a release to inspect")
        .items(&choices)
        .default(0)
        .interact()
        .context("Could not read the selection")
}

pub fn print_release(release: &Release) {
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
            println!("   Size: {}", crate::download::format_bytes(asset.size));
            println!("   Downloads: {}", asset.download_count);
            println!("   URL: {}", asset.browser_download_url);
            if let Some(digest) = &asset.digest {
                println!("   Digest: {digest}");
            }
        }
    }
}
