//! Pattern: Adapter – cuts the root start tag off an unvouched file and lets the `AppStream` reader read only that.
//! The XML tokenizer is `quick-xml`; what `fs-serial` and `fs-expires` mean stays with the reader, so head and full
//! read cannot differ in it.

use fs_kernel_catalogs::{CatalogError, Claims};
use fs_lib_appstream::Metainfo;
use quick_xml::Reader;
use quick_xml::events::Event;

fn refused(why: impl Into<String>) -> CatalogError {
    CatalogError::Format(why.into())
}

/// The root start tag of `head` as a document of its own (`<components .../>`).
fn root_tag(head: &[u8]) -> Result<String, CatalogError> {
    // Up to the first byte that is not UTF-8 (the head may end inside a character).
    let head = head.utf8_chunks().next().map_or("", |c| c.valid());
    let mut tokens = Reader::from_str(head);
    loop {
        match tokens.read_event().map_err(|e| refused(e.to_string()))? {
            Event::Start(tag) | Event::Empty(tag) => {
                return Ok(format!("<{}/>", &*tag));
            }
            Event::Decl(_) | Event::Comment(_) | Event::PI(_) => {}
            Event::Text(text) if text.trim_ascii().is_empty() => {}
            _ => return Err(refused("no root element at the head of the file")),
        }
    }
}

pub(crate) fn read(reader: &dyn Metainfo, head: &[u8]) -> Result<Claims, CatalogError> {
    let root = reader
        .read_collection(&root_tag(head)?)
        .map_err(|e| refused(e.message))?;
    // The reader keeps a number it cannot parse among the other attributes; that must not read as "no expiry".
    if root
        .other_attributes
        .iter()
        .any(|(name, _)| name == "fs-serial" || name == "fs-expires")
    {
        return Err(refused("fs-serial or fs-expires is not a number"));
    }
    Ok(Claims {
        serial: root.fs_serial.ok_or_else(|| refused("no fs-serial"))?,
        expires: root.fs_expires,
    })
}
