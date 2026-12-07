//! The conformance of the contract's "NEWEST FIRST": the module `packages` takes the first release and never sorts.

mod common;

use common::{offers, read};
use fs_catalog_appstream::AppStreamCollection;
use fs_kernel_catalogs::Reading;

fn reading(versions: &[&str]) -> Reading {
    let releases = versions
        .iter()
        .map(|v| format!("<release version=\"{v}\"/>"))
        .collect::<Vec<_>>()
        .concat();
    let xml = format!(
        "<components fs-serial=\"1\"><component><id>a</id><name>A</name>\
         <releases>{releases}</releases></component></components>"
    );
    read(&AppStreamCollection::new(), xml.as_bytes()).unwrap()
}

fn listed(reading: &Reading) -> Vec<&str> {
    offers(&reading.entries)[0]
        .releases
        .iter()
        .map(|r| r.version.as_str())
        .collect()
}

#[test]
fn numbered_versions_come_out_newest_first_however_the_file_lists_them() {
    // Each list is written newest first here; the answers are those of `appstreamcli vercmp`.
    let lists: [&[&str]; 6] = [
        &["0.0.22", "0.0.12", "0.0.9"],
        &["10", "2.0", "1.10", "1.2"],
        &["1.0.0", "1.0"],
        &["2.0", "1.02", "1.1.5"],
        &["26.11_6", "26.11_3", "26.11_2"],
        &["26.11_1", "26.11", "26.9"],
    ];
    for newest in lists {
        let mut oldest = newest.to_vec();
        oldest.reverse();
        for written in [newest.to_vec(), oldest] {
            let reading = reading(&written);
            assert_eq!(listed(&reading), newest, "{written:?}");
            assert_eq!(reading.skipped, [], "{written:?}");
        }
    }
}

#[test]
fn a_list_that_cannot_be_ordered_is_left_alone_and_named() {
    let lists: [&[&str]; 6] = [
        &["1.0", "2.0~rc1"],
        &["1.0", "1.0+git1"],
        &["1.0-rc.1", "1.0"],
        &["2.0", "2_0"],
        &["1.0.", "2.0"],
        &["1..0", "2.0"],
    ];
    for written in lists {
        let reading = reading(written);
        assert_eq!(listed(&reading), written);
        let reasons: Vec<&str> = reading.skipped.iter().map(|s| s.reason.as_str()).collect();
        assert_eq!(
            reasons,
            ["release order not checked: the releases stay as the file lists them"],
            "{written:?}"
        );
    }
}

#[test]
fn one_release_needs_no_order() {
    assert_eq!(reading(&["1.0~beta"]).skipped, []);
}
