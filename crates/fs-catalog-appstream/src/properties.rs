//! Pattern: Adapter – what the component says beside the typed fields, as the string properties of the entry.

use std::collections::BTreeMap;

use fs_kernel_catalogs::Skipped;
use fs_lib_appstream::{Component, Icon};

use crate::offer::skipped;

/// Every custom value by its key (of a repeated key the FIRST; each further one is named), plus `license`,
/// `homepage` and the icon. An icon without a hash is left out: it is never used.
pub(crate) fn properties(
    component: &Component,
    left_out: &mut Vec<Skipped>,
) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in &component.custom.values {
        if out.contains_key(key) {
            let why = format!("a repeated custom key, the first value counts: {key:?}");
            left_out.push(skipped(Some(&component.id), &why));
        } else {
            out.insert(key.clone(), value.clone());
        }
    }
    let mut set = |key: &str, value: &str| {
        if !value.is_empty() {
            out.insert(key.to_owned(), value.to_owned());
        }
    };
    set(
        "license",
        component.project_license.as_deref().unwrap_or_default(),
    );
    if let Some(url) = component.urls.iter().find(|u| u.kind == "homepage") {
        set("homepage", &url.value);
    }
    let hashed = |i: &&Icon| i.kind == "remote" && i.fs_sha256.is_some();
    if let Some(icon) = component.icons.iter().find(hashed) {
        set("icon", &icon.value);
        set("icon-sha256", icon.fs_sha256.as_deref().unwrap_or_default());
    }
    out
}
