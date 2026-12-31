use crate::model::Release;

pub fn only_pre_releases(releases: Vec<Release>) -> Vec<Release> {
    releases
        .into_iter()
        .filter(|release| release.prerelease)
        .collect()
}
