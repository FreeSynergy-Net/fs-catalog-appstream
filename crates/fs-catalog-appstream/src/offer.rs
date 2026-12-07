//! Pattern: Adapter – one `AppStream` component into one `Offer`.

use std::collections::BTreeMap;

use fs_kernel_catalogs::Skipped;
use fs_kernel_catalogs::software::{Artifact, Offer, PackageName, Release, Version};
use fs_lib_appstream::{Component, Release as Written, Translated, flat_text};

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

pub(crate) fn skipped(what: Option<&str>, reason: &str) -> Skipped {
    Skipped {
        what: what.map(str::to_owned),
        reason: reason.to_owned(),
    }
}

/// One release with its usable artifacts; what is not usable goes into `left_out`.
fn release(
    name: &PackageName,
    component: &Component,
    written: &Written,
    left_out: &mut Vec<Skipped>,
) -> Option<(Release, Vec<Artifact>)> {
    let Some(version) = written.version.as_deref().and_then(Release::new) else {
        left_out.push(skipped(
            Some(name.as_str()),
            "a release without a usable version",
        ));
        return None;
    };
    let artifacts = written
        .artifacts
        .iter()
        .filter_map(|a| {
            artifact::artifact(name, &version, &component.custom, a)
                .map_err(|why| {
                    let at = a.locations.first().map_or(name.as_str(), String::as_str);
                    left_out.push(skipped(Some(at), why));
                })
                .ok()
        })
        .collect();
    Some((version, artifacts))
}

/// The newest of the releases. By our own scheme when all of them are in it; otherwise the first listed (`AppStream`
/// lists the newest first). Comparing other schemes is the job of the `VersionOrder` object, which does not exist yet.
fn newest(mut releases: Vec<(Release, Vec<Artifact>)>) -> Option<(Release, Vec<Artifact>)> {
    let strict: Option<Vec<Version>> = releases.iter().map(|(r, _)| r.strict()).collect();
    let at = strict
        .and_then(|all| (0..all.len()).max_by_key(|i| all[*i]))
        .unwrap_or(0);
    (at < releases.len()).then(|| releases.swap_remove(at))
}

/// `None` (with the reason in `left_out`) when the id is not a plain package name or no release has a usable version.
pub(crate) fn offer(component: &Component, left_out: &mut Vec<Skipped>) -> Option<Offer> {
    let Some(name) = PackageName::new(&component.id) else {
        let id = Some(component.id.as_str()).filter(|id| !id.is_empty());
        left_out.push(skipped(id, "the id is not a plain package name"));
        return None;
    };
    let (with, without): (Vec<_>, Vec<_>) = component
        .releases
        .iter()
        .filter_map(|r| release(&name, component, r, left_out))
        .partition(|(_, artifacts)| !artifacts.is_empty());
    // Newest release that has an artifact; when none has one, the newest at all, with nothing to install.
    let Some((version, artifacts)) = newest(with).or_else(|| newest(without)) else {
        left_out.push(skipped(
            Some(name.as_str()),
            "no release with a usable version",
        ));
        return None;
    };
    Some(Offer {
        title: text(&component.name).to_owned(),
        summary: text(&component.summary).to_owned(),
        properties: properties(component),
        name,
        version,
        artifacts,
    })
}
