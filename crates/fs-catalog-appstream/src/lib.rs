//! Pattern: Adapter – the freedesktop `AppStream` collection as one [`Exchange`](fs_kernel_catalogs::Exchange) object
//! of the software catalog: XML in, [`Offer`](fs_kernel_catalogs::software::Offer)s out.
//!
//! The XML is read by `fs-lib-appstream` (its port `Metainfo`); this crate only maps. It does not fetch, sign, verify,
//! decide what is installable or filter by machine. It reads only: the format has no writer yet.
//!
//! # Order of use
//! `Exchange::claims` is the ONLY call for bytes nobody has vouched for. Hand its result to the trust objects;
//! `Exchange::read` takes their `Vouched` and refuses (`NotVouched`) bytes with another SHA-256.
//!
//! # What is carried
//! Title, summary, description, release notes and captions in every language of the file, each through the checked
//! types of `fs-types`; every release (newest first, see `order.rs`) with its artifacts; screenshots,
//! media types, download and installed size; `<requires><id>` as `Offer::requires` and as the property `requires/id`
//! (see `requires.rs`). A
//! component without a release is an offer.
//!
//! # What is left out
//! Named with its reason in `Reading::skipped`: a component without id, with an id that is not a plain package name,
//! without a usable title or with the id of an earlier one; a refused text or language tag; a release without a usable
//! version; a release date that is a Unix timestamp; a screenshot without an image, an unusable picture hash; a source
//! artifact or one without sha256, download size, location or usable target; each further value of a repeated custom
//! key; releases whose order could not be checked (kept, in the order of the file); two files for one target in one
//! release (the target is refused, there and in every release behind it, see `several.rs`); a required id that cannot be
//! carried (then the entry has no file); a custom value under `requires/id`. Not named: markup of long texts (they are flattened to one paragraph), thumbnails, a remote icon without a
//! hash, `provides` other than `mediatype`, `extends`, relations other than `<requires><id>` and other addresses than the homepage.
#![deny(missing_docs)]

mod artifact;
mod claims;
mod collection;
mod declared;
mod offer;
mod order;
mod properties;
mod release;
mod requires;
mod screenshot;
mod several;
mod texts;

pub use collection::{AppStreamCollection, DEFAULT_MAX_BYTES, HEAD_BYTES};
