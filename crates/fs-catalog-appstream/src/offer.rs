//! Pattern: Adapter – one `AppStream` component into one `Offer`.

use std::collections::BTreeMap;

use fs_kernel_catalogs::software::{Offer, PackageName, Version};
use fs_lib_appstream::{Component, Translated, flat_text};

use crate::artifact;

/// The text without a language, else the English one, else the first.
fn text(texts: &Translated) -> &str {
    texts
        .exact(None)
        .or_else(|| texts.exact(Some("en")))
        .or_else(|| texts.texts.first().map(|(_, t)| t.as_str()))
        .unwrap_or_default()
}

/// Every custom value by its key (repeated keys joined by `,`), plus the few elements a list shows. An icon without a
/// hash is left out: it is never used.
fn properties(component: &Component) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in &component.custom.values {
        out.entry(key.clone())
            .and_modify(|v| {
                v.push(',');
                v.push_str(value);
            })
            .or_insert_with(|| value.clone());
    }
    let mut set = |key: &str, value: String| {
        if !value.is_empty() {
            out.insert(key.to_owned(), value);
        }
    };
    set("description", flat_text(text(&component.description)));
    set(
        "license",
        component.project_license.clone().unwrap_or_default(),
    );
    if let Some(url) = component.urls.iter().find(|u| u.kind == "homepage") {
        set("homepage", url.value.clone());
    }
    let hashed = |i: &&fs_lib_appstream::Icon| i.kind == "remote" && i.fs_sha256.is_some();
    if let Some(icon) = component.icons.iter().find(hashed) {
        set("icon", icon.value.clone());
        set("icon-sha256", icon.fs_sha256.clone().unwrap_or_default());
    }
    out
}

/// `None` when the id is not a plain package name.
pub(crate) fn offer(component: &Component) -> Option<Offer> {
    let name = PackageName::new(&component.id)?;
    let newest = component
        .releases
        .iter()
        .filter_map(|release| {
            let version = Version::parse(release.version.as_deref()?)?;
            let artifacts: Vec<_> = release
                .artifacts
                .iter()
                .filter_map(|a| artifact::artifact(&name, version, &component.custom, a))
                .collect();
            (!artifacts.is_empty()).then_some((version, artifacts))
        })
        .max_by_key(|(version, _)| *version);
    let (version, artifacts) = newest.unwrap_or((Version::new(0, 0, 0), Vec::new()));
    Some(Offer {
        title: text(&component.name).to_owned(),
        summary: text(&component.summary).to_owned(),
        properties: properties(component),
        name,
        version,
        artifacts,
    })
}
