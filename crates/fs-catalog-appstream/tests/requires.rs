//! `<requires><id>` of a component reaches the offer; a requirement that cannot be carried closes the offer.

mod common;

use common::{offers, read};
use fs_catalog_appstream::AppStreamCollection;
use fs_kernel_catalogs::software::{Compare, Release, Requirement};
use fs_kernel_catalogs::{Entry, Reading};
use fs_kernel_os::PackageName;

const HASH: &str = "fadef4b08f16a056e2eac74ceae26baa04ed7f197a5dc6b8f52cbeca844d2fe7";

/// One component with one file and this beside it.
fn reading(beside: &str) -> Reading {
    let xml = format!(
        r#"<components fs-serial="1"><component><id>a</id><name>A</name>{beside}
<releases><release version="1.0"><artifacts><artifact><location>https://example.org/f</location>
<checksum type="sha256">{HASH}</checksum><size type="download">10</size>
</artifact></artifacts></release></releases></component></components>"#
    );
    read(&AppStreamCollection::new(), xml.as_bytes()).unwrap()
}

#[test]
fn every_required_id_is_carried_with_its_version() {
    let reading = reading(
        r#"<requires><id>a-simple</id><memory>2048</memory><id version="1.2">b</id></requires>
<requires><id version="2.0" compare="eq">org.example.C</id></requires>
<recommends><id>not-needed</id></recommends>"#,
    );
    let offer = offers(&reading.entries)[0];
    assert_eq!(
        offer.property("requires/id").as_deref(),
        Some("a-simple, b ge 1.2, org.example.C eq 2.0")
    );
    // The contract's field, the one the install flow reads.
    let name = |n: &str| PackageName::new(n).unwrap();
    let release = |v: &str| Release::new(v).unwrap();
    assert_eq!(
        offer.requires,
        [
            Requirement::any(name("a-simple")),
            Requirement::of(name("b"), Compare::Ge, release("1.2")),
            Requirement::of(name("org.example.C"), Compare::Eq, release("2.0")),
        ]
    );
    // The capability list of ADR 0045 is another thing and is not made up.
    assert_eq!(offer.property("fs:requires"), None);
    assert_eq!(offer.releases[0].artifacts.len(), 1);
    assert_eq!(reading.skipped, []);
}

#[test]
fn only_the_element_of_the_standard_fills_the_property() {
    let reading = reading(r#"<custom><value key="requires/id">made-up</value></custom>"#);
    assert_eq!(offers(&reading.entries)[0].property("requires/id"), None);
    assert_eq!(reading.skipped.len(), 1);
}

#[test]
fn a_requirement_that_cannot_be_carried_takes_the_files_away() {
    for broken in [
        "<id/>",
        "<id>two words</id>",
        "<id>a, b</id>",
        r#"<id version="1 0">b</id>"#,
        r#"<id version="1.0" compare="about">b</id>"#,
        r#"<id compare="ge">b</id>"#,
        // On the offer itself.
        "<id>a</id>",
    ] {
        let reading = reading(&format!("<requires><id>fine</id>{broken}</requires>"));
        let offer = offers(&reading.entries)[0];
        assert_eq!(offer.releases.len(), 1, "{broken}");
        assert_eq!(offer.releases[0].artifacts, [], "{broken}");
        assert_eq!(offer.requires, [], "{broken}");
        let reasons: Vec<&str> = reading.skipped.iter().map(|s| s.reason.as_str()).collect();
        assert_eq!(
            reasons,
            ["a required id cannot be carried: no file of this entry is offered"],
            "{broken}"
        );
    }
}
