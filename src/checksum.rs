use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::Path};

pub fn verify_sha256(path: &Path, expected_digest: &str) -> Result<()> {
    let expected = expected_digest
        .strip_prefix("sha256:")
        .context("GitHub provided an unsupported checksum format")?;
    let mut file = File::open(path).with_context(|| {
        format!(
            "Could not open {} for checksum verification",
            path.display()
        )
    })?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let count = file
            .read(&mut buffer)
            .context("Could not read downloaded file for checksum verification")?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    let actual = format!("{:x}", hasher.finalize());
    if !actual.eq_ignore_ascii_case(expected) {
        bail!(
            "SHA-256 mismatch for {}: expected {}, got {}",
            path.display(),
            expected,
            actual
        );
    }
    Ok(())
}
