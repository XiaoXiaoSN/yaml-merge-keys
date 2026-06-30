// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

#![allow(clippy::panic, reason = "test code")]
#![allow(clippy::redundant_test_prefix, reason = "preferred style")]
#![allow(clippy::unwrap_used, reason = "test code")]

use saphyr::Scalar;

use crate::merge_keys_saphyr as merge_keys;

// Test template interface.
type Yaml = saphyr::Yaml<'static>;

fn yaml_null() -> Yaml {
    Yaml::Value(Scalar::Null)
}

fn yaml_boolean(b: bool) -> Yaml {
    Yaml::Value(Scalar::Boolean(b))
}

fn yaml_string(s: &'static str) -> Yaml {
    Yaml::Value(Scalar::String(s.into()))
}

fn yaml_integer(i: i64) -> Yaml {
    Yaml::Value(Scalar::Integer(i))
}

fn yaml_real(_: &'static str, r: f64) -> Yaml {
    Yaml::Value(Scalar::FloatingPoint(r.into()))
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
    let nan = yaml_real(".nan", f64::NAN);
    let inf = yaml_real(".inf", f64::INFINITY);
    let neg_inf = yaml_real("-.inf", f64::NEG_INFINITY);

    assert_yaml_idempotent(&nan);
    assert_yaml_idempotent(&inf);
    assert_yaml_idempotent(&neg_inf);
}
