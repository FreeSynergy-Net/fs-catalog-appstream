//! Shared helpers of the tests: a stand-in trust object and the read through it.

// Each test binary uses only a part of these.
#![allow(dead_code)]

use std::fmt::Write;

use fs_catalog_appstream::AppStreamCollection;
use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::software::Offer;
use fs_kernel_catalogs::{
    CatalogError, Entry, Exchange, Fetched, Reading, SourceTrust, TrustRefusal, Vouched,
};
use fs_kernel_signing::Digest;
use sha2::{Digest as _, Sha256};

pub const CATALOG: &[u8] = include_bytes!("../data/catalog-excerpt.xml");

/// Stands for the trust object in these tests.
struct Trust;
impl Keyed for Trust {
    fn key(&self) -> &'static str {
        "test"
    }
}
impl SourceTrust for Trust {
    fn check(&self, _: &Fetched<'_>) -> Result<Vouched, TrustRefusal> {
        Err(TrustRefusal::NoRoot)
    }
}

pub fn digest(bytes: &[u8]) -> Digest {
    let mut hex = String::new();
    for byte in Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").unwrap();
    }
    Digest::parse(&hex).unwrap()
}

pub fn read(format: &AppStreamCollection, bytes: &[u8]) -> Result<Reading, CatalogError> {
    format.read(bytes, &Vouched::by(&Trust, 1, digest(bytes)))
}

pub fn offers(entries: &[Box<dyn Entry>]) -> Vec<&Offer> {
    entries
        .iter()
        .map(|e| e.as_any().downcast_ref::<Offer>().unwrap())
        .collect()
}
