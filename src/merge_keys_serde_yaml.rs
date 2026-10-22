// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use serde_yaml::value::{Tag, TaggedValue};
use serde_yaml::Value;
use yaml_rust::yaml::Hash;
use yaml_rust::Yaml;

use crate::merge_keys;
use crate::MergeKeyError;

struct YamlWrap(Yaml);

impl YamlWrap {
    fn into_yaml(self) -> Yaml {
        self.into()
    }
}

impl From<YamlWrap> for Yaml {
    #[inline]
    fn from(yaml: YamlWrap) -> Self {
        yaml.0
    }
}

impl From<Yaml> for YamlWrap {
    fn from(yaml: Yaml) -> Self {
        Self(yaml)
    }
}

pub const TAGGED_YAML_SMUGGLE_TAG_KEY: &str = "70235535-46bb-46f9-b535-31596b77733f";
pub const TAGGED_YAML_SMUGGLE_VALUE_KEY: &str = "b5282e53-aaaf-4f67-a0b5-d5bb3bd0d4d2";

impl From<Value> for YamlWrap {
    fn from(yaml: Value) -> Self {
        Self(match yaml {
            Value::Number(yaml_num) => {
                yaml_num
                    .as_i64()
                    .map_or_else(|| Yaml::Real(yaml_num.to_string()), Yaml::Integer)
            },
            Value::String(yaml_str) => Yaml::String(yaml_str),
            Value::Bool(yaml_bool) => Yaml::Boolean(yaml_bool),
            Value::Sequence(seq) => {
                Yaml::Array(
                    seq.into_iter()
                        .map(Into::into)
                        .map(Self::into_yaml)
                        .collect(),
                )
            },
            Value::Mapping(map) => {
                Yaml::Hash(
                    map.into_iter()
                        .map(|(key, value)| {
                            (Self::into_yaml(key.into()), Self::into_yaml(value.into()))
                        })
                        .collect(),
                )
            },
            Value::Tagged(tagged) => {
                Yaml::Hash(
                    [
                        (
                            Yaml::String(TAGGED_YAML_SMUGGLE_TAG_KEY.into()),
                            Yaml::String(format!("{}", tagged.tag)),
                        ),
                        (
                            Yaml::String(TAGGED_YAML_SMUGGLE_VALUE_KEY.into()),
                            Self::from(tagged.value).into(),
                        ),
                    ]
                    .into_iter()
                    .collect(),
                )
            },
            Value::Null => Yaml::Null,
        })
    }
}

#[expect(clippy::expect_used, reason = "internal logic guarantees")]
#[expect(clippy::single_call_fn, reason = "isolating logic")]
#[expect(clippy::unreachable, reason = "internal logic guarantees")]
fn as_smuggled_tagged_value(mut hash: Hash) -> Result<(Tag, Value), Hash> {
    let value_key = Yaml::String(TAGGED_YAML_SMUGGLE_VALUE_KEY.into());
    let tag_key = Yaml::String(TAGGED_YAML_SMUGGLE_TAG_KEY.into());

    if hash.len() == 2
        && hash.contains_key(&value_key)
        && matches!(hash.get(&tag_key), Some(Yaml::String(_)))
    {
        let Yaml::String(tag) = hash
            .remove(&tag_key)
            .expect("tag was checked in the condition")
        else {
            unreachable!("tag value type was checked in the condition")
        };
        let value = hash
            .remove(&value_key)
            .expect("value was checked in the condition");

        Ok((Tag::new(tag), YamlWrap(value).into()))
    } else {
        Err(hash)
    }
}

impl From<YamlWrap> for Value {
    #[inline]
    #[expect(clippy::unreachable, reason = "internal logic guarantees")]
    fn from(yaml: YamlWrap) -> Self {
        match yaml.0 {
            Yaml::Real(yaml_real) => {
                serde_yaml::from_str(&yaml_real)
                    .map_or_else(|_| Self::String(yaml_real), Self::Number)
            },
            Yaml::Integer(yaml_int) => Self::Number(yaml_int.into()),
            Yaml::String(yaml_str) => Self::String(yaml_str),
            Yaml::Boolean(yaml_bool) => Self::Bool(yaml_bool),
            Yaml::Array(array) => {
                Self::Sequence(
                    array
                        .into_iter()
                        .map(|item| {
                            let wrap: YamlWrap = item.into();
                            wrap.into()
                        })
                        .collect(),
                )
            },
            Yaml::Hash(hash) => {
                match as_smuggled_tagged_value(hash) {
                    Ok((tag, value)) => {
                        Self::Tagged(Box::new(TaggedValue {
                            tag,
                            value,
                        }))
                    },
                    Err(orig_hash) => {
                        Self::Mapping(
                            orig_hash
                                .into_iter()
                                .map(|(key, value)| {
                                    let wrap_key: YamlWrap = key.into();
                                    let wrap_value: YamlWrap = value.into();
                                    (wrap_key.into(), wrap_value.into())
                                })
                                .collect(),
                        )
                    },
                }
            },
            Yaml::Alias(_) => unreachable!("alias unsupported"),
            Yaml::Null => Self::Null,
            Yaml::BadValue => unreachable!("bad value"),
        }
    }
}

/// Handle merge keys in a serde YAML document.
///
/// # Errors
///
/// If a merge key contains a value of an invalid type, an error is returned.
#[inline]
pub fn merge_keys_serde(doc: Value) -> Result<Value, MergeKeyError> {
    merge_keys(YamlWrap::into_yaml(doc.into()))
        .map(YamlWrap)
        .map(Into::into)
}
