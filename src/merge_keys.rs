// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use std::sync::LazyLock;

use thiserror::Error;
use yaml_rust::yaml::{Array, Hash};
use yaml_rust::Yaml;

/// Errors which may occur when performing the YAML merge key process.
///
/// This enum is `non_exhaustive`, but cannot be marked as such until it is stable. In the
/// meantime, there is a hidden variant.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum MergeKeyError {
    /// A non-hash value was given as a value to merge into a hash.
    ///
    /// This happens with a document such as:
    ///
    /// ```yaml
    /// -
    ///   <<: 4
    ///   x: 1
    /// ```
    #[error("only mappings and arrays of mappings may be merged")]
    InvalidMergeValue,
    // XXX: If adding a new error case, update the test suite to expect the only error case.
}

/// The name of the key to use for merge data.
static MERGE_KEY: LazyLock<Yaml> = LazyLock::new(|| Yaml::String("<<".into()));

/// Merge two hashes together.
fn merge_hashes(mut hash: Hash, rhs: Hash) -> Hash {
    rhs.into_iter().for_each(|(key, value)| {
        hash.entry(key).or_insert(value);
    });
    hash
}

/// Merge values together.
#[expect(clippy::single_call_fn, reason = "isolating logic")]
fn merge_values(hash: Hash, value: Yaml) -> Result<Hash, MergeKeyError> {
    let merge_values = match value {
        Yaml::Array(arr) => {
            let init: Result<Hash, _> = Ok(Hash::new());

            arr.into_iter().fold(init, |res_hash, item| {
                // Merge in the next item.
                let prev_hash = res_hash?;
                if let Yaml::Hash(next_hash) = item {
                    Ok(merge_hashes(prev_hash, next_hash))
                } else {
                    // Non-hash values at this level are not allowed.
                    Err(MergeKeyError::InvalidMergeValue)
                }
            })?
        },
        Yaml::Hash(merge_hash) => merge_hash,
        Yaml::Real(_)
        | Yaml::Integer(_)
        | Yaml::String(_)
        | Yaml::Boolean(_)
        | Yaml::Alias(_)
        | Yaml::Null
        | Yaml::BadValue => return Err(MergeKeyError::InvalidMergeValue),
    };

    Ok(merge_hashes(hash, merge_values))
}

/// Recurse into a hash and handle items with merge keys in them.
#[expect(clippy::single_call_fn, reason = "isolating logic")]
fn merge_hash(hash: Hash) -> Result<Yaml, MergeKeyError> {
    let mut merged_hash = hash
        .into_iter()
        // First handle any merge keys in the key or value...
        .map(|(key, value)| {
            let merged_key = merge_keys(key)?;
            merge_keys(value).map(|merged_value| (merged_key, merged_value))
        })
        .collect::<Result<Hash, _>>()?;

    if let Some(merge_value) = merged_hash.remove(&MERGE_KEY) {
        merge_values(merged_hash, merge_value).map(Yaml::Hash)
    } else {
        Ok(Yaml::Hash(merged_hash))
    }
}

/// Recurse into an array and handle items with merge keys in them.
#[expect(clippy::single_call_fn, reason = "isolating logic")]
fn merge_array(arr: Array) -> Result<Yaml, MergeKeyError> {
    arr.into_iter()
        .map(merge_keys)
        .collect::<Result<Array, _>>()
        .map(Yaml::Array)
}

/// Handle merge keys in a YAML document.
///
/// # Errors
///
/// If a merge key contains a value of an invalid type, an error is returned.
#[inline]
pub fn merge_keys(doc: Yaml) -> Result<Yaml, MergeKeyError> {
    match doc {
        Yaml::Hash(hash) => merge_hash(hash),
        Yaml::Array(arr) => merge_array(arr),
        Yaml::Real(_)
        | Yaml::Integer(_)
        | Yaml::String(_)
        | Yaml::Boolean(_)
        | Yaml::Alias(_)
        | Yaml::Null
        | Yaml::BadValue => Ok(doc),
    }
}
