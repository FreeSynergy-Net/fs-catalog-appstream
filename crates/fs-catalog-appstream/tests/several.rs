//! Two files for one target: that target is refused and named; the first file is never taken silently.

mod common;

use common::{offers, read};
use fs_catalog_appstream::AppStreamCollection;
use fs_kernel_catalogs::Reading;

const SHA: &str = "fadef4b08f16a056e2eac74ceae26baa04ed7f197a5dc6b8f52cbeca844d2fe7";

fn file(platform: &str, format: &str) -> String {
    format!(
        "<artifact fs-format=\"{format}\" platform=\"{platform}\">\
         <location>https://example.org/f</location>\
         <checksum type=\"sha256\">{SHA}</checksum><size type=\"download\">1</size></artifact>"
    )
}

fn rpm() -> String {
    file("x86_64-linux-gnu", "rpm")
}

fn release(version: &str, files: &[String]) -> String {
    format!(
        "<release version=\"{version}\"><artifacts>{}</artifacts></release>",
        files.concat()
    )
}

fn reading(releases: &[String]) -> Reading {
    let xml = format!(
        "<components fs-serial=\"1\"><component><id>a</id><name>A</name>\
         <releases>{}</releases></component></components>",
        releases.concat()
    );
    read(&AppStreamCollection::new(), xml.as_bytes()).unwrap()
}

fn tar() -> String {
    file("x86_64-linux-gnu", "tar.gz")
}

fn deb() -> String {
    file("x86_64-linux-gnu", "deb")
}

/// Version and the formats of the files of every release.
fn files(reading: &Reading) -> Vec<(&str, Vec<&str>)> {
    offers(&reading.entries)[0]
        .releases
        .iter()
        .map(|r| {
            let formats = r.artifacts.iter().map(|a| a.cell.target.packager.as_str());
            (r.version.as_str(), formats.collect())
        })
        .collect()
}

fn reasons(reading: &Reading) -> Vec<&str> {
    reading.skipped.iter().map(|s| s.reason.as_str()).collect()
}

const RPM: &str = "linux-gnu+x86_64+rpm";
const DEB: &str = "linux-gnu+x86_64+deb";

fn refused(version: &str, target: &str) -> String {
    format!("release {version}, target {target}: several files, the target is refused")
}

fn withheld(version: &str, target: &str) -> String {
    format!("release {version}, target {target}: file withheld, it may be older than a refused one")
}

#[test]
fn a_doubled_target_leaves_that_release_and_every_one_behind_it_and_nothing_else() {
    let reading = reading(&[
        release("3.0", &[rpm()]),
        release("2.0", &[rpm(), tar(), rpm()]),
        release("1.0", &[rpm(), tar()]),
        release("0.9", &[tar()]),
    ]);
    assert_eq!(
        files(&reading),
        [
            ("3.0", vec!["rpm"]),
            ("2.0", vec!["tar-gz"]),
            ("1.0", vec!["tar-gz"]),
            ("0.9", vec!["tar-gz"]),
        ]
    );
    assert_eq!(
        reasons(&reading),
        [refused("2.0", RPM), withheld("1.0", RPM)]
    );
}

#[test]
fn every_doubled_target_starts_at_its_newest_doubled_release() {
    let reading = reading(&[
        release("1.0", &[rpm(), rpm(), deb()]),
        release("3.0", &[rpm(), rpm(), deb(), tar()]),
        release("2.0", &[rpm(), deb(), deb()]),
    ]);
    assert_eq!(
        files(&reading),
        [
            ("3.0", vec!["deb", "tar-gz"]),
            ("2.0", vec![]),
            ("1.0", vec![]),
        ]
    );
    assert_eq!(
        reasons(&reading),
        [
            refused("3.0", RPM),
            refused("2.0", DEB),
            withheld("2.0", RPM),
            withheld("1.0", DEB),
            refused("1.0", RPM),
        ]
    );
}

#[test]
fn a_second_file_that_is_unusable_still_counts() {
    let broken = "<artifact fs-format=\"rpm\" platform=\"x86_64-linux-gnu\">\
                  <location>https://example.org/g</location></artifact>"
        .to_owned();
    let reading = reading(&[release("1.0", &[rpm(), broken, tar()])]);
    assert_eq!(files(&reading), [("1.0", vec!["tar-gz"])]);
    assert!(reasons(&reading).contains(&refused("1.0", RPM).as_str()));
}

#[test]
fn one_version_written_twice_is_one_release() {
    let reading = reading(&[release("1.0", &[rpm()]), release("1.0", &[rpm(), tar()])]);
    assert_eq!(files(&reading), [("1.0", vec![]), ("1.0", vec!["tar-gz"])]);
    assert_eq!(
        reasons(&reading),
        [refused("1.0", RPM), refused("1.0", RPM)]
    );
}

#[test]
fn in_an_unchecked_order_the_doubled_target_leaves_every_release() {
    let reading = reading(&[
        release("2.0~rc1", &[rpm(), tar()]),
        release("1.0", &[rpm(), rpm()]),
        release("0.9", &[deb()]),
    ]);
    assert_eq!(
        files(&reading),
        [
            ("2.0~rc1", vec!["tar-gz"]),
            ("1.0", vec![]),
            ("0.9", vec!["deb"]),
        ]
    );
    assert_eq!(
        reasons(&reading)[1..],
        [withheld("2.0~rc1", RPM), refused("1.0", RPM)]
    );
}

#[test]
fn different_targets_and_a_source_artifact_are_not_several() {
    let source = "<artifact type=\"source\" fs-format=\"rpm\" platform=\"x86_64-linux-gnu\">\
                  <location>https://example.org/s</location></artifact>"
        .to_owned();
    let reading = reading(&[release(
        "1.0",
        &[
            rpm(),
            file("aarch64-linux-gnu", "rpm"),
            file("x86_64-linux-gnu", "deb"),
            source,
        ],
    )]);
    assert_eq!(files(&reading), [("1.0", vec!["rpm", "rpm", "deb"])]);
    assert_eq!(reasons(&reading), ["source artifact"]);
}
