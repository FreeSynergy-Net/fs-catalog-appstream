//! The object against an excerpt of the real catalog and against hostile heads.

mod common;

use common::{CATALOG, digest, offers, read};
use fs_catalog_appstream::{AppStreamCollection, HEAD_BYTES};
use fs_kernel_catalogs::conformance::{Sample, run_exchange};
use fs_kernel_catalogs::{CatalogError, Claims, Entry, Exchange};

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
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    assert_eq!(report.checked(), 3);
    assert!(
        report.is_complete(),
        "skipped or unverifiable rules: {report:?}"
    );
}

#[test]
fn reads_the_catalog_excerpt_with_one_artifact_list_per_release() {
    let entries = read(&AppStreamCollection::new(), CATALOG).unwrap().entries;
    let offers = offers(&entries);
    let find = |name: &str| *offers.iter().find(|o| o.name.as_str() == name).unwrap();
    let packages = find("fs-packages");
    let newest = packages.newest().unwrap();
    assert_eq!(newest.version.to_string(), "0.0.22");
    assert_eq!(newest.date.as_deref(), Some("2026-11-17"));
    assert_eq!(packages.property("fs:kind").as_deref(), Some("program"));
    let targets: Vec<String> = newest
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
    for a in &newest.artifacts {
        let url = a.signature.as_ref().unwrap().url.clone().unwrap();
        assert_eq!(url, format!("{}.asc", a.mirrors[0].url));
    }
    let tasks = find("fs-tasks").newest().unwrap();
    assert_eq!(tasks.artifacts[0].cell.target.to_string(), "any+any+rpm");
    // `26.11_6` is not our scheme and is carried as it is.
    let zentinel = find("zentinel").newest().unwrap();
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
