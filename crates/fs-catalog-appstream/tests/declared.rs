//! What a component declares (`fs:fields.<KindName>`, `fs:uses.<module>`) reaches `Offer::declared`; a bad item drops the whole part.

mod common;

use common::{offers, read};
use fs_catalog_appstream::AppStreamCollection;
use fs_kernel_catalogs::Reading;
use fs_kernel_types::{BasicType, CheckedName, ProviderName};

fn reading(custom: &str) -> Reading {
    let xml = format!(
        "<components fs-serial=\"1\"><component><id>a</id><name>A</name><custom>{custom}</custom></component></components>"
    );
    read(&AppStreamCollection::new(), xml.as_bytes()).unwrap()
}

fn value(key: &str, text: &str) -> String {
    format!("<value key=\"{key}\">{text}</value>")
}

#[test]
fn a_secret_field_and_a_use_of_the_vault_are_carried() {
    let custom = value("fs:fields.Mail", "address:text,password:secret")
        + &value("fs:uses.vault", "Mail,Matrix");
    let reading = reading(&custom);
    let declared = &offers(&reading.entries)[0].declared;
    let secrets = declared.fields_with(BasicType::Secret);
    assert_eq!(secrets.len(), 1);
    assert_eq!(secrets[0].0.as_str(), "Mail");
    assert_eq!(secrets[0].1.name, "password");
    let vault = ProviderName::parse("vault").unwrap();
    let kinds: Vec<&str> = declared
        .kinds_used_of(&vault)
        .iter()
        .map(|k| k.as_str())
        .collect();
    assert_eq!(kinds, ["Mail", "Matrix"]);
}

#[test]
fn a_component_that_says_nothing_declares_nothing() {
    let reading = reading("");
    let declared = &offers(&reading.entries)[0].declared;
    assert_eq!(declared.fields_with(BasicType::Secret).len(), 0);
    assert_eq!(declared.kinds.len() + declared.uses.len(), 0);
}

#[test]
fn one_bad_item_drops_the_whole_declared_part_and_is_reported() {
    let custom = value("fs:fields.Mail", "address:text,password:nonsense");
    let reading = reading(&custom);
    let declared = &offers(&reading.entries)[0].declared;
    assert_eq!(declared.kinds.len(), 0, "no half list");
    assert!(
        reading
            .skipped
            .iter()
            .any(|s| s.reason.contains("fs:fields"))
    );
}

#[test]
fn a_repeated_key_or_a_bad_field_name_drops_the_whole_part() {
    let twice =
        value("fs:fields.Mail", "address:text") + &value("fs:fields.Mail", "password:secret");
    let first = reading(&twice);
    assert_eq!(offers(&first.entries)[0].declared.kinds.len(), 0);
    let bad_name = value("fs:fields.Mail", "Bad-Name:secret");
    let second = reading(&bad_name);
    assert_eq!(offers(&second.entries)[0].declared.kinds.len(), 0);
}
