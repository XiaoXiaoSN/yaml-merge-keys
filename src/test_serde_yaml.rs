// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

#![expect(deprecated, reason = "testing deprecated code")]
#![allow(clippy::panic, reason = "test code")]
#![allow(clippy::redundant_test_prefix, reason = "preferred style")]
#![allow(
    clippy::tests_outside_test_module,
    reason = "https://github.com/rust-lang/rust-clippy/issues/16476"
)]
#![allow(clippy::unwrap_used, reason = "test code")]

use serde_yaml::Value;

use crate::merge_keys_serde as merge_keys;

use crate::merge_keys_serde_yaml::{TAGGED_YAML_SMUGGLE_TAG_KEY, TAGGED_YAML_SMUGGLE_VALUE_KEY};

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

fn yaml_tagged_value(tag: &'static str, value: Yaml) -> Yaml {
    use serde_yaml::value::{Tag, TaggedValue};
    Yaml::Tagged(Box::new(TaggedValue {
        tag: Tag::new(tag),
        value,
    }))
}

include!("test_tagged_template.rs.in");

#[test]
fn test_float_constants() {
    let nan = serde_yaml::from_str(".nan").unwrap();
    let inf = serde_yaml::from_str(".inf").unwrap();
    let neg_inf = serde_yaml::from_str("-.inf").unwrap();

    assert_yaml_idempotent(&nan);
    assert_yaml_idempotent(&inf);
    assert_yaml_idempotent(&neg_inf);
}
