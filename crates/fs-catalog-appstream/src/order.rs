//! Pattern: Adapter – puts the releases of one component newest first, as the contract `Offer` asks, with the crate
//! `rpm-version`. Deviation: not a `VersionOrder` object, because that one must be total and this one is not.
//!
//! `rpmvercmp` and `AppStream`'s `as_vercmp` are different rules (`2.0` against `2_0`, `^`, pre-releases). They agree
//! on numbered versions: digit runs joined by single `.` or `_`, with the same separator at every place two versions
//! share (`1.2`, `1.2.0`, `26.11_6`). Only such a list is sorted; any other keeps the order of the file and is named
//! in `Reading::skipped`, never guessed.

use fs_kernel_catalogs::software::Released;
use rpm_version::rpm_evr_compare;

/// The separators of a numbered version, in order; `None` for any other version text.
fn separators(version: &str) -> Option<String> {
    let mut found = String::new();
    for part in version.split_inclusive(['.', '_']) {
        let digits = part.trim_end_matches(['.', '_']);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        found.push_str(&part[digits.len()..]);
    }
    // A version that ends with a separator has one more separator than places between numbers.
    (!version.ends_with(['.', '_'])).then_some(found)
}

/// Sorts newest first and answers `true`; answers `false` and changes nothing when the list cannot be ordered.
pub(crate) fn newest_first(releases: &mut [Released]) -> bool {
    if releases.len() < 2 {
        return true;
    }
    let Some(all) = releases
        .iter()
        .map(|r| separators(r.version.as_str()))
        .collect::<Option<Vec<_>>>()
    else {
        return false;
    };
    let longest = all
        .iter()
        .max_by_key(|s| s.len())
        .map_or("", String::as_str);
    if !all.iter().all(|s| longest.starts_with(s.as_str())) {
        return false;
    }
    // Stable: releases that count as the same version stay as the file lists them.
    releases.sort_by(|a, b| rpm_evr_compare(b.version.as_str(), a.version.as_str()));
    true
}
