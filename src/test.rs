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

fn yaml_boolean(b: bool) -> Yaml {
    Yaml::Boolean(b)
}

fn yaml_string(s: &'static str) -> Yaml {
    Yaml::String(s.into())
}

fn yaml_integer(i: i64) -> Yaml {
    Yaml::Integer(i)
}

fn yaml_real(rs: &'static str, _: f64) -> Yaml {
    Yaml::Real(rs.into())
}

fn yaml_array(ts: Vec<Yaml>) -> Yaml {
    Yaml::Array(ts)
}

fn yaml_hash(ts: impl Iterator<Item = (Yaml, Yaml)>) -> Yaml {
    Yaml::Hash(ts.collect())
}

include!("test_template.rs.in");
