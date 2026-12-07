//! Pattern: Adapter – one `<screenshot>` into one `Screenshot` of the contract. Whether it may be shown is not decided
//! here: url, hash and licence are carried as the file says.

use fs_kernel_catalogs::Skipped;
use fs_kernel_catalogs::software::Screenshot;
use fs_kernel_signing::Digest;
use fs_lib_appstream::Screenshot as Written;

use crate::offer::skipped;
use crate::texts;

/// The picture is the `source` image (also one without a `type`), else the first one; thumbnails are not carried.
pub(crate) fn screenshot(
    id: &str,
    written: &Written,
    left_out: &mut Vec<Skipped>,
) -> Option<Screenshot> {
    let image = written
        .images
        .iter()
        .find(|i| matches!(i.kind.as_deref(), None | Some("source")))
        .or_else(|| written.images.first())
        .filter(|i| !i.value.is_empty());
    let Some(image) = image else {
        left_out.push(skipped(Some(id), "a screenshot without an image"));
        return None;
    };
    let mut out = Screenshot::new(&image.value);
    if let Some(hash) = &image.fs_sha256 {
        out.digest = Digest::parse(hash).ok();
        if out.digest.is_none() {
            left_out.push(skipped(Some(id), "a screenshot with an unusable sha256"));
        }
    }
    out.caption = texts::translated(&written.caption, str::to_owned, id, "caption", left_out);
    out.licence.clone_from(&image.fs_license);
    Some(out)
}
