def digit (b : Nat) : Option Nat :=
  if 48 ≤ b ∧ b ≤ 57 then some (b - 48)
  else if 97 ≤ b ∧ b ≤ 102 then some (b - 97 + 10)
  else if 65 ≤ b ∧ b ≤ 70 then some (b - 65 + 10)
  else none

-- Input starts after the fixed backslash and x, quote is zero.
-- Two hex digits fit in one byte, so rune validation is redundant.
def run (tail : List Nat) : Option (Nat × List Nat) :=
  match tail with
  | a :: b :: rest => do
    let hi ← digit a
    let lo ← digit b
    return (hi * 16 + lo, rest)
  | _ => none

theorem unquoteHexTail (tail : List Nat) (value : Nat) (rest : List Nat)
    (h : run tail = some (value, rest)) : rest = tail.drop 2 := by
  match tail with
  | [] | [_] => contradiction
  | a :: b :: xs =>
    cases ha : digit a <;> cases hb : digit b <;> simp [run, ha, hb] at h
    exact h.2.symm
