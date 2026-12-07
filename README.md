# fs-catalog-appstream

The freedesktop AppStream collection (`catalog.xml`) as one exchange format of the software catalog: object `AppStreamCollection`, which implements `Exchange` of `fs-kernel-catalogs` and reads the XML through `fs-lib-appstream`.

- `claims(bytes)`: serial and expiry only, for bytes nobody has vouched for yet. Size limit (8 MiB, settable), only the root start tag within the first 4 KiB is looked at.
- `read(bytes)`: the entries as `Offer`s with one artifact list; target = platform + format. Call it only with bytes a `SourceTrust` has vouched for; the contract cannot enforce that.
- `write`: not offered (`NotWritable`), there is no writer yet.

What is not carried over is listed in the crate docs. No network, no signature check, no decision about what is installable.

Not released and not published. The contract crates are not on `main` yet: `Cargo.toml` points to a local checkout, so a CI run cannot build this branch.

Pattern: Adapter. Standard: AppStream (freedesktop). Licence: MIT OR Apache-2.0. Claude (Anthropic) helped write this code.
