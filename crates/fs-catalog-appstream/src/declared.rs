//! Pattern: Adapter – the `fs:` values of a component that declare its kinds' fields and its uses of other modules,
//! into [`Declared`] of the offer. The catalog generator writes them from the package's own description; nobody types
//! them twice.
//!
//! Syntax (one key each, so a repeated key never decides): `fs:fields.<kind>` = `name:basic,name:basic` (the basic type
//! by its word, `secret` ...); `fs:uses.<module>` = `kind,kind`. A key or item that does not parse is left out and
//! reported, never mended; an offer without these keys has an empty `Declared` = "not declared".

use fs_kernel_catalogs::Skipped;
use fs_kernel_catalogs::software::{Declared, DeclaredKind, Uses};
use fs_kernel_types::{BasicType, CheckedName, FieldDescription, KindName, PartName, ProviderName};
use fs_lib_appstream::Component;

use crate::offer::skipped;

const FIELDS: &str = "fs:fields.";
const USES: &str = "fs:uses.";

fn kinds(id: &str, list: &str, left_out: &mut Vec<Skipped>) -> Vec<KindName> {
    list.split(',')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .filter_map(|k| {
            if let Ok(kind) = KindName::parse(k) {
                return Some(kind);
            }
            left_out.push(skipped(
                Some(id),
                &format!("fs:uses: not a kind name: {k:?}"),
            ));
            None
        })
        .collect()
}

fn fields(id: &str, list: &str, left_out: &mut Vec<Skipped>) -> Vec<FieldDescription> {
    let mut out = Vec::new();
    for item in list.split(',').map(str::trim).filter(|i| !i.is_empty()) {
        let parsed = item
            .split_once(':')
            .filter(|(name, _)| PartName::parse(name).is_ok())
            .and_then(|(name, word)| BasicType::from_word(word).map(|basic| (name, basic)));
        match parsed {
            Some((name, basic)) => out.push(FieldDescription::new(name, basic)),
            None => left_out.push(skipped(
                Some(id),
                &format!("fs:fields: not name:basic: {item:?}"),
            )),
        }
    }
    out
}

/// What the component declares; each part empty when the file says nothing.
pub(crate) fn declared(component: &Component, left_out: &mut Vec<Skipped>) -> Declared {
    let id = component.id.as_str();
    let before = left_out.len();
    let mut out = Declared::default();
    let mut seen = std::collections::BTreeSet::new();
    for (key, value) in &component.custom.values {
        if (key.starts_with(FIELDS) || key.starts_with(USES)) && !seen.insert(key.as_str()) {
            left_out.push(skipped(
                Some(id),
                &format!("a repeated key, nothing of this entry is declared: {key:?}"),
            ));
        } else if let Some(kind) = key.strip_prefix(FIELDS) {
            match KindName::parse(kind) {
                Ok(kind) => out
                    .kinds
                    .push(DeclaredKind::new(kind, fields(id, value, left_out))),
                Err(_) => left_out.push(skipped(
                    Some(id),
                    &format!("fs:fields: not a kind name: {kind:?}"),
                )),
            }
        } else if let Some(module) = key.strip_prefix(USES) {
            match ProviderName::parse(module) {
                Ok(module) => out.uses.push(Uses::new(module, kinds(id, value, left_out))),
                Err(_) => left_out.push(skipped(
                    Some(id),
                    &format!("fs:uses: not a module name: {module:?}"),
                )),
            }
        }
    }
    // One item that did not parse drops the WHOLE declared part of the entry: never a half list.
    if left_out.len() > before {
        return Declared::default();
    }
    out
}
