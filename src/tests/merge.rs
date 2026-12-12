use crate::merge::{contains, merge};
use crate::{Json, MergeStrategy, object, pjson};

#[test]
fn test_merge() {
    let target = object();
    let source = object();
    let result = merge(&target, &source, MergeStrategy::Replace);
    assert!(matches!(result, Json::Object(_)));
}

#[test]
fn test_contains() {
    let haystack = object();
    let needle = object();
    assert!(contains(&haystack, &needle));
}

#[test]
fn deep_merge_preserves_missing_fields() {
    let target = pjson!({
        "name": "app",
        "config": {
            "timeout": 30
        }
    });

    let source = pjson!({
        "config": {
            "debug": true
        }
    });

    let expected = pjson!({
        "name": "app",
        "config": {
            "timeout": 30,
            "debug": true
        }
    });

    assert_eq!(merge(&target, &source, MergeStrategy::DeepMerge), expected);
}

#[test]
fn deep_merge_replaces_arrays() {
    let target = pjson!({"tags": ["v1", "v2"]});
    let source = pjson!({"tags": ["v3"]});

    assert_eq!(merge(&target, &source, MergeStrategy::DeepMerge), source);
}

#[test]
fn deep_merge_replaces_root_arrays() {
    let target = pjson!([1, 2, 3]);
    let source = pjson!([4, 5]);

    assert_eq!(merge(&target, &source, MergeStrategy::DeepMerge), source);
}

#[test]
fn deep_merge_replaces_scalar_values() {
    let target = pjson!({"timeout": 30});
    let source = pjson!({"timeout": 60});

    assert_eq!(merge(&target, &source, MergeStrategy::DeepMerge), source);
}

#[test]
fn deep_merge_preserves_explicit_null() {
    let target = pjson!({"name": "app", "timeout": 30});
    let source = pjson!({"timeout": null});
    let expected = pjson!({"name": "app", "timeout": null});

    assert_eq!(merge(&target, &source, MergeStrategy::DeepMerge), expected);
}

#[test]
fn deep_merge_adds_explicit_null() {
    let target = object();
    let source = pjson!({"value": null});

    assert_eq!(merge(&target, &source, MergeStrategy::DeepMerge), source);
}

#[test]
fn concat_preserves_duplicate_values() {
    let target = pjson!([1, 2]);
    let source = pjson!([1, 2]);
    let expected = pjson!([1, 2, 1, 2]);

    assert_eq!(merge(&target, &source, MergeStrategy::Concat), expected);
}

#[test]
fn concat_merges_nested_arrays() {
    let target = pjson!({
        "config": {
            "tags": ["v1"],
            "timeout": 30
        }
    });

    let source = pjson!({
        "config": {
            "tags": ["v2"]
        }
    });

    let expected = pjson!({
        "config": {
            "tags": ["v1", "v2"],
            "timeout": 30
        }
    });

    assert_eq!(merge(&target, &source, MergeStrategy::Concat), expected);
}

#[test]
fn concat_preserves_elements_when_source_is_empty() {
    let target = pjson!([1, 2, 3]);
    let source = pjson!([]);

    assert_eq!(merge(&target, &source, MergeStrategy::Concat), target);
}

#[test]
fn concat_replaces_incompatible_types() {
    let target = pjson!({"value": [1, 2]});
    let source = pjson!({"value": "updated"});

    assert_eq!(merge(&target, &source, MergeStrategy::Concat), source);
}

#[test]
fn replace_discards_missing_fields() {
    let target = pjson!({"name": "app", "timeout": 30});
    let source = pjson!({"timeout": 60});

    assert_eq!(merge(&target, &source, MergeStrategy::Replace), source);
}
