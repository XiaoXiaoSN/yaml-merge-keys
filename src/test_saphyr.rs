// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

#![allow(clippy::panic, reason = "test code")]
#![allow(clippy::redundant_test_prefix, reason = "preferred style")]
#![allow(
    clippy::tests_outside_test_module,
    reason = "https://github.com/rust-lang/rust-clippy/issues/16476"
)]
#![allow(clippy::unwrap_used, reason = "test code")]

use saphyr::Scalar;

use crate::merge_keys_saphyr as merge_keys;

// Test template interface.
type Yaml = saphyr::Yaml<'static>;

const fn yaml_null() -> Yaml {
    Yaml::Value(Scalar::Null)
}

const fn yaml_boolean(yaml_bool: bool) -> Yaml {
    Yaml::Value(Scalar::Boolean(yaml_bool))
}

fn yaml_string(yaml_str: &'static str) -> Yaml {
    Yaml::Value(Scalar::String(yaml_str.into()))
}

const fn yaml_integer(yaml_int: i64) -> Yaml {
    Yaml::Value(Scalar::Integer(yaml_int))
}

fn yaml_real(_: &'static str, yaml_real: f64) -> Yaml {
    Yaml::Value(Scalar::FloatingPoint(yaml_real.into()))
}

const fn yaml_array(yaml_arr: Vec<Yaml>) -> Yaml {
    Yaml::Sequence(yaml_arr)
}

fn yaml_hash(yaml_hash: impl Iterator<Item = (Yaml, Yaml)>) -> Yaml {
    Yaml::Mapping(yaml_hash.collect())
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
