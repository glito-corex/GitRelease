mod args;
mod checksum;
mod download;
mod github;
mod info;
mod list;
mod model;
mod prerelease;
mod tag;
mod version;

use anyhow::{Context, Result, bail};
use args::Args;
use clap::Parser;
use reqwest::blocking::Client;
use std::time::Duration;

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
    let (owner, repository) = github::parse_repository_url(repository_url)?;

    if !args.quiet {
        println!("GitRelease v{}", version::current_version());
        println!("Repository: {owner}/{repository}");
        println!("Fetching releases from GitHub...\n");
    }

    let client = Client::builder()
        .user_agent(format!("GitRelease/{}", version::current_version()))
        .timeout(Duration::from_secs(20))
        .build()
        .context("Could not initialize the HTTP client")?;

    let mut releases = github::fetch_releases(&client, &owner, &repository, args.limit)?;
    if args.pre_release {
        releases = prerelease::only_pre_releases(releases);
    }
    if releases.is_empty() {
        if !args.quiet {
            println!("No matching releases were found for this repository.");
        }
        return Ok(());
    }

    if args.list {
        list::print_releases(&releases);
        return Ok(());
    }

    if args.info && args.tag.is_none() && !args.last {
        bail!("--info requires --tag <VERSION> or --last");
    }

    let selected_index = if let Some(tag_name) = args.tag.as_deref() {
        tag::find_tag(&releases, tag_name)?
    } else if args.last {
        0
    } else {
        info::select_release(&releases)?
    };
    let release = &releases[selected_index];

    if args.info {
        if !args.quiet {
            info::print_release(release);
        }
        return Ok(());
    }

    if !args.install {
        if !args.quiet {
            info::print_release(release);
        }
        return Ok(());
    }

    if !args.quiet {
        info::print_release(release);
    }

    let assets = download::select_assets(release, args.asset.as_deref())?;
    let output = args
        .output
        .as_deref()
        .unwrap_or_else(|| std::path::Path::new("GitRelease-downloads"));
    download::download_assets(&client, &assets, output, args.checksum)?;
    Ok(())
}
