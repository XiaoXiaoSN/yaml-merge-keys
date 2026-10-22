// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

#![allow(clippy::panic, reason = "test code")]
#![allow(clippy::redundant_test_prefix, reason = "preferred style")]
#![allow(clippy::unwrap_used, reason = "test code")]

use yaml_rust::Yaml;

use crate::merge_keys;

fn yaml_null() -> Yaml {
    Yaml::Null
}

fn yaml_boolean(yaml_bool: bool) -> Yaml {
    Yaml::Boolean(yaml_bool)
}

fn yaml_string(yaml_str: &'static str) -> Yaml {
    Yaml::String(yaml_str.into())
}

fn yaml_integer(yaml_int: i64) -> Yaml {
    Yaml::Integer(yaml_int)
}

fn yaml_real(yaml_real_str: &'static str, _: f64) -> Yaml {
    Yaml::Real(yaml_real_str.into())
}

fn yaml_array(yaml_arr: Vec<Yaml>) -> Yaml {
    Yaml::Array(yaml_arr)
}

fn yaml_hash(yaml_hash: impl Iterator<Item = (Yaml, Yaml)>) -> Yaml {
    Yaml::Hash(yaml_hash.collect())
}

include!("test_template.rs.in");
