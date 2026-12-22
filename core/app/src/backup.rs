//! Encrypted backup and restore (MVP-5b).
//!
//! One file holds the person's own data: identity, notes and audit. It is sealed with `age` to a recovery key
//! ([`regia_share::recovery`]): the app shows the private code once and keeps only the public half, so it can back
//! up without the code and nobody (not the relay, not a thief with the file) can read it without the code.
//!
//! A backup is only made after the person proved they kept the code (typed it back). It leaves out `family.json`
//! (this device's private keys and membership: a copy would be a second device pretending to be this one; a new
//! phone joins the family again) and the saved shops (coordinates stay on one phone, R-28).
//! Restore refuses a store that already has notes and checks every line before writing anything.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use regia_domain::{AuditEvent, Envelope};
use regia_share::{ShareError, recovery};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::{
    AUDIT, App, AppError, IDENTITY, Identity, OBJECTS, parse_jsonl, storage, write_atomic,
};

const BACKUP: &str = "backup.json";
const FORMAT: &str = "regia-backup-1";

/// Why a backup was not made or restored. Nothing is written in any of these cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BackupError {
    /// No recovery key yet: set it up first.
    #[error("no recovery key yet")]
    NotSetUp,
    /// The person has not yet typed the code back, so nobody knows it was kept correctly.
    #[error("the recovery code has not been confirmed yet")]
    NotConfirmed,
    /// The code is not a recovery code, or not the one of this backup key.
    #[error("the recovery code is not right")]
    WrongCode,
    /// The file is not a backup made for this code, or is damaged.
    #[error("the file is not a backup that this code opens")]
    Unreadable,
    /// This phone already has notes or a family: restore on a fresh install.
    #[error("this phone already has notes or a family")]
    NotEmpty,
}

/// What the app shows about the backup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupStatus {
    /// A recovery key exists.
    pub set_up: bool,
    /// The person typed the code back.
    pub confirmed: bool,
    /// The last backup the person saved.
    pub last: Option<OffsetDateTime>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Setup {
    recipient: String,
    confirmed: bool,
    /// A new key made while a confirmed one exists: it replaces it only once the person typed its code back, so
    /// leaving the page half way never blocks backups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pending: Option<String>,
    #[serde(default, with = "time::serde::rfc3339::option")]
    last: Option<OffsetDateTime>,
}

/// The sealed content.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bundle {
    format: String,
    /// Public half of the recovery key, so the restored phone keeps making backups the same code opens.
    recipient: String,
    identity: String,
    objects: String,
    audit: String,
}

impl App {
    /// What the app can say about the backup.
    ///
    /// # Errors
    ///
    /// A storage or corruption error.
    pub fn backup_status(&self) -> Result<BackupStatus, AppError> {
        let _lock = self.lock()?;
        Ok(self.setup()?.map_or(
            BackupStatus {
                set_up: false,
                confirmed: false,
                last: None,
            },
            |s| BackupStatus {
                set_up: true,
                confirmed: s.confirmed,
                last: s.last,
            },
        ))
    }

    /// Makes a new recovery key and returns its private code: shown once, never stored. It must be confirmed
    /// before it replaces a confirmed key for later backups (earlier backups still need their own code).
    ///
    /// # Errors
    ///
    /// A storage error.
    pub fn backup_setup(&self) -> Result<String, AppError> {
        let key = recovery::generate();
        let _lock = self.lock()?;
        let setup = match self.setup()? {
            Some(current) if current.confirmed => Setup {
                pending: Some(key.recipient),
                ..current
            },
            _ => Setup {
                recipient: key.recipient,
                confirmed: false,
                pending: None,
                last: None,
            },
        };
        self.write_setup(&setup)?;
        Ok(key.code)
    }

    /// The person typed the code back: if it is the one of the newest key, backups are allowed (and use it).
    ///
    /// # Errors
    ///
    /// [`BackupError::NotSetUp`], or [`BackupError::WrongCode`] for a code that is not this key's.
    pub fn backup_confirm(&self, code: &str) -> Result<(), AppError> {
        let _lock = self.lock()?;
        let mut setup = self.setup()?.ok_or(BackupError::NotSetUp)?;
        let given = recovery::recipient_of(code).map_err(|_| BackupError::WrongCode)?;
        if let Some(pending) = &setup.pending {
            // A new key is waiting: only its code counts, so typing the old one cannot pass for the new one.
            if *pending != given {
                return Err(BackupError::WrongCode.into());
            }
            setup = Setup {
                recipient: given,
                confirmed: true,
                pending: None,
                last: None,
            };
        } else if given == setup.recipient {
            setup.confirmed = true;
        } else {
            return Err(BackupError::WrongCode.into());
        }
        self.write_setup(&setup)
    }

    /// Seals the person's data and writes it to `path` (temp file and rename). It is not yet "the last backup":
    /// the person may still lose the file, so the app calls [`Self::backup_saved`] once it is where they put it.
    ///
    /// # Errors
    ///
    /// [`BackupError::NotSetUp`] or [`BackupError::NotConfirmed`]; [`AppError::Corrupt`] when a stored line is
    /// unreadable (a backup of a damaged store would give false comfort); a storage error.
    pub fn backup_to(&self, path: &Path) -> Result<(), AppError> {
        let _lock = self.lock()?;
        let setup = self.setup()?.ok_or(BackupError::NotSetUp)?;
        if !setup.confirmed {
            return Err(BackupError::NotConfirmed.into());
        }
        let bundle = Bundle {
            format: FORMAT.to_owned(),
            recipient: setup.recipient.clone(),
            identity: read_text(&self.dir.join(IDENTITY), IDENTITY)?,
            objects: read_text(&self.dir.join(OBJECTS), OBJECTS)?,
            audit: read_text(&self.dir.join(AUDIT), AUDIT)?,
        };
        parse_jsonl::<Envelope>(&bundle.objects, OBJECTS)?;
        parse_jsonl::<AuditEvent>(&bundle.audit, AUDIT)?;
        let plain = serde_json::to_vec(&bundle).map_err(|e| storage("backup", &e))?;
        let sealed =
            recovery::seal(&plain, &setup.recipient).map_err(|_| storage("backup", &"sealing"))?;
        write_atomic(path, sealed)
    }

    /// The person saved the file made by [`Self::backup_to`] where they want it: this is the last backup.
    ///
    /// # Errors
    ///
    /// [`BackupError::NotSetUp`] or a storage error.
    pub fn backup_saved(&self, now: OffsetDateTime) -> Result<(), AppError> {
        let _lock = self.lock()?;
        let mut setup = self.setup()?.ok_or(BackupError::NotSetUp)?;
        setup.last = Some(now);
        self.write_setup(&setup)
    }

    /// Restores a backup into this phone's store, and returns the reopened app. Everything is checked before
    /// anything is written; the notes file goes last, so an interrupted restore can be repeated.
    ///
    /// # Errors
    ///
    /// [`BackupError::NotEmpty`] when this phone already has notes or a family, [`BackupError::WrongCode`] for a code that is
    /// not a recovery code, [`BackupError::Unreadable`] for a file this code does not open; a storage error.
    pub fn restore(&self, sealed: &[u8], code: &str) -> Result<Self, AppError> {
        let _lock = self.lock()?;
        if !self.load()?.is_empty() || self.dir.join(crate::family::FAMILY).exists() {
            return Err(BackupError::NotEmpty.into());
        }
        let plain = recovery::open(sealed, code).map_err(|e| match e {
            ShareError::Invalid(_) => BackupError::WrongCode,
            _ => BackupError::Unreadable,
        })?;
        let bundle: Bundle = serde_json::from_slice(&plain).map_err(|_| BackupError::Unreadable)?;
        let unreadable = |_| BackupError::Unreadable;
        if bundle.format != FORMAT {
            return Err(BackupError::Unreadable.into());
        }
        serde_json::from_str::<Identity>(&bundle.identity).map_err(unreadable)?;
        parse_jsonl::<Envelope>(&bundle.objects, OBJECTS).map_err(|_| BackupError::Unreadable)?;
        parse_jsonl::<AuditEvent>(&bundle.audit, AUDIT).map_err(|_| BackupError::Unreadable)?;
        let recipient = recovery::recipient_of(code).map_err(|_| BackupError::WrongCode)?;
        if recipient != bundle.recipient {
            return Err(BackupError::Unreadable.into());
        }
        // Stage all three first: a full disk shows up here, before anything of this phone is replaced.
        let staged = [
            (IDENTITY, &bundle.identity),
            (AUDIT, &bundle.audit),
            (OBJECTS, &bundle.objects),
        ]
        .map(|(name, text)| stage(&self.dir, name, text));
        let staged: Vec<_> = staged.into_iter().collect::<Result<_, _>>()?;
        // The notes file goes last: until it is in place the store is empty and the restore can be repeated.
        for (name, temp) in staged {
            fs::rename(&temp, self.dir.join(name)).map_err(|e| storage(name, &e))?;
        }
        // The person just proved they hold the code: the same code keeps working on this phone.
        self.write_setup(&Setup {
            recipient,
            confirmed: true,
            pending: None,
            last: None,
        })?;
        Self::open(&self.dir)
    }

    fn setup(&self) -> Result<Option<Setup>, AppError> {
        match fs::read_to_string(self.dir.join(BACKUP)) {
            Ok(s) => serde_json::from_str(&s)
                .map(Some)
                .map_err(|_| AppError::Corrupt {
                    file: BACKUP,
                    line: 1,
                }),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(storage(BACKUP, &e)),
        }
    }

    fn write_setup(&self, setup: &Setup) -> Result<(), AppError> {
        let json = serde_json::to_string(setup).map_err(|e| storage(BACKUP, &e))?;
        write_atomic(&self.dir.join(BACKUP), json)
    }
}

/// Writes `text` next to its final place, synced, under a temporary name.
fn stage(dir: &Path, name: &'static str, text: &str) -> Result<(&'static str, PathBuf), AppError> {
    let temp = dir.join(format!("{name}.restore"));
    let mut file = fs::File::create(&temp).map_err(|e| storage(name, &e))?;
    io::Write::write_all(&mut file, text.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|e| storage(name, &e))?;
    Ok((name, temp))
}

fn read_text(path: &Path, file: &str) -> Result<String, AppError> {
    match fs::read_to_string(path) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(storage(file, &e)),
    }
}
