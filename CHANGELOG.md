# Changelog

Version = tag (number scheme 0.N.x: appending = x, a break = N). No tag is set by the work branch.

## 0.1.0

### English

- First version: `AppStreamCollection`, the `Exchange` object `appstream-collection` of the kind `software`. Reads an AppStream collection (through `fs-lib-appstream` 0.1) into `Offer`s; does not write. `read` takes the `Vouched`, refuses other bytes and names what it left out; a version is carried as written (`26.11_6`). `claims` reads serial and expiry from the root start tag only, with a size limit.
- Written with the help of Claude (Anthropic).

### Deutsch

- Erste Fassung: `AppStreamCollection`, das `Exchange`-Objekt `appstream-collection` der Art `software`. Liest eine AppStream-Sammlung (über `fs-lib-appstream` 0.1) in `Offer`s; schreibt nicht. `read` verlangt das `Vouched`, weist andere Bytes ab und nennt, was ausgelassen wurde; eine Version wird so getragen, wie sie geschrieben steht (`26.11_6`). `claims` liest Seriennummer und Ablauf nur aus dem Wurzel-Starttag, mit Größengrenze.
- Geschrieben mit Hilfe von Claude (Anthropic).
