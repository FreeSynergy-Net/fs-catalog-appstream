//! Pattern: Adapter – the one door every text of the file passes: each language through `Language::parse`, each value
//! through the checked type of `fs-types`. A refused one is left out and named; the others stay.

use fs_kernel_catalogs::{Skipped, Translated};
use fs_kernel_types::{BasicValue, Language, TypeProblem};
use fs_lib_appstream::Translated as Written;

use crate::offer::skipped;

/// `C` is the name `AppStream` gives the untranslated text.
fn language(tag: Option<&str>) -> Result<Option<Language>, TypeProblem> {
    match tag {
        None | Some("C") => Ok(None),
        Some(tag) => Language::parse(tag).map(Some),
    }
}

/// Every language of `written`, each value made plain by `plain` first. `field` names it in the reason; nothing of
/// the file's own words goes into a reason.
pub(crate) fn translated<V: BasicValue>(
    written: &Written,
    plain: fn(&str) -> String,
    id: &str,
    field: &str,
    left_out: &mut Vec<Skipped>,
) -> Translated<V> {
    let mut out = Translated::default();
    for (tag, text) in &written.texts {
        let Ok(language) = language(tag.as_deref()) else {
            let why = format!("{field}: refused language tag");
            left_out.push(skipped(Some(id), &why));
            continue;
        };
        match V::parse(&plain(text)) {
            Ok(value) => out.set(language, value),
            Err(problem) => {
                let why = format!("{field}: refused text ({problem:?})");
                left_out.push(skipped(Some(id), &why));
            }
        }
    }
    out
}
