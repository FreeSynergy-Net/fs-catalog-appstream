//! Pattern: Adapter – the object that fits the port of `fs-lib-appstream` to the contract `Exchange`.

use std::collections::BTreeSet;
use std::fmt::Write;

use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::{CatalogError, Claims, Entry, Exchange, Reading, Vouched};
use fs_kernel_signing::Digest;
use fs_lib_appstream::{Metainfo, RoxmltreeMetainfo};
use sha2::{Digest as _, Sha256};

use crate::{claims, offer};

/// The largest file read when nothing else is set (our catalog is below 0.1 MiB).
pub const DEFAULT_MAX_BYTES: usize = 8 * 1024 * 1024;

/// [`Exchange::claims`] of this format looks no further than this for the root start tag.
pub const HEAD_BYTES: usize = 4096;

/// The `AppStream` collection format of the software catalog.
pub struct AppStreamCollection {
    reader: Box<dyn Metainfo + Send + Sync>,
    max_bytes: usize,
}

impl Default for AppStreamCollection {
    fn default() -> Self {
        Self::new()
    }
}

impl AppStreamCollection {
    /// With the reader of `fs-lib-appstream` and [`DEFAULT_MAX_BYTES`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            reader: Box::new(RoxmltreeMetainfo),
            max_bytes: DEFAULT_MAX_BYTES,
        }
    }

    /// With another size limit.
    #[must_use]
    pub fn with_max_bytes(mut self, max_bytes: usize) -> Self {
        self.max_bytes = max_bytes;
        self
    }

    fn limited(&self, bytes: &[u8]) -> Result<(), CatalogError> {
        if bytes.len() > self.max_bytes {
            return Err(CatalogError::Format(format!(
                "catalog file is larger than {} bytes",
                self.max_bytes
            )));
        }
        Ok(())
    }
}

impl Keyed for AppStreamCollection {
    fn key(&self) -> &'static str {
        "appstream-collection"
    }
}

impl Exchange for AppStreamCollection {
    fn kind(&self) -> &'static str {
        "software"
    }

    fn writes(&self) -> bool {
        false
    }

    /// Serial and expiry from the root start tag alone: a file over the limit is refused unread, and nothing after
    /// that tag (at most [`HEAD_BYTES`]) is looked at. Also refused: a DOCTYPE, no `fs-serial`, or an
    /// `fs-serial`/`fs-expires` that is not a number (never taken as "absent").
    fn claims(&self, bytes: &[u8]) -> Result<Claims, CatalogError> {
        self.limited(bytes)?;
        claims::read(self.reader.as_ref(), &bytes[..bytes.len().min(HEAD_BYTES)])
    }

    fn read(&self, bytes: &[u8], vouched: &Vouched) -> Result<Reading, CatalogError> {
        self.limited(bytes)?;
        if measure(bytes).as_ref() != Some(&vouched.seen().digest) {
            return Err(CatalogError::NotVouched);
        }
        let xml = std::str::from_utf8(bytes)
            .map_err(|e| CatalogError::Format(format!("catalog file is not UTF-8: {e}")))?;
        let collection = self
            .reader
            .read_collection(xml)
            .map_err(|e| CatalogError::Format(e.message))?;
        let mut ids = BTreeSet::new();
        let mut reading = Reading::new();
        for error in &collection.errors {
            reading
                .skipped
                .push(offer::skipped(error.id.as_deref(), &error.message));
        }
        for component in &collection.components {
            let Some(found) = offer::offer(component, &mut reading.skipped) else {
                continue;
            };
            if ids.insert(found.name.as_str().to_owned()) {
                reading.entries.push(Box::new(found) as Box<dyn Entry>);
            } else {
                let what = Some(found.name.as_str());
                reading
                    .skipped
                    .push(offer::skipped(what, "a second component with this id"));
            }
        }
        Ok(reading)
    }

    fn write(&self, _entries: &[&dyn Entry]) -> Result<Vec<u8>, CatalogError> {
        Err(CatalogError::NotWritable(self.key().to_owned()))
    }
}

fn measure(bytes: &[u8]) -> Option<Digest> {
    let hex = Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        });
    Digest::parse(&hex).ok()
}
