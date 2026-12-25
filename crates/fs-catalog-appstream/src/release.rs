//! Pattern: Adapter – one `<release>` into one `Released` of the contract, with its usable artifacts.

use fs_kernel_catalogs::Skipped;
use fs_kernel_catalogs::software::{Release, Released};
use fs_kernel_os::PackageName;
use fs_lib_appstream::{Component, Release as Written, flat_text};

use crate::offer::skipped;
use crate::{artifact, texts};

/// `None` when the release has no usable version. The `date` is carried as written; a Unix `timestamp` (the reader
/// hands it over in the same field) is not the ISO form the contract holds and is named instead.
pub(crate) fn released(
    name: &PackageName,
    component: &Component,
    written: &Written,
    left_out: &mut Vec<Skipped>,
) -> Option<Released> {
    let id = name.as_str();
    let Some(version) = written.version.as_deref().and_then(Release::new) else {
        left_out.push(skipped(Some(id), "a release without a usable version"));
        return None;
    };
    let mut out = Released::new(version);
    out.date.clone_from(&written.date);
    if out
        .date
        .as_ref()
        .is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))
    {
        out.date = None;
        left_out.push(skipped(
            Some(id),
            "release date: a timestamp is not carried",
        ));
    }
    out.development = matches!(written.kind.as_deref(), Some("development" | "snapshot"));
    out.notes = texts::translated(
        &written.description,
        flat_text,
        id,
        "release notes",
        left_out,
    );
    for a in &written.artifacts {
        match artifact::artifact(name, &out.version, &component.custom, a) {
            Ok(found) => out.artifacts.push(found),
            Err(why) => {
                let at = a.locations.first().map_or(id, String::as_str);
                left_out.push(skipped(Some(at), why));
            }
        }
    }
    Some(out)
}
