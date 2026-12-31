use crate::model::Release;
use anyhow::{Context, Result, bail};
use reqwest::blocking::Client;

pub fn fetch_releases(
    client: &Client,
    owner: &str,
    repository: &str,
    limit: u8,
) -> Result<Vec<Release>> {
    let endpoint =
        format!("https://api.github.com/repos/{owner}/{repository}/releases?per_page={limit}");
    let response = client
        .get(endpoint)
        .send()
        .context("Could not contact the GitHub API")?;
    let status = response.status();
    if !status.is_success() {
        let details = response.text().unwrap_or_default();
        bail!("GitHub API returned {status}. {details}");
    }
    response
        .json()
        .context("GitHub returned an invalid response")
}

pub fn parse_repository_url(input: &str) -> Result<(String, String)> {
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
    if !owner.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        || !repository
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        bail!("Invalid characters in repository URL");
    }
    Ok((owner.to_owned(), repository.to_owned()))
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
