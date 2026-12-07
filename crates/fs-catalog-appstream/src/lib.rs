//! Pattern: Adapter – the freedesktop `AppStream` collection as one [`Exchange`](fs_kernel_catalogs::Exchange) object
//! of the software catalog: XML in, [`Offer`](fs_kernel_catalogs::software::Offer)s out.
//!
//! The XML is read by `fs-lib-appstream` (its port `Metainfo`); this crate only maps. It does not fetch, sign, verify,
//! decide what is installable or filter by machine. It reads only: the format has no writer yet.
//!
//! # Order of use (the caller's duty)
//! [`AppStreamCollection::claims`] is the ONLY call that is meant for bytes nobody has vouched for. Hand its result to
//! the trust objects; call `Exchange::read` only with bytes a `SourceTrust` has `Vouched` for. The contract's `read`
//! takes no proof, so this crate cannot enforce it.
//!
//! # What the contract cannot carry (dropped without a message)
//! A component whose id is not a plain package name, one without `<id>`, a second component with the same id, an
//! artifact without sha256, download size, location or a usable target. Texts are kept in one language (without
//! `xml:lang`, else `en`, else the first). A component with no release whose version is `major.minor.patch[-pre]` and
//! has a usable artifact is returned with version `0.0.0` and no artifacts: nothing of it can be installed.
#![deny(missing_docs)]

mod artifact;
mod claims;
mod collection;
mod offer;

pub use collection::{AppStreamCollection, DEFAULT_MAX_BYTES, HEAD_BYTES};
