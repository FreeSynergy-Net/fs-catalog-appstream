//! Pattern: Adapter – `<requires><id>` of a component as `Offer::requires` of the contract, the one field the install
//! flow reads; the same list also stays as the property [`KEY`] (a comma list in file order, each entry `id` or
//! `id compare version`, `b ge 1.2`; without a `compare` the standard means `ge`), so that a reader that only knows
//! the property keeps refusing. This is NOT `fs:requires`, the capability list of ADR 0045.
//!
//! A requirement that cannot be carried (no usable id, an unknown comparison, a version the door refuses, a
//! requirement on the offer itself) is never dropped on its own: whoever installs would not know of it. The entry
//! stays listed, without files, and carries none of its requirements. The other items of `<requires>` (`memory`,
//! `modalias` ...) are not carried.

use fs_kernel_catalogs::Skipped;
use fs_kernel_catalogs::software::{self, Offer, Release, Requirement};
use fs_kernel_os::PackageName;
use fs_lib_appstream::{Compare, Component, RelationItem, RelationKind};

use crate::offer::skipped;

const KEY: &str = "requires/id";

/// The word of the standard, as the contract knows it; `None`: one this version does not know.
fn comparison(compare: Option<&Compare>) -> Option<software::Compare> {
    Some(match compare.unwrap_or(&Compare::Ge) {
        Compare::Eq => software::Compare::Eq,
        Compare::Ne => software::Compare::Ne,
        Compare::Lt => software::Compare::Lt,
        Compare::Gt => software::Compare::Gt,
        Compare::Le => software::Compare::Le,
        Compare::Ge => software::Compare::Ge,
        _ => return None,
    })
}

fn entry(item: &RelationItem, own: &PackageName) -> Option<Requirement> {
    let id = PackageName::new(&item.value).filter(|id| id != own)?;
    let Some(version) = &item.version else {
        return item.compare.is_none().then(|| Requirement::any(id));
    };
    let version = Release::new(version)?;
    Some(Requirement::of(
        id,
        comparison(item.compare.as_ref())?,
        version,
    ))
}

fn written(needed: &Requirement) -> String {
    match &needed.release {
        None => needed.name.as_str().to_owned(),
        Some((compare, version)) => format!(
            "{} {} {}",
            needed.name.as_str(),
            compare.as_str(),
            version.as_str()
        ),
    }
}

/// Call after the properties are set: only the element of the standard fills [`KEY`] and `Offer::requires`.
pub(crate) fn carry(component: &Component, offer: &mut Offer, left_out: &mut Vec<Skipped>) {
    let id = Some(component.id.as_str());
    if offer.properties.remove(KEY).is_some() {
        let why = format!("a custom value under the reserved key {KEY:?}");
        left_out.push(skipped(id, &why));
    }
    let own = offer.name.clone();
    let entries: Option<Vec<Requirement>> = component
        .relations
        .iter()
        .filter(|r| r.kind == RelationKind::Requires)
        .flat_map(|r| &r.items)
        .filter(|i| i.item == "id")
        .map(|i| entry(i, &own))
        .collect();
    match entries {
        Some(entries) if entries.is_empty() => {}
        Some(entries) => {
            let list: Vec<String> = entries.iter().map(written).collect();
            offer.properties.insert(KEY.to_owned(), list.join(", "));
            offer.requires = entries;
        }
        None => {
            offer.releases.iter_mut().for_each(|r| r.artifacts.clear());
            let why = "a required id cannot be carried: no file of this entry is offered";
            left_out.push(skipped(id, why));
        }
    }
}
