// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use serde_yml::Value;

use crate::merge_keys_serde_yml as merge_keys;

use crate::merge_keys_serde_yml::{TAGGED_YAML_SMUGGLE_TAG_KEY, TAGGED_YAML_SMUGGLE_VALUE_KEY};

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

#[test]
fn test_float_constants() {
    let nan = serde_yml::from_str(".nan").unwrap();
    let inf = serde_yml::from_str(".inf").unwrap();
    let neg_inf = serde_yml::from_str("-.inf").unwrap();

    assert_yaml_idempotent(nan);
    assert_yaml_idempotent(inf);
    assert_yaml_idempotent(neg_inf);
}

macro_rules! yaml_tagged {
    [ $tag:expr => $value:expr $(,)? ] => {
        Value::Tagged(Box::new(serde_yml::value::TaggedValue {
            tag: serde_yml::value::Tag::new($tag),
            value: $value,
        }))
    };
}

#[test]
fn test_tagged_value() {
    let tagged = yaml_tagged!("Date" => Value::String("2022-01-01".into()));

    assert_yaml_idempotent(tagged);
}

#[test]
fn test_tagged_value_imposter() {
    let fake = yaml_hash![
        (
            Value::String(TAGGED_YAML_SMUGGLE_TAG_KEY.into()),
            Value::String("tag".into()),
        ),
        (
            Value::String(TAGGED_YAML_SMUGGLE_VALUE_KEY.into()),
            Value::Null,
        ),
    ];
    let fake_false_positive = yaml_tagged!("tag" => Value::Null);
    let wrong_count_just_tag = yaml_hash![(
        Value::String(TAGGED_YAML_SMUGGLE_TAG_KEY.into()),
        Value::String("tag".into()),
    ),];
    let wrong_count_just_value = yaml_hash![(
        Value::String(TAGGED_YAML_SMUGGLE_VALUE_KEY.into()),
        Value::Null,
    ),];
    let wrong_count_more = yaml_hash![
        (
            Value::String(TAGGED_YAML_SMUGGLE_TAG_KEY.into()),
            Value::String("tag".into()),
        ),
        (
            Value::String(TAGGED_YAML_SMUGGLE_VALUE_KEY.into()),
            Value::Null,
        ),
        (Value::String("other".into()), Value::Null),
    ];
    let wrong_tag_type = yaml_hash![
        (
            Value::String(TAGGED_YAML_SMUGGLE_TAG_KEY.into()),
            Value::Null,
        ),
        (
            Value::String(TAGGED_YAML_SMUGGLE_VALUE_KEY.into()),
            Value::Null,
        ),
    ];

    assert_eq!(merge_keys_serde_yml(fake).unwrap(), fake_false_positive);
    assert_yaml_idempotent(wrong_count_just_tag);
    assert_yaml_idempotent(wrong_count_just_value);
    assert_yaml_idempotent(wrong_count_more);
    assert_yaml_idempotent(wrong_tag_type);
}

#[test]
fn test_merge_tagged_value() {
    let hash = Value::Sequence(vec![yaml_hash![
        (
            merge_key(),
            yaml_hash![(
                Value::Number(15.into()),
                yaml_tagged!("Tag" => Value::String("s".into())),
            )],
        ),
        (Value::Number(10.into()), Value::Null),
        (Value::Number(100.into()), Value::String("string".into())),
    ]]);
    let expected = Value::Sequence(vec![yaml_hash![
        (Value::Number(10.into()), Value::Null),
        (Value::Number(100.into()), Value::String("string".into())),
        (
            Value::Number(15.into()),
            yaml_tagged!("Tag" => Value::String("s".into())),
        ),
    ]]);

    assert_eq!(merge_keys_serde_yml(hash).unwrap(), expected);
}
