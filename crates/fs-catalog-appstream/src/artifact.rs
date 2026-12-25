//! Pattern: Adapter – one `<artifact>` into one `Artifact` of the contract. The format is a name that becomes the
//! packager part of the target; no format is known here, so a new one needs no change.

use fs_kernel_catalogs::software::{
    Arch, Artifact, Cell, DestinationId, Mirror, MirrorState, PackagerId, Release, SignatureRef,
    TargetId, ToolchainId,
};
use fs_kernel_os::PackageName;
use fs_kernel_signing::{Digest, SignatureKind};
use fs_lib_appstream::{Artifact as Written, Custom};

/// `platform` (`x86_64-linux-gnu`: architecture, then toolchain; absent: `any`) plus the format (`fs-format` on the
/// artifact, else the component's `fs:format`, else `tar.gz`; a `.` is written `-`).
pub(crate) fn target(custom: &Custom, written: &Written) -> Option<TargetId> {
    let (arch, toolchain) = match written.platform.as_deref() {
        None => ("any", "any"),
        Some(platform) => platform.split_once('-')?,
    };
    let format = written
        .fs_format
        .as_deref()
        .or_else(|| custom.first("fs:format"))
        .unwrap_or("tar.gz");
    Some(TargetId {
        toolchain: ToolchainId::new(toolchain)?,
        arch: Arch::new(arch)?,
        packager: PackagerId::new(&format.replace('.', "-"))?,
    })
}

/// The detached `OpenPGP` signature: `fs-signature` on the artifact; the component's `fs:signature` belongs only to
/// an artifact without its own `fs-format` (the main one).
fn signature(custom: &Custom, written: &Written) -> Option<SignatureRef> {
    let main = || {
        written
            .fs_format
            .is_none()
            .then(|| custom.first("fs:signature"))
            .flatten()
    };
    let url = written.fs_signature.as_deref().or_else(main)?;
    Some(SignatureRef {
        kind: SignatureKind::new(SignatureKind::OPENPGP_DETACHED)?,
        url: Some(url.to_owned()),
    })
}

/// The reason why not, for a source artifact and for one without location, sha256, download size or usable target.
pub(crate) fn artifact(
    package: &PackageName,
    version: &Release,
    custom: &Custom,
    written: &Written,
) -> Result<Artifact, &'static str> {
    if written.kind.as_deref() == Some("source") {
        return Err("source artifact");
    }
    if written.locations.is_empty() {
        return Err("no location");
    }
    let digest = written
        .checksums
        .iter()
        .find(|c| c.kind == "sha256")
        .and_then(|c| Digest::parse(&c.value).ok())
        .ok_or("no usable sha256")?;
    let size = written
        .sizes
        .iter()
        .find(|s| s.kind == "download")
        .and_then(|s| s.bytes)
        .ok_or("no download size")?;
    Ok(Artifact {
        cell: Cell {
            package: package.clone(),
            version: version.clone(),
            target: target(custom, written).ok_or("no usable target")?,
        },
        digest,
        size,
        installed_size: written
            .sizes
            .iter()
            .find(|s| s.kind == "installed")
            .and_then(|s| s.bytes),
        signature: signature(custom, written),
        mirrors: written
            .locations
            .iter()
            .map(|url| Mirror {
                // The file does not name the destination.
                destination: DestinationId(String::new()),
                url: url.clone(),
                state: MirrorState::Live,
            })
            .collect(),
    })
}
