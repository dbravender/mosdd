## Example project

Run `sdd init --target python` in an empty directory to create these files and install the pre-commit hook. Adapt the example to the requested API, then run `sdd test` and `sdd lock`.

Both starters use the shared SDD skill. Commit this project preference so collaborators use the same checkpoints. The agent follows it during development. CLI commands stay noninteractive after target selection.

`sdd.toml`
```toml
[human_review]
# Set any combination to true to pause for human approval.
plan = false        # Scope and baseline before edits
spec = false        # Behavior before implementation
proof = false       # Guarantees and mutation results before integration
integration = false # Caller changes and error handling
tests = false       # Test evidence before adversarial review
findings = false    # Review findings before fixes or deferrals
lock = false        # Final result before lock update or handoff
commit = false      # Staged changes before a requested commit
```

`principles.md`
```md
Keep prices integral and test through the public API.
```

`price.spec.md`
```md
Source: price.dfy
Source: price.py
Test: test_price.py

## Intent
Charge for complete pairs so an unpaired item is free.

## Requirements
- [input] Reject negative counts with ValueError and non-integers with TypeError.

## Invariants
- [pairs] The price covers exactly the complete pairs.
```

Write the core once in Dafny 4.11.0. Use top-level `function` declarations in Dafny 4, without `function method` or includes. Put the exact result in an `ensures` on the executable function. Match each invariant ID exactly to its lemma name. Each ordinary ID needs two separate marker lines, one in Source and one in Test.

`price.dfy`
```dafny
// @spec:pairs
// @mutate Price = 0
function Price(n: nat): nat
  ensures 2 * Price(n) <= n < 2 * Price(n) + 2
{ n / 2 }

lemma pairs(n: nat)
  ensures Price(2*n) == n && Price(2*n+1) == n
{}
```

`price.py`
```python
from module_ import default__ as core

# @spec:input
def price(n):
    if type(n) is not int:
        raise TypeError
    if n < 0:
        raise ValueError
    return core.Price(n)
```

`test_price.py`
```python
import unittest
from unittest.mock import patch
from price import core, price

class Tests(unittest.TestCase):
    # @spec:input
    def test_price(self):
        self.assertRaises(TypeError, price, True)
        self.assertRaises(ValueError, price, -1)
        self.assertEqual(price(5), 2)

    def test_compiled_result(self):
        with patch.object(core, 'Price', return_value=91):
            self.assertEqual(price(5), 91)
```

For this example build outside the project and run the caller tests.

```sh
out=$(mktemp -d)
dafny build -t:py -o "$out/price" price.dfy
PYTHONPATH="$out/price-py" python3 -B -m unittest test_price
```

## Rust starter

Choose `sdd init --target rust`. The same Dafny function supplies a Cargo library.
Run `sdd test` to build and run the real and substituted caller tests.

`Cargo.toml`
```toml
[package]
name = "pricing"
version = "0.1.0"
edition = "2021"

[lib]
path = "price.rs"

[[test]]
name = "test_price"
path = "test_price.rs"

[dependencies]
verified_core = { path = "verified_core-rust" }
```

`price.rs`
```rust
// @spec:input
pub fn price(n: i64) -> Option<i64> {
    (n >= 0).then(|| verified_core::_module::_default::Price(&n.into()).into())
}
```

`test_price.rs`
```rust
use pricing::price;

// @spec:input
#[test]
fn pairs_and_input() {
    assert_eq!(price(-1), None);
    assert_eq!(price(5), Some(2));
    assert_eq!(price(i64::MAX), Some(i64::MAX / 2));
}

mod substituted {
    mod verified_core {
        pub mod _module {
            pub mod _default {
                use ::verified_core::_module::nat;

                #[allow(non_snake_case)]
                pub fn Price(_: &nat) -> nat {
                    91.into()
                }
            }
        }
    }
    include!("price.rs");
}

#[test]
fn forwards_compiled_result() {
    assert_eq!(substituted::price(5), Some(91));
}
```
