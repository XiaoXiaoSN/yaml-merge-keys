// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

#![allow(clippy::panic, reason = "test code")]
#![allow(clippy::redundant_test_prefix, reason = "preferred style")]
#![allow(
    clippy::tests_outside_test_module,
    reason = "https://github.com/rust-lang/rust-clippy/issues/16476"
)]
#![allow(clippy::unwrap_used, reason = "test code")]

use yaml_serde::Value;

use crate::merge_keys_yaml_serde as merge_keys;

// Test template interface.
type Yaml = Value;

const fn yaml_null() -> Yaml {
    Yaml::Null
}

const fn yaml_boolean(yaml_bool: bool) -> Yaml {
    Yaml::Bool(yaml_bool)
}

fn yaml_string(yaml_str: &'static str) -> Yaml {
    Yaml::String(yaml_str.into())
}

fn yaml_integer(yaml_int: i64) -> Yaml {
    Yaml::Number(yaml_int.into())
}

fn yaml_real(_: &'static str, yaml_real: f64) -> Yaml {
    Yaml::Number(yaml_real.into())
}

const fn yaml_array(yaml_arr: Vec<Yaml>) -> Yaml {
    Yaml::Sequence(yaml_arr)
}

fn yaml_hash(yaml_hash: impl Iterator<Item = (Yaml, Yaml)>) -> Yaml {
    Yaml::Mapping(yaml_hash.collect())
}

include!("test_template.rs.in");

#[test]
fn test_nested_merge_sources() {
    let doc = yaml_serde::from_str(
        "base: &base {x: 1, y: 2}
mid: &mid {<<: *base, y: 3}
item: {before: 0, <<: [*mid, {x: 9, z: 4}], after: 5}",
    )
    .unwrap();
    let merged = merge_keys(doc).unwrap();
    let item = merged.get("item").unwrap();
    let expected: Value = yaml_serde::from_str("{before: 0, after: 5, y: 3, x: 1, z: 4}").unwrap();
    assert_eq!(item, &expected);
    assert!(
        item.as_mapping()
            .unwrap()
            .keys()
            .eq(expected.as_mapping().unwrap().keys())
    );
}

#[test]
fn test_tagged_mapping() {
    let doc = yaml_serde::from_str("!config {<<: {id: 18446744073709551615}}").unwrap();
    let expected: Value = yaml_serde::from_str("!config {id: 18446744073709551615}").unwrap();
    assert_eq!(merge_keys(doc).unwrap(), expected);
}
