# Changelog

Version = tag (number scheme 0.N.x: appending = x, a break = N). No tag is set by the work branch.

## Unreleased

- Changed (breaking, pre-V1 working version, only lightly tested, may change): the minimums are raised to the kernel-wave contract line (fs-kernel-catalogs 0.10.0, fs-kernel-signing 0.9.0); `PackageName` now comes from the new dependency fs-kernel-os 0.10.0 (moved there by catalogs 0.10.0); behaviour and every refusal unchanged. AI-assisted by Claude Opus 5.5.

## 0.5.0

- Changed (breaking, pre-V1 working version, only lightly tested, may change): the minimums are raised to the 0.9 contract line (fs-kernel-catalogs 0.9.0, fs-kernel-signing 0.8.7, fs-kernel-types 0.2.6), so the registry copy of this crate no longer drags the 0.8 contracts into a graph. AI-assisted by Claude Sonnet 5.5.

## 0.4.0

- Changed (breaking, pre-V1 working version, only lightly tested, may change): the contract crates are the 0.8 family (fs-kernel-catalogs and fs-kernel-signing 0.8.6) and the types crate is fs-kernel-types 0.2.5 (the retired name fs-types is gone; paths fs_kernel_types).

## 0.3.1

- Working version, only lightly tested, may change. Additive (AI-written, Claude Sonnet 5.5, c3; vault-facts step 2): the `fs:fields.<KindName>` (`name:basic,...`) and `fs:uses.<module>` (`Kind,Kind`) custom values fill `Offer::declared` (fs-kernel-catalogs 0.7.12); one item that does not parse drops the whole declared part of that entry and is reported; a component without them declares nothing ("not declared"). Needs fs-kernel-catalogs >= 0.7.12 and fs-types >= 0.1.15.

## 0.3.0

### English

- Working version, only lightly tested, may change (pre-V1).
- Changed (behaviour): `Offer::requires` is now filled; an offer that requires itself loses its files.
- `<requires><id>` now fills `Offer::requires`, the field of the contract the install flow reads. The property `requires/id` stays as before. A requirement on the component itself is now one that cannot be carried: the entry has no file.
- AI help: written with Claude (Sonnet 5.5).

## 0.2.0

### English

- Working version, only lightly tested, may change (pre-V1).
- Breaking: ported to the 0.7.0 contracts (`fs-kernel-catalogs`, `fs-kernel-signing` from the registry). No 0.6 compatibility layer. Only a test changed: the conformance `Report` has accessors now (`failures()`, `checked()`), and the test also asks `is_complete()`, so a skipped or unverifiable rule fails it. rust-version 1.95.
- Written with the help of Claude (Anthropic).

### Deutsch

- Bricht (Arbeitsstand vor V1, nur leicht getestet): auf die 0.7.0-Verträge umgestellt, keine 0.6-Kompatibilitätsschicht. Nur ein Test geändert. rust-version 1.95.
- Mit Hilfe von Claude (Anthropic) geschrieben.

## 0.1.0

### English

- Contract: fs-kernel-interfaces c4c42e60 (v0.6.1). Pin only, no code change.
- Contract: fs-kernel-interfaces 14ae29a3 (0.6.0). Pin only, no code change.
- First version: `AppStreamCollection`, the `Exchange` object `appstream-collection` of the kind `software`. Reads an AppStream collection (through `fs-lib-appstream` 0.1) into `Offer`s; does not write. `read` takes the `Vouched`, refuses other bytes and names what it left out; a version is carried as written (`26.11_6`). `claims` reads serial and expiry from the root start tag only, with a size limit.
- An `Offer` carries what the file says: texts in every language (refused ones are named), every release, numbered versions newest first (any other list stays in the order of the file and is named), screenshots, media types, installed size; a component without a release is an offer; of a repeated custom key the first value counts.
- Two files for one target in one release: that target is refused and named, in that release and every release behind it (unchecked order: in all of them), instead of the first file being taken silently; the other targets stay.
- `<requires><id>` is carried as the property `requires/id` (`id` or `id ge 1.2`, comma list; not `fs:requires`); an unusable one takes all files of the entry away and is named.
- Written with the help of Claude (Anthropic).

### Deutsch

- Vertrag: fs-kernel-interfaces c4c42e60 (v0.6.1). Nur der Pin, kein Code geaendert.
- Vertrag: fs-kernel-interfaces 14ae29a3 (0.6.0). Nur der Pin, kein Code geaendert.
- Erste Fassung: `AppStreamCollection`, das `Exchange`-Objekt `appstream-collection` der Art `software`. Liest eine AppStream-Sammlung (über `fs-lib-appstream` 0.1) in `Offer`s; schreibt nicht. `read` verlangt das `Vouched`, weist andere Bytes ab und nennt, was ausgelassen wurde; eine Version wird so getragen, wie sie geschrieben steht (`26.11_6`). `claims` liest Seriennummer und Ablauf nur aus dem Wurzel-Starttag, mit Größengrenze.
- Ein `Offer` trägt, was die Datei sagt: Texte in jeder Sprache (abgewiesene werden genannt), jedes release, nummerierte Versionen neueste zuerst (jede andere Liste bleibt in der Reihenfolge der Datei und wird genannt), screenshots, Medientypen, installierte Größe; eine Komponente ohne release ist ein Angebot; von einem wiederholten custom-Schlüssel zählt der erste Wert.
- Zwei Dateien für ein Ziel in einem release: dieses Ziel wird abgelehnt und genannt, in diesem release und in jedem dahinter (ungeprüfte Reihenfolge: in allen), statt still die erste Datei zu nehmen; die anderen Ziele bleiben.
- `<requires><id>` wird als Eigenschaft `requires/id` getragen (`id` oder `id ge 1.2`, Kommaliste; nicht `fs:requires`); ist einer unbrauchbar, bietet der Eintrag keine Datei an und es wird genannt.
- Geschrieben mit Hilfe von Claude (Anthropic).
