# bezotcorp-json

**English** · [Français](i18n/fr/README.md)

JSON parsing, serialization, deserialization, merging, and structured value manipulation for Rust.

## Installation

```toml
[dependencies]
bezotcorp-json = "0.1.0"
```

## Example

```rust
use bezotcorp_json::parse_str;

let input = r#"{"name":"BezotCorp","active":true}"#;

let value = parse_str(input);

assert!(value.is_ok());
```

## Features

- Parse JSON from strings, byte slices, and readers.
- Serialize and deserialize Serde-compatible values.
- Build JSON objects and arrays programmatically.
- Access and modify nested values.
- Merge and compare JSON structures.
- Flatten and reconstruct structured values.
- Construct JSON values using macros.

## Main types

| Type            | Purpose                   |
| --------------- | ------------------------- |
| `Json`          | JSON value representation |
| `JsonAccess`    | Read access               |
| `JsonAccessMut` | Mutable access            |
| `MergeStrategy` | Merge behavior            |
| `JsonError`     | Error reporting           |

## Documentation

- [Documentation](documentation/TOC.md)

## License

[Apache-2.0](LICENSE)
