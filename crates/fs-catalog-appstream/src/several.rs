//! Pattern: Adapter – a release that lists two files for one target cannot be said in the contract (a cell holds one
//! file, and the first one would be taken silently). It is refused here and named.
//!
//! Refused means: it stays listed, without files. Every release behind it loses its files too, so that no machine is
//! quietly given an older release in place of the refused one; in a list whose order could not be checked nobody
//! knows what is older, so all releases lose them.

use std::collections::BTreeSet;

use fs_kernel_catalogs::Skipped;
use fs_kernel_catalogs::software::Released;
use fs_lib_appstream::Component;

use crate::artifact;
use crate::offer::skipped;

/// The versions of which one target is listed twice. Counted over everything the file writes (but source artifacts),
/// also over files that are left out for another reason, and over two `<release>` elements of one version.
fn doubled(component: &Component) -> BTreeSet<&str> {
    let mut seen = BTreeSet::new();
    let mut doubled = BTreeSet::new();
    for release in &component.releases {
        let Some(version) = release.version.as_deref() else {
            continue;
        };
        for written in &release.artifacts {
            if written.kind.as_deref() == Some("source") {
                continue;
            }
            if let Some(target) = artifact::target(&component.custom, written)
                && !seen.insert((version, target))
            {
                doubled.insert(version);
            }
        }
    }
    doubled
}

/// Takes the files away as the head of this file says. `ordered`: the releases are known to be newest first.
pub(crate) fn withhold(
    id: &str,
    component: &Component,
    releases: &mut [Released],
    ordered: bool,
    left_out: &mut Vec<Skipped>,
) {
    let doubled = doubled(component);
    let Some(first) = releases
        .iter()
        .position(|r| doubled.contains(r.version.as_str()))
    else {
        return;
    };
    for release in releases
        .iter()
        .filter(|r| doubled.contains(r.version.as_str()))
    {
        let why = format!(
            "release {}: several files for one target, the release is refused",
            release.version
        );
        left_out.push(skipped(Some(id), &why));
    }
    let from = if ordered { first } else { 0 };
    for release in &mut releases[from..] {
        if !release.artifacts.is_empty() && !doubled.contains(release.version.as_str()) {
            let why = format!(
                "release {}: files withheld, it may be older than a refused release",
                release.version
            );
            left_out.push(skipped(Some(id), &why));
        }
        release.artifacts.clear();
    }
}
