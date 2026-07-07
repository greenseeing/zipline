//! `zipline update` — re-run the published installer to upgrade in place.
//!
//! The installer already knows how to resolve the latest release, verify the
//! checksum, replace the binary, and skip when nothing changed, so `update`
//! stays a thin wrapper rather than a second copy of that logic. Pinning still
//! works: `ZIPLINE_VERSION` is read by the installer and we pass the
//! environment straight through.

use std::process::Command;

use anyhow::{bail, Context, Result};

use crate::backend::which;

/// The installer is fetched from the `main` branch on Codeberg. It resolves and
/// installs the latest release (the binary it downloads is checksum-verified
/// separately).
fn installer_url() -> String {
    "https://codeberg.org/greenseer/zipline/raw/branch/main/install.sh".to_string()
}

/// The shell pipeline that downloads and runs the installer. `pipefail` makes a
/// failed download surface as a failure instead of feeding `bash` empty input
/// (which would otherwise exit 0 and look like success).
fn installer_pipeline() -> String {
    format!("set -o pipefail; curl -fsSL {} | bash", installer_url())
}

pub fn run() -> Result<()> {
    if which("curl").is_none() {
        bail!("curl is required to update; install it and try again");
    }
    if which("bash").is_none() {
        bail!("bash is required to update; install it and try again");
    }

    println!("Updating zipline from {}\n", installer_url());
    let status = Command::new("bash")
        .arg("-c")
        .arg(installer_pipeline())
        .status()
        .context("could not launch the updater")?;

    if !status.success() {
        bail!("the updater did not finish successfully");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_fetches_the_installer_from_codeberg_main() {
        let p = installer_pipeline();
        assert!(p.contains("set -o pipefail"), "missing pipefail guard: {p}");
        assert!(
            p.contains("https://codeberg.org/greenseer/zipline/raw/branch/main/install.sh"),
            "installer not fetched from the Codeberg raw main URL: {p}"
        );
        assert!(
            !p.contains("github") && !p.contains("githubusercontent"),
            "installer must not reference GitHub: {p}"
        );
        assert!(p.contains("| bash"), "installer is not piped to bash: {p}");
    }
}
