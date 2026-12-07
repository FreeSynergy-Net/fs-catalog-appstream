//! Pattern: Adapter – the object that fits the port of `fs-lib-appstream` to the contract `Exchange`.

use std::collections::BTreeSet;

use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::{CatalogError, Claims, Entry, Exchange};
use fs_lib_appstream::{Metainfo, RoxmltreeMetainfo};

use crate::{claims, offer};

/// The largest file read when nothing else is set (our catalog is below 0.1 MiB).
pub const DEFAULT_MAX_BYTES: usize = 8 * 1024 * 1024;

/// [`AppStreamCollection::claims`] looks no further than this for the root start tag.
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

    /// Serial and expiry the file claims, for bytes that are NOT yet vouched for: a file over the limit is refused
    /// unread, and nothing after the root start tag (at most [`HEAD_BYTES`]) is looked at. Nothing here says that the
    /// rest of the file is readable or true.
    ///
    /// # Errors
    /// [`CatalogError::Format`]: too large, no complete `<components>` start tag in the head, a DOCTYPE, no
    /// `fs-serial`, or an `fs-serial`/`fs-expires` that is not a number (never taken as "absent").
    pub fn claims(&self, bytes: &[u8]) -> Result<Claims, CatalogError> {
        self.limited(bytes)?;
        claims::read(self.reader.as_ref(), &bytes[..bytes.len().min(HEAD_BYTES)])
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

    fn read(&self, bytes: &[u8]) -> Result<Vec<Box<dyn Entry>>, CatalogError> {
        self.limited(bytes)?;
        let xml = std::str::from_utf8(bytes)
            .map_err(|e| CatalogError::Format(format!("catalog file is not UTF-8: {e}")))?;
        let collection = self
            .reader
            .read_collection(xml)
            .map_err(|e| CatalogError::Format(e.message))?;
        let mut ids = BTreeSet::new();
        Ok(collection
            .components
            .iter()
            .filter_map(offer::offer)
            .filter(|o| ids.insert(o.name.as_str().to_owned()))
            .map(|o| Box::new(o) as Box<dyn Entry>)
            .collect())
    }

    fn write(&self, _entries: &[&dyn Entry]) -> Result<Vec<u8>, CatalogError> {
        Err(CatalogError::NotWritable(self.key().to_owned()))
    }
}
