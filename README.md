# Yaml merge keys

This crate implements support for the [Merge Key Language-Independent Type for
YAML][] draft specification for YAML documents from the `yaml-rust`,
`saphyr` and `yaml_serde` crates. Enable the matching feature for each optional
backend. The legacy `serde_yaml` feature is deprecated.

With the `yaml_serde` feature, use `merge_keys_yaml_serde` to resolve nested
merge sources before merging them into their parent.

```rust
use yaml_merge_keys::{merge_keys_yaml_serde, yaml_serde};

let doc = yaml_serde::from_str("base: &base {x: 1}\nitem: {<<: *base}").unwrap();
let merged = merge_keys_yaml_serde(doc).unwrap();
assert_eq!(merged["item"]["x"], 1);
```

When a mapping in a YAML document contains a `<<` key, its value should be
either a mapping or a sequence of mappings. For each mapping, it is merged
into the parent mapping where the parent mapping wins conflicts (so that it
may override keys from the merge set).

[Merge Key Language-Independent Type for YAML]: http://yaml.org/type/merge.html
