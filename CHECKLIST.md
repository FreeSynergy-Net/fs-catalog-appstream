# Checklist fs-catalog-appstream

What is left to complete THIS repo (see the central checklist for items that change several repos).

- [x] 2026-12-15 Port to the 0.7.0 contracts (`fs-kernel-catalogs`, `fs-kernel-signing`).
- [ ] Dependency `fs-types` is the old pointer name: use `fs-kernel-types`.
- [ ] 21.12. Adapter skips artifacts without a download size · the old reader accepts them; today's catalog has all 39 with a size
- [ ] 21.12. Appstream reader fills requirement field (requirement step b) · The adapter fills the new field and drops the text property; mutants stay killed
- [ ] 21.12. Documentation sentence on claims in the contract still open · card
- [ ] 21.12. Exchange read takes no vouch; full read only after vouch is the flow's duty · the exchange cannot enforce it, so the install flow must
- [ ] 21.12. Format and service fill of the offer (step F-2), after the format contract F-1 is on main · open: waits on contract
- [ ] 21.12. Identity gate red because of a wrong commit author · the old branch's commit carries the wrong author; a re-authored branch exists, but its program-code gate is red because the appstream repo counts as a program repo (started)
- [ ] 21.12. Mirror destination empty; writer needs a destination attribute · the file names no destination, so the writer side needs the attribute
- [ ] 21.12. Newest release with a file for this machine should be offered · the offer uses the newest release with any file, so an older installable version is not offered when the newest lacks a file for this platform
- [ ] 21.12. No total version order for AppStream releases · the decision is whether to build a VersionOrder object (no checked crate ports the AppStream comparison); until then file order or strict order; rpm-version rejected because the two rules differ (decision needed)
- [ ] 21.12. Offer data not carried by the contract · translations, screenshots, release notes and history, development release type, media types, installed size, provides other than mediatype, extends, relations and addresses other than homepage are not carried
- [ ] 21.12. Recommends and supports not counted as requirements · The adapter must not count recommends or supports items as requirements; tested there
- [ ] 21.12. Release list with several files for one target · narrow refusal built on the flow-several branch: only releases with doubled targets are refused (whole release, including its tar.gz); older releases also lose their files; the reviewer decides (started) (decision needed)
- [ ] 21.12. Repeated requirement key: only the first is kept · a repeated fs:requires key keeps the first value; the others only appear as skipped (before joined with a comma); reviewer decides (decision needed)
- [ ] 21.12. Repo for the AppStream catalog object · create the repo and the object over the AppStream reader; research first whether the library can write (work package K-2 via a helper)
- [ ] 21.12. Required package ids carried as a property, not as fs:requires · fs:requires already means capabilities; one unusable id removes all files of the entry; other requirement kinds not carried; no consumer yet (decision needed)
- [ ] 21.12. Screenshot rule built without a consumer and without licence check · https, hash and licence rule is built; no consumer yet and no SPDX check of the licence text (started)
- [ ] 21.12. Skipped components and reader warnings cannot be reported · the exchange trait has no channel for skipped components, artifacts or library warnings; they are dropped; decide before the store uses them (contract frozen) (decision needed)
- [ ] 21.12. Titles and summaries only in the untranslated text · descriptions exist only as English and German; consumers must ask with wanted languages ending in English, else the text is empty (decision needed)
- [ ] 21.12. Version 26.11_6 of the server cannot be held by the contract version type · the server's version becomes 0.0.0 without artifacts, so a server cannot be installed through the offer until decided (decision needed)
- [ ] 21.12. The `fs:fields` / `fs:uses` value syntax (one key per kind or module) is written in the catalog standard notes once the generator emits it in the public catalog

## Cards from the old central list (audit 23.12.2026; triage by the owner)

### Scaffold and blueprint (2)
- [ ] Add the `appstream` VersionOrder object in fs-catalog-appstream; keep the file order, since AppStream's `as_vercmp` differs from the rpm rule.

## Kernel wave (25.12.2026)

- [ ] Standing check: does this crate still mix concerns, should it split or merge? Measured on the kernel-wave head: src 861 lines in 13 files (largest collection.rs 130, artifact.rs 97, declared.rs 91, requires.rs 86), tests 755 lines in 7 files (largest several.rs 181). One concern: read the AppStream collection into the software catalog's `Exchange` (claims, offer, releases, artifacts, requirements, declared parts, screenshots, texts). Dependents: fs-module-catalog (fs-catalog-service, normal dependency); fs-module-packages dropped its dev dependency on the kernel-wave head (its catalog_link fake builds the offer directly). Verdict now: keep as one crate, no split, no merge; the later SignedDirectory reader (paper catalog-format-directory) is a separate concern and gets its own crate or module, not this one.
- [ ] Lock not regenerated: the head raises the minimums but keeps the 0.5.0 `Cargo.lock`; the builds ran against the local patch table. The release step makes the lock from the registry once catalogs 0.10.0, signing 0.9.0 and fs-kernel-os 0.10.0 are indexed.
