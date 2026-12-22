//! What one component becomes: languages and `pick`, releases, pictures, and what is named as left out.

mod common;

use common::{offers, read};
use fs_catalog_appstream::AppStreamCollection;
use fs_kernel_catalogs::{Entry, Line, Reading};
use fs_kernel_types::{BasicValue, Language, LanguageChain, Used};

fn reading(components: &str) -> Reading {
    let xml = format!("<components fs-serial=\"1\">{components}</components>");
    read(&AppStreamCollection::new(), xml.as_bytes()).unwrap()
}

fn reasons(reading: &Reading) -> Vec<&str> {
    reading.skipped.iter().map(|s| s.reason.as_str()).collect()
}

fn picked(line: &Line, wanted: &[&str]) -> Option<String> {
    let wanted: Vec<Language> = wanted.iter().map(|w| Language::parse(w).unwrap()).collect();
    if wanted.is_empty() {
        return line.untagged().map(BasicValue::canonical);
    }
    // Only a language the person asked for, else the untagged text: a fall back to some other language is no answer here.
    let shown = line.show(&LanguageChain::new(wanted.clone()));
    let answered = match shown.used() {
        Used::Fallback(fallback) => wanted.contains(fallback.used()),
        Used::Missing => false,
        Used::Exact(_) | Used::Untagged => true,
    };
    shown
        .value()
        .filter(|_| answered)
        .map(|text| text.canonical())
}

#[test]
fn every_language_is_kept_and_pick_answers_the_person() {
    let reading = reading(
        r#"<component><id>a</id>
<name>Plain</name><name xml:lang="de">Deutsch</name><name xml:lang="pt">Portugues</name>
<name xml:lang="zh-Hant-TW">Taiwan</name>
<summary xml:lang="de">Nur deutsch</summary>
</component>"#,
    );
    let offer = offers(&reading.entries)[0];
    assert_eq!(offer.title.languages().count(), 4);
    let title = |wanted: &[&str]| picked(&offer.title, wanted).unwrap();
    assert_eq!(title(&["de"]), "Deutsch");
    assert_eq!(title(&["pt-BR"]), "Portugues");
    assert_eq!(title(&["fr", "de"]), "Deutsch");
    assert_eq!(title(&["zh-hant-tw"]), "Taiwan");
    assert_eq!(title(&["fr"]), "Plain");
    assert_eq!(title(&[]), "Plain");
    // No untranslated summary: nothing is made up.
    assert_eq!(picked(&offer.summary, &["fr"]), None);
    assert_eq!(reading.skipped, []);
}

#[test]
fn a_refused_text_is_named_and_the_entry_stays_while_a_title_remains() {
    let long = "x".repeat(5000);
    let reading = reading(&format!(
        r#"<component><id>kept</id><name>Kept</name><name xml:lang="not a tag">No</name>
<summary>{long}</summary></component>
<component><id>untitled</id><name>{long}</name></component>"#
    ));
    assert_eq!(offers(&reading.entries).len(), 1);
    assert!(offers(&reading.entries)[0].summary.is_empty());
    assert_eq!(
        reasons(&reading),
        [
            "title: refused language tag",
            "summary: refused text (TooLong)",
            "title: refused text (TooLong)",
            "no usable title",
        ]
    );
}

#[test]
fn what_is_left_out_is_named_with_its_reason() {
    let reading = reading(
        r#"<component><name>no id</name></component>
<component><id>Not A Name</id></component>
<component><id>twice</id><name>Twice</name><releases>
<release version="1.0" timestamp="1795718494">
<artifacts><artifact><location>https://example.org/a</location></artifact>
<artifact platform="x86_64-linux-gnu"><location>https://example.org/b</location>
<checksum type="sha256">fadef4b08f16a056e2eac74ceae26baa04ed7f197a5dc6b8f52cbeca844d2fe7</checksum>
</artifact></artifacts></release>
<release/></releases>
<custom><value key="fs:requires">one</value><value key="fs:requires">two</value></custom></component>
<component><id>twice</id><name>Again</name></component>"#,
    );
    let offer = offers(&reading.entries)[0];
    assert_eq!(offer.property("fs:requires").as_deref(), Some("one"));
    assert_eq!(offer.releases.len(), 1);
    assert_eq!(offer.releases[0].date, None);
    assert_eq!(
        reasons(&reading),
        [
            "component has no <id>",
            "the id is not a plain package name",
            "release date: a timestamp is not carried",
            "no usable sha256",
            "no download size",
            "a release without a usable version",
            "a repeated custom key, the first value counts: \"fs:requires\"",
            "a second component with this id",
        ]
    );
}

#[test]
fn releases_pictures_provides_and_sizes_are_carried_as_written() {
    let hash = "fadef4b08f16a056e2eac74ceae26baa04ed7f197a5dc6b8f52cbeca844d2fe7";
    let reading = reading(&format!(
        r#"<component><id>soon</id><name>Soon</name></component>
<component><id>full</id><name>Full</name>
<description><p>One</p><p>Two</p></description>
<screenshots><screenshot>
<image type="thumbnail">https://example.org/small.png</image>
<image type="source" fs-sha256="{hash}" fs-license="CC0-1.0">https://example.org/big.png</image>
<caption xml:lang="de">Bild</caption></screenshot></screenshots>
<provides><mediatype>text/plain</mediatype></provides>
<releases><release version="1.0"/><release version="2.0" type="development">
<description><p>New</p></description>
<artifacts><artifact><location>https://example.org/f</location>
<checksum type="sha256">{hash}</checksum>
<size type="download">10</size><size type="installed">30</size></artifact></artifacts>
</release></releases></component>"#
    ));
    let offers = offers(&reading.entries);
    assert_eq!(offers[0].releases, []);
    let full = offers[1];
    // Newest first, although the file lists the older one first.
    let versions: Vec<&str> = full.releases.iter().map(|r| r.version.as_str()).collect();
    assert_eq!(versions, ["2.0", "1.0"]);
    assert!(full.releases[0].development);
    assert!(!full.releases[0].notes.is_empty());
    assert_eq!(full.releases[0].artifacts[0].installed_size, Some(30));
    let description = full.description.untagged().unwrap().canonical();
    assert_eq!(description, "One Two");
    let shot = &full.screenshots[0];
    assert_eq!(shot.url, "https://example.org/big.png");
    assert_eq!(shot.digest.as_ref().unwrap().as_str(), hash);
    assert_eq!(shot.licence.as_deref(), Some("CC0-1.0"));
    assert_eq!(picked(&shot.caption, &["de"]).as_deref(), Some("Bild"));
    assert_eq!(full.provides["mediatype"], ["text/plain"]);
    assert_eq!(reading.skipped, []);
}
