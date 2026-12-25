use super::{parse_spec, tree::selected_lock};
use std::{collections::BTreeSet, path::Path};

#[test]
fn generated_specs_preserve_ids_and_sections() -> super::Result<()> {
    for indent in ["", "  ", "\t"] {
        for separator in [" ", "   ", "\t"] {
            for newline in ["\n", "\r\n"] {
                for id in ["one", "with-dash", "x_123", "가"] {
                    let item = format!("{indent}-{separator}");
                    let text = [
                        "Source: path with spaces".to_owned(),
                        "Test: tests".to_owned(),
                        format!("{item}[{id}] ordinary"),
                        format!("{indent}##{separator}Invariants"),
                        format!("{item}[law] invariant"),
                        "## Next".to_owned(),
                        format!("{item}[other] ordinary"),
                    ]
                    .join(newline);
                    let spec = parse_spec("fixture", &text)?;
                    assert_eq!(spec.rules.len(), 3);
                    assert!(!spec.rules[id]);
                    assert!(spec.rules["law"]);
                    assert!(!spec.rules["other"]);
                    assert_eq!(
                        spec.paths,
                        [("Source", "path with spaces"), ("Test", "tests")]
                    );
                    let duplicate = format!("{text}{newline}{item}[{id}] again");
                    assert!(parse_spec("fixture", &duplicate).is_err());
                }
            }
        }
    }
    Ok(())
}

// @spec:format
#[test]
fn lock_projection_is_idempotent_and_component_scoped() -> super::Result<()> {
    let extra = BTreeSet::from(["shared".to_owned(), "pkg/a  b".to_owned()]);
    for width in [40, 64] {
        let h = "0".repeat(width);
        let text = format!("# mosdd tree v1\n{h}  pkg/a  b\n{h}  pkg/ignored\n{h}  pkg/test.spec.md\n{h}  pkg2/c.spec.md\n{h}  shared\n");
        let select = |s: &str| selected_lock(s, Path::new("pkg"), &extra);
        let filtered = select(&text)?;
        assert_eq!(
            filtered,
            format!("# mosdd tree v1\n{h}  pkg/a  b\n{h}  pkg/test.spec.md\n{h}  shared\n")
        );
        assert_eq!(select(&filtered)?, filtered);
        assert_eq!(selected_lock(&text, Path::new(""), &BTreeSet::new())?, text);
    }
    Ok(())
}

#[test]
fn fuzz_parsers() {
    // Fixed seed for reproducible insertions, deletions and substitutions.
    let mut state = 0xa153_b7cd_u32;
    let mut pick = |limit: usize| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize % limit
    };
    let alphabet: Vec<_> = "\0\r\n\t #-.[]/:a0é한".chars().collect();
    let empty = BTreeSet::new();
    for seed in [
        "Source: x\nTest: y\n- [a] b\n## Invariants\n- [law] c",
        "# mosdd tree v1\n0123456789abcdef0123456789abcdef01234567  a/b\n",
    ] {
        for _ in 0..5000 {
            let mut chars: Vec<_> = seed.chars().collect();
            for _ in 0..=pick(8) {
                let i = pick(chars.len());
                let ch = alphabet[pick(alphabet.len())];
                match pick(3) {
                    0 => chars.insert(i, ch),
                    1 => {
                        chars.remove(i);
                    }
                    _ => chars[i] = ch,
                }
            }
            let text: String = chars.into_iter().collect();
            if let Ok(spec) = parse_spec("fuzz", &text) {
                assert!(!spec.rules.is_empty());
                assert!(spec
                    .rules
                    .keys()
                    .all(|id| !id.is_empty() && !id.contains(char::is_whitespace)));
                assert!(spec
                    .paths
                    .iter()
                    .all(|(_, p)| !p.is_empty() && !p.contains('\0')));
            }
            if let Ok(lock) = selected_lock(&text, Path::new(""), &empty) {
                assert_eq!(lock, text);
            }
        }
    }
}

#[test]
fn merge_matches_independent_key_lookup() {
    // For every key each input can be absent or have either of two values.
    let rows = |mut code: u32| {
        ["a", "a/b", "b", "한"]
            .into_iter()
            .filter_map(move |key| {
                let value = code % 3;
                code /= 3;
                (value != 0).then(|| (key.to_owned(), value))
            })
            .collect::<Vec<_>>()
    };
    for a in 0..81 {
        for b in 0..81 {
            let (old, new) = (rows(a), rows(b));
            let expected: Vec<_> = ["a", "a/b", "b", "한"]
                .into_iter()
                .filter_map(|key| {
                    let x = old.iter().find(|(k, _)| k == key);
                    let y = new.iter().find(|(k, _)| k == key);
                    (x != y).then(|| (key.to_owned(), x.is_some(), y.is_some()))
                })
                .collect();
            assert_eq!(super::changes(old, new), expected);
        }
    }
}

#[test]
fn lock_components_match_relative_path_rules() {
    let hash = "f".repeat(40);
    for a in ["", ".", "..", "...", ".a", "a", "\r", "한", "\0"] {
        for b in ["", ".", "..", "...", "b", "b.", ".a", "\r", "\0"] {
            for name in [a.to_owned(), format!("{a}/{b}"), format!("a/{a}/{b}/c")] {
                let valid = name
                    .split('/')
                    .all(|part| !matches!(part, "" | "." | "..") && !part.contains(['\r', '\0']));
                let lock = format!("# mosdd tree v1\n{hash}  {name}\n");
                assert_eq!(
                    selected_lock(&lock, Path::new(""), &BTreeSet::new()).is_ok(),
                    valid,
                    "{name:?}"
                );
            }
        }
    }
}
