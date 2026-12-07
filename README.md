# fs-catalog-appstream

The freedesktop AppStream collection (`catalog.xml`) as one exchange format of the software catalog: object `AppStreamCollection`, which implements `Exchange` of `fs-kernel-catalogs` and reads the XML through `fs-lib-appstream`.

- `claims(bytes)`: serial and expiry only, the only call for bytes nobody has vouched for. Size limit (8 MiB, settable), only the root start tag within the first 4 KiB is looked at.
- `read(bytes, vouched)`: the entries as `Offer`s (texts in every language, every release with its artifacts, numbered versions newest first, any other list in the order of the file and named as left unchecked, target = platform + format; screenshots, media types, sizes; `<requires><id>` as the property `requires/id`, a comma list of `id` or `id compare version`, not to be confused with `fs:requires`), and what was left out with its reason. If one required id cannot be carried, the entry has no file. A target with two files in one release is refused: it leaves that release and every release behind it (unchecked order: all of them), the other targets stay, and each one withheld is named. It refuses bytes the proof was not given for. A version is carried as the publisher wrote it.
- `write`: not offered (`NotWritable`), there is no writer yet.

What is not carried over is listed in the crate docs. No network, no signature check, no decision about what is installable.

Not released and not published. The contract crates are not on `main` yet: `Cargo.toml` points to a local checkout, so a CI run cannot build this branch.

Pattern: Adapter. Standard: AppStream (freedesktop). Licence: MIT OR Apache-2.0. Claude (Anthropic) helped write this code.
