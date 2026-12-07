//! Pattern: Adapter – two files for one target in one release cannot be said in the contract (a cell holds one file,
//! and the first one would be taken silently). That target is refused here and named.
//!
//! Refused means: the target leaves that release, which stays listed with its other targets. It leaves every release
//! behind it too, so that no machine is quietly given an older file in place of the refused one; in a list whose
//! order could not be checked nobody knows what is older, so it leaves all releases. Every (release, target) withheld
//! is named.

use std::collections::{BTreeMap, BTreeSet};

use fs_kernel_catalogs::Skipped;
use fs_kernel_catalogs::software::{Released, TargetId};
use fs_lib_appstream::Component;

use crate::artifact;
use crate::offer::skipped;

/// The (version, target) pairs listed twice. Counted over everything the file writes (but source artifacts),
/// also over files that are left out for another reason, and over two `<release>` elements of one version.
fn doubled(component: &Component) -> BTreeSet<(&str, TargetId)> {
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
                && !seen.insert((version, target.clone()))
            {
                doubled.insert((version, target));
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
    // Per refused target: the first place in the list it is taken away from.
    let mut from = BTreeMap::new();
    for (version, target) in &doubled {
        let Some(found) = releases.iter().position(|r| r.version.as_str() == *version) else {
            continue;
        };
        let found = if ordered { found } else { 0 };
        let first = from.entry(target).or_insert(found);
        *first = found.min(*first);
    }
    for (place, release) in releases.iter_mut().enumerate() {
        for (&target, _) in from.iter().filter(|(_, first)| **first <= place) {
            let had = release.artifacts.len();
            release.artifacts.retain(|a| a.cell.target != *target);
            let why = if doubled.contains(&(release.version.as_str(), target.clone())) {
                "several files, the target is refused"
            } else if release.artifacts.len() < had {
                "file withheld, it may be older than a refused one"
            } else {
                continue;
            };
            let why = format!("release {}, target {target}: {why}", release.version);
            left_out.push(skipped(Some(id), &why));
        }
    }
}
