// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use yaml_serde::{Mapping, Value};

use crate::MergeKeyError;

/// Resolve merge keys in a `yaml_serde` document, including nested merge sources.
/// Explicit keys take precedence, followed by sources in sequence order.
///
/// # Errors
///
/// Returns [`MergeKeyError::InvalidMergeValue`] for anything other than a mapping
/// or a sequence of mappings under a merge key.
#[inline]
pub fn merge_keys_yaml_serde(doc: Value) -> Result<Value, MergeKeyError> {
    match doc {
        Value::Mapping(map) => {
            // Resolve aliases containing their own merge keys before inserting their entries.
            let mut result = Mapping::with_capacity(map.len());
            for (key, value) in map {
                result.insert(merge_keys_yaml_serde(key)?, merge_keys_yaml_serde(value)?);
            }
            match result.shift_remove("<<") {
                Some(Value::Sequence(sources)) => {
                    for source in sources {
                        merge_source(&mut result, source)?;
                    }
                },
                Some(source) => merge_source(&mut result, source)?,
                None => {},
            }
            Ok(Value::Mapping(result))
        },
        Value::Sequence(items) => {
            items
                .into_iter()
                .map(merge_keys_yaml_serde)
                .collect::<Result<_, _>>()
                .map(Value::Sequence)
        },
        Value::Tagged(mut tagged) => {
            tagged.value = merge_keys_yaml_serde(tagged.value)?;
            Ok(Value::Tagged(tagged))
        },
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Ok(doc),
    }
}

/// Fill missing keys from a single merge source.
fn merge_source(target: &mut Mapping, source: Value) -> Result<(), MergeKeyError> {
    let Value::Mapping(map) = source else {
        return Err(MergeKeyError::InvalidMergeValue);
    };
    for (key, value) in map {
        target.entry(key).or_insert(value);
    }
    Ok(())
}
