//! The object against an excerpt of the real catalog and against hostile heads.

use std::fmt::Write;

use fs_catalog_appstream::{AppStreamCollection, HEAD_BYTES};
use fs_kernel_catalogs::conformance::{Sample, run_exchange};
use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::software::Offer;
use fs_kernel_catalogs::{
    CatalogError, Claims, Entry, Exchange, Fetched, Reading, SourceTrust, TrustRefusal, Vouched,
};
use fs_kernel_signing::Digest;
use sha2::{Digest as _, Sha256};

const CATALOG: &[u8] = include_bytes!("data/catalog-excerpt.xml");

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

fn digest(bytes: &[u8]) -> Digest {
    let mut hex = String::new();
    for byte in Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").unwrap();
    }
    Digest::parse(&hex).unwrap()
}

fn read(format: &AppStreamCollection, bytes: &[u8]) -> Result<Reading, CatalogError> {
    format.read(bytes, &Vouched::by(&Trust, 1, digest(bytes)))
}

#[test]
fn passes_the_shared_conformance_rules() {
    let mut tampered = CATALOG.to_vec();
    *tampered.last_mut().unwrap() ^= 1;
    let sample = Sample {
        bytes: CATALOG,
        digest: digest(CATALOG),
        tampered: &tampered,
        other: digest(b"another file"),
    };
    let report = run_exchange(&AppStreamCollection::new(), &sample);
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    assert_eq!(report.checked, 3);
}

#[test]
fn what_is_left_out_is_named_with_its_reason() {
    let xml = br#"<components fs-serial="1">
<component><id>Not A Name</id></component>
<component><id>norelease</id></component>
<component><id>twice</id><releases><release version="26.11_6">
<artifacts><artifact><location>https://example.org/a</location></artifact></artifacts>
</release></releases></component>
<component><id>twice</id><releases><release version="1.0.0"/></releases></component>
</components>"#;
    let reading = read(&AppStreamCollection::new(), xml).unwrap();
    let kept = offers(&reading.entries);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].version.as_str(), "26.11_6");
    let reasons: Vec<&str> = reading.skipped.iter().map(|s| s.reason.as_str()).collect();
    assert_eq!(
        reasons,
        [
            "the id is not a plain package name",
            "no release with a usable version",
            "no usable sha256",
            "a second component with this id",
        ]
    );
}

fn offers(entries: &[Box<dyn Entry>]) -> Vec<&Offer> {
    entries
        .iter()
        .map(|e| e.as_any().downcast_ref::<Offer>().unwrap())
        .collect()
}

#[test]
fn reads_the_catalog_excerpt_with_one_artifact_list() {
    let entries = read(&AppStreamCollection::new(), CATALOG).unwrap().entries;
    let offers = offers(&entries);
    let packages = offers
        .iter()
        .find(|o| o.name.as_str() == "fs-packages")
        .unwrap();
    assert_eq!(packages.version.to_string(), "0.0.22");
    assert_eq!(packages.property("fs:kind").as_deref(), Some("program"));
    let targets: Vec<String> = packages
        .artifacts
        .iter()
        .map(|a| a.cell.target.to_string())
        .collect();
    assert_eq!(
        targets,
        [
            "linux-gnu+x86_64+tar-gz",
            "linux-gnu+aarch64+rpm",
            "linux-gnu+x86_64+rpm",
            "linux-gnu+x86_64+deb",
            "linux-gnu+aarch64+deb",
        ]
    );
    for a in &packages.artifacts {
        let url = a.signature.as_ref().unwrap().url.clone().unwrap();
        assert_eq!(url, format!("{}.asc", a.mirrors[0].url));
    }
    let tasks = offers
        .iter()
        .find(|o| o.name.as_str() == "fs-tasks")
        .unwrap();
    assert_eq!(tasks.artifacts[0].cell.target.to_string(), "any+any+rpm");
    // `26.11_6` is not our scheme and is carried as it is.
    let zentinel = offers
        .iter()
        .find(|o| o.name.as_str() == "zentinel")
        .unwrap();
    assert_eq!(zentinel.version.as_str(), "26.11_6");
}

#[test]
fn does_not_write() {
    let format = AppStreamCollection::new();
    assert!(!format.writes());
    assert!(matches!(
        format.write(&[]),
        Err(CatalogError::NotWritable(_))
    ));
}

#[test]
fn claims_come_from_the_head_alone() {
    let format = AppStreamCollection::new();
    let expected = Claims {
        serial: 1_795_718_494,
        expires: Some(1_798_742_494),
    };
    assert_eq!(format.claims(CATALOG), Ok(expected));
    // Everything after the root start tag is not looked at, however broken it is.
    let broken_body = b"<?xml version=\"1.0\"?>\n<components fs-serial=\"7\"><<<\xff";
    assert_eq!(
        format.claims(broken_body),
        Ok(Claims {
            serial: 7,
            expires: None
        })
    );
    assert!(read(&format, broken_body).is_err());
}

#[test]
fn a_file_over_the_limit_is_refused_unread() {
    let format = AppStreamCollection::new().with_max_bytes(CATALOG.len() - 1);
    assert!(matches!(
        format.claims(CATALOG),
        Err(CatalogError::Format(_))
    ));
    assert!(matches!(
        read(&format, CATALOG),
        Err(CatalogError::Format(_))
    ));
    let exact = AppStreamCollection::new().with_max_bytes(CATALOG.len());
    assert!(exact.claims(CATALOG).is_ok());
}

#[test]
fn hostile_or_broken_heads_are_refused() {
    let format = AppStreamCollection::new();
    let far = format!(
        "<!--{}--><components fs-serial=\"1\"/>",
        "x".repeat(HEAD_BYTES)
    );
    let long = format!(
        "<components a=\"{}\" fs-serial=\"1\"/>",
        "x".repeat(HEAD_BYTES)
    );
    let hostile: [&[u8]; 11] = [
        b"",
        b"not xml",
        b"junk<components fs-serial=\"1\"/>",
        b"<!DOCTYPE c [<!ENTITY a \"1\">]><components fs-serial=\"&a;\"/>",
        b"<components fs-serial=\"1\"",
        b"<other fs-serial=\"1\"/>",
        b"<components/>",
        b"<components fs-serial=\"-1\"/>",
        b"<components fs-serial=\"1\" fs-expires=\"never\"/>",
        b"<components fs-serial=\"1\" fs-serial=\"2\"/>",
        b"<components fs-serial=\"\xff\"/>",
    ];
    for head in hostile.into_iter().chain([far.as_bytes(), long.as_bytes()]) {
        assert!(
            matches!(format.claims(head), Err(CatalogError::Format(_))),
            "{}",
            String::from_utf8_lossy(head)
        );
    }
}
