//! Muted frequency bands, kept in their own file beside `config.toml`.
//!
//! The file belongs to the program: it is rewritten whenever a band is muted
//! or the list is cleared. Keeping it apart from `config.toml` means a drag
//! on the waterfall never rewrites the settings someone edited by hand, and a
//! damaged entry costs one band rather than the whole launch — `config.toml`
//! refuses to load when a value is wrong, which is right for settings and
//! wrong for something written by a mouse gesture.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::config::IgnoreBand;

pub const FILE_NAME: &str = "muted-bands.toml";

/// The bands file that goes with a given `config.toml`.
pub fn path_beside(config_path: &Path) -> PathBuf {
    config_path.with_file_name(FILE_NAME)
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    band: Vec<Entry>,
}

/// One band as it sits in the file. Loose on purpose: it is checked on the
/// way in, so a hand edit that gets a number wrong drops that band and
/// nothing else.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct Entry {
    low_hz: f32,
    high_hz: f32,
}

impl Entry {
    fn checked(self) -> Option<IgnoreBand> {
        let ok = self.low_hz.is_finite()
            && self.high_hz.is_finite()
            && self.low_hz > 0.0
            && self.low_hz < self.high_hz;
        ok.then_some(IgnoreBand {
            low_hz: self.low_hz,
            high_hz: self.high_hz,
        })
    }
}

/// Read the bands. Never fails: no file means no bands, and anything that
/// cannot be read is logged and skipped.
pub fn load(path: &Path) -> Vec<IgnoreBand> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(e) => {
            log::warn!("could not read {}: {e}; no bands are muted", path.display());
            return Vec::new();
        }
    };
    let file: File = match toml::from_str(&text) {
        Ok(file) => file,
        Err(e) => {
            log::warn!(
                "{} is not readable ({e}); no bands are muted until one is muted again",
                path.display()
            );
            return Vec::new();
        }
    };
    file.band
        .into_iter()
        .filter_map(|entry| {
            let band = entry.checked();
            if band.is_none() {
                log::warn!(
                    "skipping a muted band in {}: {}–{} Hz is not a range",
                    path.display(),
                    entry.low_hz,
                    entry.high_hz
                );
            }
            band
        })
        .collect()
}

/// Write the bands, replacing the file whole.
pub fn save(path: &Path, bands: &[IgnoreBand]) -> Result<()> {
    let file = File {
        band: bands
            .iter()
            .map(|b| Entry {
                low_hz: b.low_hz,
                high_hz: b.high_hz,
            })
            .collect(),
    };
    let body = toml::to_string_pretty(&file).context("serializing the muted bands")?;
    let text = format!(
        "# Frequency bands ED-Compass ignores, in Hz. Written when you drag on the\n\
         # waterfall; edit freely, with ED-Compass closed. A band that is not a\n\
         # range is skipped.\n\n{body}"
    );
    crate::config::write_atomically(path, &text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ed-compass-bands-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    fn band(low_hz: f32, high_hz: f32) -> IgnoreBand {
        IgnoreBand { low_hz, high_hz }
    }

    #[test]
    fn bands_round_trip_and_an_absent_file_means_none() {
        let dir = scratch("roundtrip");
        let path = path_beside(&dir.join("config.toml"));
        assert_eq!(path.file_name().unwrap(), FILE_NAME);
        assert!(load(&path).is_empty());

        let bands = vec![band(900.0, 1200.0), band(60.0, 120.0)];
        save(&path, &bands).expect("save");
        assert_eq!(load(&path), bands);

        save(&path, &[]).expect("save empty");
        assert!(load(&path).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A hand edit that breaks one band must not take the others with it, and
    /// must never stop the program from starting.
    #[test]
    fn a_broken_band_is_skipped_and_the_rest_kept() {
        let dir = scratch("broken");
        let path = dir.join(FILE_NAME);
        std::fs::write(
            &path,
            "[[band]]\nlow_hz = 900.0\nhigh_hz = 1200.0\n\n\
             [[band]]\nlow_hz = 500.0\nhigh_hz = 100.0\n\n\
             [[band]]\nlow_hz = -5.0\nhigh_hz = 100.0\n\n\
             [[band]]\nlow_hz = 2000.0\nhigh_hz = 2400.0\n",
        )
        .expect("write");
        assert_eq!(load(&path), vec![band(900.0, 1200.0), band(2000.0, 2400.0)]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_is_not_toml_mutes_nothing_rather_than_failing() {
        let dir = scratch("garbage");
        let path = dir.join(FILE_NAME);
        std::fs::write(&path, "this is not toml = = =").expect("write");
        assert!(load(&path).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
