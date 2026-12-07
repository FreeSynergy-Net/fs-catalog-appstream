//! Pattern: Adapter – one `AppStream` component into one `Offer`.
//!
//! The releases keep the ORDER OF THE FILE (`AppStream` asks for newest first; this reader does not check it). No
//! `VersionOrder` is applied: `AppStream`'s `as_vercmp` and rpm's `rpmvercmp` (and so the crate `rpm-version`) order
//! differently (`1.0^git1` against `1.0.1`; `2.0` against `2_0`), and there is no object that orders like the former.
//! Open until there is one.

use fs_kernel_catalogs::Skipped;
use fs_kernel_catalogs::software::{Offer, PackageName};
use fs_lib_appstream::{Component, flat_text};

use crate::{properties, release, screenshot, texts};

pub(crate) fn skipped(what: Option<&str>, reason: &str) -> Skipped {
    Skipped {
        what: what.map(str::to_owned),
        reason: reason.to_owned(),
    }
}

/// `None` (with the reason in `left_out`) when the id is not a plain package name or no title is usable. A component
/// without a release is an offer too (announced, nothing to install).
pub(crate) fn offer(component: &Component, left_out: &mut Vec<Skipped>) -> Option<Offer> {
    let Some(name) = PackageName::new(&component.id) else {
        let id = Some(component.id.as_str()).filter(|id| !id.is_empty());
        left_out.push(skipped(id, "the id is not a plain package name"));
        return None;
    };
    let id = name.as_str();
    let title = texts::translated(&component.name, str::to_owned, id, "title", left_out);
    if title.is_empty() {
        left_out.push(skipped(Some(id), "no usable title"));
        return None;
    }
    let mut out = Offer::new(name.clone(), title);
    out.summary = texts::translated(&component.summary, str::to_owned, id, "summary", left_out);
    out.description = texts::translated(
        &component.description,
        flat_text,
        id,
        "description",
        left_out,
    );
    out.releases = component
        .releases
        .iter()
        .filter_map(|r| release::released(&name, component, r, left_out))
        .collect();
    out.screenshots = component
        .screenshots
        .iter()
        .filter_map(|s| screenshot::screenshot(id, s, left_out))
        .collect();
    if !component.media_types.is_empty() {
        out.provides
            .insert("mediatype".to_owned(), component.media_types.clone());
    }
    out.properties = properties::properties(component, left_out);
    Some(out)
}
