// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

#![expect(deprecated, reason = "testing deprecated code")]
#![allow(clippy::panic, reason = "test code")]
#![allow(clippy::redundant_test_prefix, reason = "preferred style")]
#![allow(clippy::unwrap_used, reason = "test code")]

use serde_yaml::Value;

use crate::merge_keys_serde as merge_keys;

use crate::merge_keys_serde_yaml::{TAGGED_YAML_SMUGGLE_TAG_KEY, TAGGED_YAML_SMUGGLE_VALUE_KEY};

// Test template interface.
type Yaml = Value;

fn yaml_null() -> Yaml {
    Yaml::Null
}

fn yaml_boolean(b: bool) -> Yaml {
    Yaml::Bool(b)
}

fn yaml_string(s: &'static str) -> Yaml {
    Yaml::String(s.into())
}

fn yaml_integer(i: i64) -> Yaml {
    Yaml::Number(i.into())
}

fn yaml_real(_: &'static str, r: f64) -> Yaml {
    Yaml::Number(r.into())
}

fn yaml_array(ts: Vec<Yaml>) -> Yaml {
    Yaml::Sequence(ts)
}

fn yaml_hash(ts: impl Iterator<Item = (Yaml, Yaml)>) -> Yaml {
    Yaml::Mapping(ts.collect())
}

include!("test_template.rs.in");

fn yaml_tagged_value(tag: &'static str, value: Yaml) -> Yaml {
    Yaml::Tagged(Box::new(serde_yaml::value::TaggedValue {
        tag: serde_yaml::value::Tag::new(tag),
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
