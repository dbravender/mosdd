# SDD

The [skill](SKILL.md) recovers and implements Markdown specs. The [Rust CLI](cli/) tracks changes, checks test links and runs Lean proofs.

## Setup

From this directory, run `cargo install --path cli --locked`. Git enables project discovery. Specs with invariants require Lean 4 on PATH.

## Use

Run `sdd init auth.spec.md` at your project root. Edit `principles.md` and the spec. Link each rule to a test with `@spec:id`. Under `## Invariants`, each ID names a theorem in the sibling `.lean` file.

| Command | Effect |
| --- | --- |
| `sdd status` | Show changed inputs |
| `sdd build` | List affected specs in dependency order |
| `sdd coverage auth.spec.md` | Check links |
| `sdd prove` | Check all declared invariants |
| `sdd verify auth.spec.md -- cargo test` | Check proofs, run the supplied tests and record success locally |

## Check SDD

```sh
cd cli
cargo build --locked
target/debug/sdd verify sdd.spec.md -- cargo test --locked
```

[Trials and results](trials/README.md)
