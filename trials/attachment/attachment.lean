-- Each slot has already been resolved to a decoded string or a missing index.
def assemble : List (Option String) → String
  | [] | none :: _ => ""
  | some s :: xs => s ++ assemble xs

theorem gap (xs ys : List (Option String)) :
    assemble (xs ++ none :: ys) = assemble xs := by
  induction xs with
  | nil => rfl
  | cons x xs ih => cases x <;> simp [assemble, ih]
