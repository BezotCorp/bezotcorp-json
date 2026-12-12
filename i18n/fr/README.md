# bezotcorp-json

[English](../../README.md) · **Français**

Analyse, sérialisation, désérialisation, fusion et manipulation de données JSON en Rust.

## Installation

```toml
[dependencies]
bezotcorp-json = "0.1.0"
```

## Exemple

```rust
use bezotcorp_json::parse_str;

let input = r#"{"name":"BezotCorp","active":true}"#;

let value = parse_str(input);

assert!(value.is_ok());
```

## Fonctionnalités

- Analyser des chaînes, des octets et des flux JSON.
- Sérialiser et désérialiser des types compatibles avec Serde.
- Construire des objets et tableaux JSON.
- Consulter et modifier des valeurs imbriquées.
- Fusionner et comparer des structures JSON.
- Aplatir et reconstruire des structures de données.
- Construire des valeurs JSON avec des macros.

## Types principaux

| Type            | Utilisation                      |
| --------------- | -------------------------------- |
| `Json`          | Représentation d’une valeur JSON |
| `JsonAccess`    | Accès en lecture                 |
| `JsonAccessMut` | Accès en modification            |
| `MergeStrategy` | Stratégie de fusion              |
| `JsonError`     | Gestion des erreurs              |

## Documentation

- [Documentation](../../documentation/TOC.md)

## Licence

[Apache-2.0](../../LICENSE)
