-- Successful suffix requests after parsing and checking nonnegativity.
def offset (size requested : Nat) := size - min requested size

theorem suffixBound (size requested : Nat) :
    offset size requested ≤ size ∧ offset size requested + min requested size = size :=
  ⟨Nat.sub_le _ _, Nat.sub_add_cancel (Nat.min_le_right requested size)⟩
