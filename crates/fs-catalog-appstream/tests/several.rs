//! A release with two files for one target is refused and named; the first one is never taken silently.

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

/// Version and number of files of every release.
fn files(reading: &Reading) -> Vec<(&str, usize)> {
    offers(&reading.entries)[0]
        .releases
        .iter()
        .map(|r| (r.version.as_str(), r.artifacts.len()))
        .collect()
}

fn reasons(reading: &Reading) -> Vec<&str> {
    reading.skipped.iter().map(|s| s.reason.as_str()).collect()
}

#[test]
fn two_files_for_one_target_refuse_the_release_and_nothing_older_takes_its_place() {
    let reading = reading(&[
        release("3.0", &[rpm()]),
        release("2.0", &[rpm(), file("x86_64-linux-gnu", "tar.gz"), rpm()]),
        release("1.0", &[rpm()]),
    ]);
    assert_eq!(files(&reading), [("3.0", 1), ("2.0", 0), ("1.0", 0)]);
    assert_eq!(
        reasons(&reading),
        [
            "release 2.0: several files for one target, the release is refused",
            "release 1.0: files withheld, it may be older than a refused release",
        ]
    );
}

#[test]
fn a_second_file_that_is_unusable_still_counts() {
    let broken = "<artifact fs-format=\"rpm\" platform=\"x86_64-linux-gnu\">\
                  <location>https://example.org/g</location></artifact>"
        .to_owned();
    let reading = reading(&[release("1.0", &[rpm(), broken])]);
    assert_eq!(files(&reading), [("1.0", 0)]);
}

#[test]
fn one_version_written_twice_is_one_release() {
    let reading = reading(&[release("1.0", &[rpm()]), release("1.0", &[rpm()])]);
    assert_eq!(files(&reading), [("1.0", 0), ("1.0", 0)]);
}

#[test]
fn in_an_unchecked_order_no_release_keeps_its_files() {
    let reading = reading(&[
        release("2.0~rc1", &[rpm()]),
        release("1.0", &[rpm(), rpm()]),
    ]);
    assert_eq!(files(&reading), [("2.0~rc1", 0), ("1.0", 0)]);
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
    assert_eq!(files(&reading), [("1.0", 3)]);
    assert_eq!(reasons(&reading), ["source artifact"]);
}
