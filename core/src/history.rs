use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use loro::{ChangeMeta, Frontiers, LoroDoc, VersionVector};

use crate::note::text;
use crate::storage::{
    Database, SavedDocument, StorageError, documents_of_page, open_temporary_database,
    save_new_document,
};
use crate::stroke_storage::attach_to_same_characters;

const MAX_SECONDS_PER_VERSION: i64 = 600;
const RESTORED: &str = "restored";

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PageVersion {
    pub edited_until: Option<SystemTime>,
}

impl PageVersion {
    fn new(seconds: i64) -> Self {
        let since_1970 = u64::try_from(seconds).ok().filter(|seconds| *seconds > 0);
        Self {
            edited_until: since_1970.map(|seconds| UNIX_EPOCH + Duration::from_secs(seconds)),
        }
    }

    fn seconds(&self) -> i64 {
        self.edited_until
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .and_then(|since_1970| i64::try_from(since_1970.as_secs()).ok())
            .unwrap_or(0)
    }
}

pub struct PageHistory {
    documents: Vec<SavedDocument>,
}

impl PageHistory {
    pub fn open(database: &Database, page_id: &str) -> Result<Self, StorageError> {
        let documents = documents_of_page(database, page_id)?
            .iter()
            .map(|id| SavedDocument::open(database.clone(), id))
            .collect::<Result<_, _>>()?;
        Ok(Self { documents })
    }

    pub fn versions_newest_first(&self) -> Result<Vec<PageVersion>, StorageError> {
        let mut edits = BTreeMap::new();
        for change in self.changes()? {
            *edits.entry(change.timestamp).or_insert(false) |=
                change.message.as_deref() == Some(RESTORED);
        }
        let mut versions: Vec<(i64, i64)> = Vec::new();
        for (seconds, is_restored) in edits {
            match versions.last_mut() {
                Some((first, last))
                    if !is_restored && seconds - *first < MAX_SECONDS_PER_VERSION =>
                {
                    *last = seconds;
                }
                _ => versions.push((seconds, seconds)),
            }
        }
        let newest_first = versions.into_iter().rev();
        Ok(newest_first
            .map(|(_, last)| PageVersion::new(last))
            .collect())
    }

    pub fn temporary_copy(&self, version: &PageVersion) -> Result<Database, StorageError> {
        let copy = open_temporary_database()?;
        for saved in &self.documents {
            let past = saved
                .document
                .fork_at(&frontiers(&saved.document, version)?)?;
            save_new_document(&copy, &saved.id, &past)?;
        }
        Ok(copy)
    }

    pub fn restore(&mut self, version: &PageVersion) -> Result<(), StorageError> {
        let latest_edit = self.changes()?.iter().map(|change| change.timestamp).max();
        let now = PageVersion {
            edited_until: Some(SystemTime::now()),
        };
        let restored_at = now.seconds().max(latest_edit.unwrap_or(0) + 1);
        let mut texts = None;
        for saved in &mut self.documents {
            let past_version = frontiers(&saved.document, version)?;
            let past = saved.document.fork_at(&past_version)?;
            saved.document.revert_to(&past_version)?;
            if let Some((past_text, restored_text)) = &texts {
                attach_to_same_characters(&saved.document, past_text, restored_text)?;
            } else if !text(&past).is_empty() {
                texts = Some((past, saved.document.clone()));
            }
            saved.document.set_next_commit_timestamp(restored_at);
            saved.document.set_next_commit_message(RESTORED);
            saved.save()?;
        }
        Ok(())
    }

    fn changes(&self) -> Result<Vec<ChangeMeta>, StorageError> {
        let mut all = Vec::new();
        for saved in &self.documents {
            all.extend(changes(&saved.document)?);
        }
        Ok(all)
    }
}

fn frontiers(document: &LoroDoc, version: &PageVersion) -> Result<Frontiers, StorageError> {
    let until = version.seconds();
    let mut included = VersionVector::default();
    for change in changes(document)? {
        if change.timestamp <= until {
            let length = i32::try_from(change.len).map_err(|_| StorageError::Page)?;
            included.extend_to_include_end_id(change.id.inc(length));
        }
    }
    Ok(document.vv_to_frontiers(&included))
}

fn changes(document: &LoroDoc) -> Result<Vec<ChangeMeta>, StorageError> {
    let mut changes = Vec::new();
    document
        .travel_change_ancestors(&document.oplog_frontiers().to_vec(), &mut |change| {
            changes.push(change);
            ControlFlow::Continue(())
        })
        .map_err(|_| StorageError::Page)?;
    Ok(changes)
}
