// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use std::sync::LazyLock;

use saphyr::{Mapping, Scalar, Sequence, Yaml};
use thiserror::Error;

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
static MERGE_KEY: LazyLock<Yaml> = LazyLock::new(|| Yaml::Value(Scalar::String("<<".into())));

/// Merge two hashes together.
fn merge_hashes<'hash>(mut hash: Mapping<'hash>, rhs: Mapping<'hash>) -> Mapping<'hash> {
    rhs.into_iter().for_each(|(key, value)| {
        hash.entry(key).or_insert(value);
    });
    hash
}

/// Merge values together.
#[expect(clippy::single_call_fn, reason = "isolating logic")]
fn merge_values<'hash>(
    hash: Mapping<'hash>,
    value: Yaml<'hash>,
) -> Result<Mapping<'hash>, MergeKeyError> {
    let merge_values = match value {
        Yaml::Sequence(arr) => {
            let init: Result<Mapping, _> = Ok(Mapping::new());

            arr.into_iter().fold(init, |res_hash, item| {
                // Merge in the next item.
                let prev_hash = res_hash?;
                if let Yaml::Mapping(next_hash) = item {
                    Ok(merge_hashes(prev_hash, next_hash))
                } else {
                    // Non-hash values at this level are not allowed.
                    Err(MergeKeyError::InvalidMergeValue)
                }
            })?
        },
        Yaml::Mapping(merge_hash) => merge_hash,
        Yaml::Representation(..)
        | Yaml::Value(_)
        | Yaml::Tagged(..)
        | Yaml::Alias(_)
        | Yaml::BadValue => return Err(MergeKeyError::InvalidMergeValue),
    };

    Ok(merge_hashes(hash, merge_values))
}

/// Recurse into a hash and handle items with merge keys in them.
#[expect(clippy::single_call_fn, reason = "isolating logic")]
fn merge_hash(hash: Mapping) -> Result<Yaml, MergeKeyError> {
    let mut merged_hash = hash
        .into_iter()
        // First handle any merge keys in the key or value...
        .map(|(key, value)| {
            let merged_key = merge_keys_saphyr(key)?;
            merge_keys_saphyr(value).map(|merged_value| (merged_key, merged_value))
        })
        .collect::<Result<Mapping, _>>()?;

    if let Some(merge_value) = merged_hash.remove(&MERGE_KEY) {
        merge_values(merged_hash, merge_value).map(Yaml::Mapping)
    } else {
        Ok(Yaml::Mapping(merged_hash))
    }
}

/// Recurse into an array and handle items with merge keys in them.
#[expect(clippy::single_call_fn, reason = "isolating logic")]
fn merge_array(arr: Sequence) -> Result<Yaml, MergeKeyError> {
    arr.into_iter()
        .map(merge_keys_saphyr)
        .collect::<Result<Sequence, _>>()
        .map(Yaml::Sequence)
}

/// Handle merge keys in a YAML document.
///
/// # Errors
///
/// If a merge key contains a value of an invalid type, an error is returned.
#[inline]
pub fn merge_keys_saphyr(doc: Yaml) -> Result<Yaml, MergeKeyError> {
    match doc {
        Yaml::Mapping(hash) => merge_hash(hash),
        Yaml::Sequence(arr) => merge_array(arr),
        Yaml::Representation(..)
        | Yaml::Value(_)
        | Yaml::Tagged(..)
        | Yaml::Alias(_)
        | Yaml::BadValue => Ok(doc),
    }
}
