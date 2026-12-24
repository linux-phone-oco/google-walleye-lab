//! A sha256, as the declaration and SHA256SUMS write it.

use sha2::{Digest, Sha256};
use std::fmt;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(try_from = "String")]
pub struct Sum(String);

impl TryFrom<String> for Sum {
    type Error = String;
    fn try_from(text: String) -> Result<Sum, String> {
        let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
        if text.len() == 64 && text.chars().all(hex) {
            Ok(Sum(text))
        } else {
            Err(format!("{text:?} is not a sha256 (64 lowercase hex)"))
        }
    }
}

impl fmt::Display for Sum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Sum {
    pub fn of(bytes: &[u8]) -> Sum {
        Sum(format!("{:x}", Sha256::digest(bytes)))
    }

    pub fn of_file(path: &Path) -> Result<Sum, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Sum::of(&bytes))
    }

    /// The first twelve digits: what a folder of kept images is named by.
    pub fn short(&self) -> &str {
        &self.0[..12]
    }

    /// The file at `path` is the one this sum names.
    pub fn holds(&self, path: &Path) -> Result<(), String> {
        let found = Sum::of_file(path)?;
        if &found == self {
            Ok(())
        } else {
            Err(format!(
                "{} has the sha256 {found}, device.toml declares {self}",
                path.display()
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sum_is_sixty_four_lowercase_hex_and_the_sum_of_nothing_is_the_known_one() {
        // sha256 of the empty string, FIPS 180-4's own example
        let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(Sum::of(b"").to_string(), empty);
        assert_eq!(Sum::of(b"").short(), "e3b0c44298fc");
        assert!(Sum::try_from(empty.to_uppercase()).is_err());
        assert!(Sum::try_from("e3b0".to_string()).is_err());
    }
}
