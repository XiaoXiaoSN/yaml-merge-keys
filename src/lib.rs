// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! YAML Merge Keys.
//!
//! The YAML Merge Key extension is not supported by the core YAML crate, but can be implemented
//! after parsing. This crate transforms a parsed YAML document and merges dictionaries together.
//!
//! # Usage
//!
//! This crate provides a function which implements the [YAML Merge Key extension]. Given a YAML
//! document from `yaml-rust` (or `saphyr` with the `saphyr` feature, `serde_yaml` with the
//! `serde_yaml` feature, or `yaml_serde` with the `yaml_serde` feature), it will return a YAML document
//! with the merge keys removed and merged into their owning dictionaries.
//!
//! ```rust
//! # extern crate yaml_rust;
//! # extern crate yaml_merge_keys;
//! # #[cfg(feature = "serde_yaml")]
//! # extern crate serde_yaml;
//! # #[cfg(feature = "yaml_serde")]
//! # extern crate yaml_serde;
//! # #[cfg(feature = "saphyr")]
//! # extern crate saphyr;
//! use yaml_rust::YamlLoader;
//! use yaml_merge_keys::merge_keys;
//!
//! // YAML document contents.
//! let raw = "\
//! ref: &ref
//!     merged_key: merged
//!     added_key: merged
//! dict:
//!     <<: *ref
//!     top_key: given
//!     merged_key: given
//! ";
//! let merged = "\
//! ref:
//!     merged_key: merged
//!     added_key: merged
//! dict:
//!     top_key: given
//!     merged_key: given
//!     added_key: merged
//! ";
//!
//! // Parse the YAML documents.
//! let raw_yaml = YamlLoader::load_from_str(raw).unwrap().remove(0);
//! let merged_yaml = YamlLoader::load_from_str(merged).unwrap().remove(0);
//!
//! // Merge the keys.
//! let merged_keys = merge_keys(raw_yaml).unwrap();
//!
//! // The keys have been merged.
//! assert_eq!(merged_keys, merged_yaml);
//!
//! // Using `saphyr` is also supported with the feature.
//! #[cfg(feature = "saphyr")]
//! {
//!     use yaml_merge_keys::merge_keys_saphyr;
//!     use saphyr::LoadableYamlNode;
//!
//!     let raw_yaml = saphyr::Yaml::load_from_str(raw).unwrap().pop().unwrap();
//!     let merged_yaml: saphyr::Yaml = saphyr::Yaml::load_from_str(merged).unwrap().pop().unwrap();
//!
//!     let merged_keys = merge_keys_saphyr(raw_yaml).unwrap();
//!
//!     assert_eq!(merged_keys, merged_yaml);
//! }
//!
//! // Using `serde_yaml` is also supported with the feature.
//! #[cfg(feature = "serde_yaml")]
//! #[expect(deprecated)]
//! {
//!     use yaml_merge_keys::merge_keys_serde;
//!
//!     let raw_yaml = serde_yaml::from_str(raw).unwrap();
//!     let merged_yaml: serde_yaml::Value = serde_yaml::from_str(merged).unwrap();
//!
//!     let merged_keys = merge_keys_serde(raw_yaml).unwrap();
//!
//!     assert_eq!(merged_keys, merged_yaml);
//! }
//!
//! // Using `yaml_serde` is also supported with the feature.
//! #[cfg(feature = "yaml_serde")]
//! {
//!     use yaml_merge_keys::merge_keys_yaml_serde;
//!
//!     let raw_yaml = yaml_serde::from_str(raw).unwrap();
//!     let merged_yaml: yaml_serde::Value = yaml_serde::from_str(merged).unwrap();
//!
//!     let merged_keys = merge_keys_yaml_serde(raw_yaml).unwrap();
//!
//!     assert_eq!(merged_keys, merged_yaml);
//! }
//! ```
//!
//! [YAML Merge Key extension]: http://yaml.org/type/merge.html
//!
//! # Example
//!
//! ```yaml
//! ---
//! - &CENTER { x: 1, y: 2 }
//! - &LEFT { x: 0, y: 2 }
//! - &BIG { r: 10 }
//! - &SMALL { r: 1 }
//!
//! # All the following maps are equal:
//!
//! - # Explicit keys
//!   x: 1
//!   y: 2
//!   r: 10
//!   label: center/big
//!
//! - # Merge one map
//!   << : *CENTER
//!   r: 10
//!   label: center/big
//!
//! - # Merge multiple maps
//!   << : [ *CENTER, *BIG ]
//!   label: center/big
//!
//! - # Override
//!   << : [ *BIG, *LEFT, *SMALL ]
//!   x: 1
//!   label: center/big
//! ```

#![deny(missing_docs)]

mod merge_keys;
#[cfg(feature = "saphyr")]
mod merge_keys_saphyr;
#[cfg(feature = "serde_yaml")]
#[deprecated(since = "0.9.1", note = "serde_yaml is unmaintained")]
mod merge_keys_serde_yaml;
#[cfg(feature = "yaml_serde")]
mod merge_keys_yaml_serde;

pub use merge_keys::merge_keys;
pub use merge_keys::MergeKeyError;

#[cfg(feature = "saphyr")]
pub use merge_keys_saphyr::merge_keys_saphyr;
#[cfg(feature = "saphyr")]
pub use saphyr;

#[cfg(feature = "serde_yaml")]
#[deprecated(since = "0.9.1", note = "serde_yaml is unmaintained")]
#[expect(deprecated, reason = "the deprecated symbol itself")]
pub use merge_keys_serde_yaml::merge_keys_serde;
#[cfg(feature = "serde_yaml")]
#[deprecated(since = "0.9.1", note = "serde_yaml is unmaintained")]
pub use serde_yaml;

#[cfg(feature = "yaml_serde")]
pub use merge_keys_yaml_serde::merge_keys_yaml_serde;
#[cfg(feature = "yaml_serde")]
pub use yaml_serde;

#[cfg(test)]
mod test;
#[cfg(all(test, feature = "saphyr"))]
mod test_saphyr;
#[cfg(all(test, feature = "serde_yaml"))]
mod test_serde_yaml;
#[cfg(all(test, feature = "yaml_serde"))]
mod test_yaml_serde;
