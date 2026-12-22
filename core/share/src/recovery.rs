//! The recovery key of a backup (MVP-5b).
//!
//! A backup is sealed with `age` to a post-quantum recipient whose private half is the *recovery code*: shown to the
//! person once, kept by them on paper or in a password manager, never stored by the app. The phone keeps only the
//! public recipient, so it can make a backup without the code; only the code opens one, on any phone.
//! No primitive is implemented here: `age` generates, seals and opens.

use std::{io, str::FromStr};

use age::{pq, secrecy::ExposeSecret};

use crate::ShareError;

/// Largest backup read back, so a hostile file cannot fill the memory.
const MAX_PLAIN: u64 = 256 * 1024 * 1024;

/// A fresh recovery key.
#[derive(Debug, Clone)]
pub struct Recovery {
    /// The private half, shown to the person once.
    pub code: String,
    /// The public half, kept on the phone.
    pub recipient: String,
}

/// A new recovery key from the system's randomness.
#[must_use]
pub fn generate() -> Recovery {
    let identity = pq::Identity::generate();
    Recovery {
        code: identity.to_string().expose_secret().to_owned(),
        recipient: identity.to_public().to_string(),
    }
}

/// Spaces and case are the person's: the code is read back as typed or pasted.
fn identity(code: &str) -> Result<pq::Identity, ShareError> {
    let clean: String = code
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_uppercase();
    pq::Identity::from_str(&clean).map_err(|_| ShareError::Invalid("recovery code"))
}

/// The public recipient of `code`, to check that the person kept it correctly.
///
/// # Errors
///
/// [`ShareError::Invalid`] when `code` is not a recovery code (a typing error is caught by its checksum).
pub fn recipient_of(code: &str) -> Result<String, ShareError> {
    Ok(identity(code)?.to_public().to_string())
}

/// Seals `plain` to `recipient`.
///
/// # Errors
///
/// [`ShareError::Invalid`] when `recipient` is not a recipient or the sealing fails.
pub fn seal(plain: &[u8], recipient: &str) -> Result<Vec<u8>, ShareError> {
    let bad = ShareError::Invalid("backup");
    let recipient =
        pq::Recipient::from_str(recipient).map_err(|_| ShareError::Invalid("recipient"))?;
    let encryptor =
        age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
            .map_err(|_| bad.clone())?;
    let mut out = vec![];
    let mut writer = encryptor.wrap_output(&mut out).map_err(|_| bad.clone())?;
    io::Write::write_all(&mut writer, plain)
        .and_then(|()| writer.finish().map(|_| ()))
        .map_err(|_| bad)?;
    Ok(out)
}

/// Opens a backup with its recovery code.
///
/// # Errors
///
/// [`ShareError::Invalid`] when `code` is not a recovery code; [`ShareError::Refused`] when `sealed` is not a
/// backup made for this code, is damaged, or is larger than the limit. Nothing is returned in part.
pub fn open(sealed: &[u8], code: &str) -> Result<Vec<u8>, ShareError> {
    let identity = identity(code)?;
    let refused = ShareError::Refused;
    let decryptor = age::Decryptor::new(sealed).map_err(|_| refused.clone())?;
    let reader = decryptor
        .decrypt(std::iter::once(&identity as &dyn age::Identity))
        .map_err(|_| refused.clone())?;
    let mut plain = vec![];
    io::Read::read_to_end(&mut io::Read::take(reader, MAX_PLAIN + 1), &mut plain)
        .map_err(|_| refused.clone())?;
    if plain.len() as u64 > MAX_PLAIN {
        return Err(refused);
    }
    Ok(plain)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_with_the_code_as_typed() {
        let key = generate();
        let sealed = seal(b"synthetic notes", &key.recipient).unwrap();
        assert_ne!(sealed, b"synthetic notes");
        assert_eq!(open(&sealed, &key.code).unwrap(), b"synthetic notes");
        // Typed in lower case, with spaces in groups of five.
        let typed: String = key
            .code
            .to_lowercase()
            .chars()
            .collect::<Vec<_>>()
            .chunks(5)
            .map(|c| c.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(open(&sealed, &typed).unwrap(), b"synthetic notes");
        assert_eq!(recipient_of(&typed).unwrap(), key.recipient);
    }

    #[test]
    fn another_code_or_a_damaged_file_opens_nothing() {
        let (a, b) = (generate(), generate());
        let sealed = seal(b"x", &a.recipient).unwrap();
        assert_eq!(open(&sealed, &b.code), Err(ShareError::Refused));
        let mut cut = sealed.clone();
        cut.truncate(sealed.len() - 5);
        assert_eq!(open(&cut, &a.code), Err(ShareError::Refused));
        let mut flipped = sealed;
        let last = flipped.len() / 2;
        flipped[last] ^= 1;
        assert_eq!(open(&flipped, &a.code), Err(ShareError::Refused));
        assert_eq!(open(b"not a backup", &a.code), Err(ShareError::Refused));
    }

    #[test]
    fn a_mistyped_code_is_invalid_not_refused() {
        let key = generate();
        let mut typo = key.code.clone();
        let i = typo.len() - 3;
        typo.replace_range(i..=i, if &typo[i..=i] == "Q" { "P" } else { "Q" });
        assert_eq!(
            recipient_of(&typo),
            Err(ShareError::Invalid("recovery code"))
        );
        assert_eq!(
            recipient_of("hello"),
            Err(ShareError::Invalid("recovery code"))
        );
    }
}
