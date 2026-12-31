use crate::model::Release;
use anyhow::{Context, Result};

pub fn find_tag(releases: &[Release], requested_tag: &str) -> Result<usize> {
    releases
        .iter()
        .position(|release| release.tag_name == requested_tag)
        .with_context(|| format!("Release tag '{requested_tag}' was not found"))
}
