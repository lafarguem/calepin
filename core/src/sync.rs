use std::collections::BTreeSet;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::storage::{Database, MAX_CHANGE_BYTES, StorageError, split_large_changes};
use crate::sync_key::{SyncKey, random_bytes};

const SERVER_URL: &str = "https://calepin.calepin-notes.workers.dev/sync";
const TIMEOUT_SECONDS: u64 = 30;
const MAX_RESPONSE_BYTES: u64 = 16_000_000;

#[derive(Debug, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum SyncError {
    #[error("The server cannot be reached: {0}")]
    Connection(#[from] ureq::Error),
    #[error("The server already belongs to a notebook with another recovery key")]
    OtherNotebook,
    #[error("This is not a recovery key")]
    RecoveryKey,
    #[error("The notes on the server cannot be decrypted")]
    Encryption,
    #[error("The notes on the server are damaged")]
    Batch,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl From<rusqlite::Error> for SyncError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Storage(error.into())
    }
}

pub trait Server {
    fn exchange(&self, token: &str, after: i64, encrypted: &str) -> Result<String, SyncError>;
}

pub struct CloudflareServer;

impl Server for CloudflareServer {
    fn exchange(&self, token: &str, after: i64, encrypted: &str) -> Result<String, SyncError> {
        let response = ureq::post(SERVER_URL)
            .config()
            .timeout_global(Some(std::time::Duration::from_secs(TIMEOUT_SECONDS)))
            .build()
            .query("after", after.to_string())
            .header("Authorization", format!("Bearer {token}"))
            .send(encrypted);
        match response {
            Err(ureq::Error::StatusCode(403)) => Err(SyncError::OtherNotebook),
            Err(error) => Err(error.into()),
            Ok(mut response) => Ok(response
                .body_mut()
                .with_config()
                .limit(MAX_RESPONSE_BYTES)
                .read_to_string()?),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Batch {
    device: [u8; 16],
    changes: Vec<Change>,
}

#[derive(Serialize, Deserialize)]
struct Change {
    document: String,
    bytes: Vec<u8>,
}

struct Link {
    key: SyncKey,
    device: [u8; 16],
    last_sequence: i64,
}

struct Unsent {
    sequences: Vec<i64>,
    changes: Vec<Change>,
}

pub fn saved_key(database: &Database) -> Result<Option<SyncKey>, SyncError> {
    Ok(link(database)?.map(|link| link.key))
}

pub fn start(database: &Database, server: &impl Server, key: &SyncKey) -> Result<(), SyncError> {
    server.exchange(&key.access_token()?, 0, "")?;
    split_large_changes(database)?;
    let mut database = database.lock();
    let transaction = database.transaction()?;
    transaction.execute("UPDATE changes SET is_uploaded = 0", [])?;
    transaction.execute(
        "INSERT OR REPLACE INTO sync (id, key, device, last_sequence) VALUES (1, ?1, ?2, 0)",
        params![key.as_bytes(), random_bytes::<16>()?],
    )?;
    transaction.commit()?;
    Ok(())
}

pub fn exchange_all(
    database: &Database,
    server: &impl Server,
) -> Result<BTreeSet<String>, SyncError> {
    let mut changed_page_ids = BTreeSet::new();
    while let Some(link) = link(database)? {
        let unsent = unsent(database)?;
        let sequences = unsent.sequences;
        let batch = Batch {
            device: link.device,
            changes: unsent.changes,
        };
        let encrypted = if batch.changes.is_empty() {
            String::new()
        } else {
            let bytes = postcard::to_stdvec(&batch).map_err(|_| SyncError::Batch)?;
            link.key.encrypt(&bytes)?
        };
        let response =
            server.exchange(&link.key.access_token()?, link.last_sequence, &encrypted)?;
        let received = response
            .lines()
            .map(|line| decoded(&link.key, line))
            .collect::<Result<Vec<_>, _>>()?;
        if received.is_empty() && sequences.is_empty() {
            break;
        }
        let from_others = received
            .iter()
            .filter(|(_, sent)| sent.device != link.device);
        for change in from_others.flat_map(|(_, sent)| &sent.changes) {
            let page_id = change.document.split('/').next().unwrap_or_default();
            changed_page_ids.insert(page_id.to_owned());
        }
        save_exchange(
            database,
            &link,
            sequences.iter().zip(&batch.changes),
            &received,
        )?;
    }
    Ok(changed_page_ids)
}

fn decoded(key: &SyncKey, line: &str) -> Result<(i64, Batch), SyncError> {
    let (sequence, encrypted) = line.split_once(' ').ok_or(SyncError::Batch)?;
    let sequence = sequence.parse().map_err(|_| SyncError::Batch)?;
    let batch = postcard::from_bytes(&key.decrypt(encrypted)?).map_err(|_| SyncError::Batch)?;
    Ok((sequence, batch))
}

fn link(database: &Database) -> Result<Option<Link>, SyncError> {
    let saved = database
        .lock()
        .query_row("SELECT key, device, last_sequence FROM sync", [], |row| {
            Ok((row.get::<_, Vec<u8>>(0)?, row.get(1)?, row.get(2)?))
        })
        .optional()?;
    saved
        .map(|(key, device, last_sequence)| {
            Ok(Link {
                key: SyncKey::from_bytes(&key)?,
                device,
                last_sequence,
            })
        })
        .transpose()
}

fn unsent(database: &Database) -> Result<Unsent, SyncError> {
    let database = database.lock();
    let mut query = database.prepare(
        "SELECT sequence, document, bytes FROM changes WHERE is_uploaded = 0 ORDER BY sequence",
    )?;
    let mut rows = query.query([])?;
    let mut unsent = Unsent {
        sequences: Vec::new(),
        changes: Vec::new(),
    };
    let mut total_bytes = 0;
    while let Some(row) = rows.next()? {
        let bytes: Vec<u8> = row.get(2)?;
        total_bytes += bytes.len();
        if total_bytes > MAX_CHANGE_BYTES && !unsent.changes.is_empty() {
            break;
        }
        unsent.sequences.push(row.get(0)?);
        unsent.changes.push(Change {
            document: row.get(1)?,
            bytes,
        });
    }
    Ok(unsent)
}

fn save_exchange<'a>(
    database: &Database,
    link: &Link,
    sent: impl Iterator<Item = (&'a i64, &'a Change)>,
    received: &[(i64, Batch)],
) -> Result<(), SyncError> {
    let mut database = database.lock();
    let transaction = database.transaction()?;
    for (sequence, change) in sent {
        transaction.execute(
            "UPDATE changes SET is_uploaded = 1 WHERE sequence = ?1 AND bytes = ?2",
            params![sequence, change.bytes],
        )?;
    }
    for (sequence, batch) in received {
        if batch.device != link.device {
            for change in &batch.changes {
                transaction.execute(
                    "INSERT INTO changes (document, bytes, is_uploaded) VALUES (?1, ?2, 1)",
                    params![change.document, change.bytes],
                )?;
            }
        }
        transaction.execute("UPDATE sync SET last_sequence = ?1", [sequence])?;
    }
    transaction.commit()?;
    Ok(())
}
