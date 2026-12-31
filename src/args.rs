use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "git-release",
    version,
    about = "Browse and download GitHub releases"
)]
pub struct Args {
    #[arg(value_name = "URL", required_unless_present = "dir_option")]
    pub dir: Option<String>,
    #[arg(long = "dir", value_name = "URL", conflicts_with = "dir")]
    pub dir_option: Option<String>,
    #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u8).range(1..=100))]
    pub limit: u8,
    #[arg(long)]
    pub install: bool,
    #[arg(long, conflicts_with = "tag")]
    pub last: bool,
    #[arg(long, value_name = "VERSION", conflicts_with = "last")]
    pub tag: Option<String>,
    #[arg(long, value_name = "NAME", requires = "install")]
    pub asset: Option<String>,
    #[arg(long, value_name = "PATH", requires = "install")]
    pub output: Option<PathBuf>,
    #[arg(long, requires = "install")]
    pub checksum: bool,
    #[arg(long, conflicts_with_all = ["install", "info", "tag", "last"])]
    pub list: bool,
    #[arg(long, conflicts_with = "install")]
    pub info: bool,
    #[arg(long)]
    pub pre_release: bool,
    #[arg(long)]
    pub quiet: bool,
}
