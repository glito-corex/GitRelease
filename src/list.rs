use crate::model::Release;

pub fn print_releases(releases: &[Release]) {
    println!("Available releases ({}):", releases.len());
    for release in releases {
        let title = release
            .name
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(&release.tag_name);
        let marker = if release.prerelease {
            " [pre-release]"
        } else {
            ""
        };
        println!("{} — {}{}", release.tag_name, title, marker);
    }
}
