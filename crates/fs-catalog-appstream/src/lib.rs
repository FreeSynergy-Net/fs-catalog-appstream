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
//! # What is left out
//! A component whose id is not a plain package name, a second component with the same id, a component without a usable
//! version, a release without one, and a source artifact or one without sha256, download size, location or usable
//! target: each is named with its reason in `Reading::skipped`. Texts are kept in one language (without `xml:lang`,
//! else `en`, else the first); a remote icon without a hash is not carried.
#![deny(missing_docs)]

mod artifact;
mod claims;
mod collection;
mod offer;

pub use collection::{AppStreamCollection, DEFAULT_MAX_BYTES, HEAD_BYTES};
