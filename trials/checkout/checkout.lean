import Init

/-- Each entry is the total cart quantity of one distinct bundle product,
including zero for an absent product. Each bundle uses one unit of each.
The empty list is outside the input domain and defaults to zero. -/
def run (counts : List Nat) : Nat :=
  match counts with
  | [] => 0
  | first :: rest => rest.foldl Nat.min first

theorem addCompleteSets (counts : List Nat) (k : Nat) (h : 2 ≤ counts.length) :
    run (counts.map (· + k)) = run counts + k := by
  cases counts with
  | nil => simp at h
  | cons first rest =>
    clear h
    simp only [List.map_cons, run]
    induction rest generalizing first with
    | nil => rfl
    | cons x xs ih =>
      simp only [List.map_cons, List.foldl_cons]
      have shift : Nat.min (first + k) (x + k) = Nat.min first x + k := by
        simp [Nat.min_def, apply_ite (· + k)]
      rw [shift, ih]
