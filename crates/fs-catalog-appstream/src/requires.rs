//! Pattern: Adapter – `<requires><id>` of a component as the one property [`KEY`] of the offer (the contract has no
//! field for it): a comma list in file order, each entry `id` or `id compare version` (`b ge 1.2`; without a
//! `compare` the standard means `ge`). This is NOT `fs:requires`, the capability list of ADR 0045.
//!
//! A requirement that cannot be carried is never dropped on its own: whoever installs would not know of it. The
//! entry stays listed, without files. The other items of `<requires>` (`memory`, `modalias` ...) are not carried.

use fs_kernel_catalogs::Skipped;
use fs_kernel_catalogs::software::{Offer, PackageName, Release};
use fs_lib_appstream::{Compare, Component, RelationItem, RelationKind};

use crate::offer::skipped;

const KEY: &str = "requires/id";

fn entry(item: &RelationItem) -> Option<String> {
    let id = PackageName::new(&item.value)?;
    let Some(version) = &item.version else {
        return item.compare.is_none().then(|| id.as_str().to_owned());
    };
    let version = Release::new(version)?;
    let compare = match item.compare.as_ref().unwrap_or(&Compare::Ge) {
        Compare::Eq => "eq",
        Compare::Ne => "ne",
        Compare::Lt => "lt",
        Compare::Gt => "gt",
        Compare::Le => "le",
        Compare::Ge => "ge",
        _ => return None,
    };
    Some(format!("{} {compare} {}", id.as_str(), version.as_str()))
}

/// Call after the properties are set: only the element of the standard fills [`KEY`].
pub(crate) fn carry(component: &Component, offer: &mut Offer, left_out: &mut Vec<Skipped>) {
    let id = Some(component.id.as_str());
    if offer.properties.remove(KEY).is_some() {
        let why = format!("a custom value under the reserved key {KEY:?}");
        left_out.push(skipped(id, &why));
    }
    let entries: Option<Vec<String>> = component
        .relations
        .iter()
        .filter(|r| r.kind == RelationKind::Requires)
        .flat_map(|r| &r.items)
        .filter(|i| i.item == "id")
        .map(entry)
        .collect();
    match entries {
        Some(entries) if entries.is_empty() => {}
        Some(entries) => {
            offer.properties.insert(KEY.to_owned(), entries.join(", "));
        }
        None => {
            offer.releases.iter_mut().for_each(|r| r.artifacts.clear());
            let why = "a required id cannot be carried: no file of this entry is offered";
            left_out.push(skipped(id, why));
        }
    }
}
