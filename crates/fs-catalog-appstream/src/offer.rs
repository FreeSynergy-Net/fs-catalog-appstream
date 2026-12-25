//! Pattern: Adapter – one `AppStream` component into one `Offer`.

use fs_kernel_catalogs::Skipped;
use fs_kernel_catalogs::software::Offer;
use fs_kernel_os::PackageName;
use fs_lib_appstream::{Component, flat_text};

use crate::{declared, order, properties, release, requires, screenshot, several, texts};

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
    let ordered = order::newest_first(&mut out.releases);
    if !ordered {
        let why = "release order not checked: the releases stay as the file lists them";
        left_out.push(skipped(Some(id), why));
    }
    several::withhold(id, component, &mut out.releases, ordered, left_out);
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
    requires::carry(component, &mut out, left_out);
    out.declared = declared::declared(component, left_out);
    Some(out)
}
