-- States are 0 through last, so there is always at least one choice.
def best : Nat → (Nat → Nat) → Nat
  | 0, f => f 0
  | n + 1, f => min (best n f) (f (n+1))

private theorem bestLe (last : Nat) (f : Nat → Nat) (i : Nat) (hi : i ≤ last) :
    best last f ≤ f i := by
  induction last with
  | zero =>
    have : i = 0 := by omega
    subst i
    exact Nat.le_refl _
  | succ n ih =>
    rw [best]
    by_cases h : i = n+1
    · subst i
      exact Nat.min_le_right _ _
    · exact Nat.le_trans (Nat.min_le_left _ _) (ih (by omega))

private theorem bestAt (last : Nat) (f : Nat → Nat) :
    ∃ i, i ≤ last ∧ f i = best last f := by
  induction last with
  | zero => exact ⟨0, Nat.le_refl _, rfl⟩
  | succ n ih =>
    obtain ⟨i, hi, eq⟩ := ih
    rw [best]
    by_cases h : best n f ≤ f (n+1)
    · exact ⟨i, Nat.le.step hi, eq.trans (Nat.min_eq_left h).symm⟩
    · exact ⟨n+1, Nat.le_refl _, (Nat.min_eq_right (by omega)).symm⟩

abbrev Row := Nat → Nat
abbrev Move := Nat → Nat → Nat

def incoming (move : Move) (prev : Option Nat) (i : Nat) : Nat :=
  match prev with
  | none => 0
  | some p => move p i

-- Python tabulates the same suffixes and stores a successor at each minimum.
def score (last : Nat) (move : Move) : List Row → Option Nat → Nat
  | [], _ => 0
  | row :: rows, prev =>
    best last fun i => incoming move prev i + row i + score last move rows (some i)

-- Independent of minimization, each constructor charges one valid step.
inductive Route (last : Nat) (move : Move) :
    List Row → Option Nat → List Nat → Nat → Prop where
  | done (prev) : Route last move [] prev [] 0
  | step {i rows path cost} (row : Row) (prev : Option Nat)
      (valid : i ≤ last) (tail : Route last move rows (some i) path cost) :
      Route last move (row :: rows) prev (i :: path) (incoming move prev i + row i + cost)

theorem lowerBound {last move rows prev path cost}
    (route : Route last move rows prev path cost) :
    score last move rows prev ≤ cost := by
  induction route with
  | done => exact Nat.le_refl _
  | step row prev valid _ ih =>
    rw [score]
    exact Nat.le_trans (bestLe _ _ _ valid) (Nat.add_le_add_left ih _)

theorem attained (last : Nat) (move : Move) (rows : List Row) (prev : Option Nat) :
    ∃ path, Route last move rows prev path (score last move rows prev) := by
  induction rows generalizing prev with
  | nil => exact ⟨[], .done prev⟩
  | cons row rows ih =>
    rw [score]
    obtain ⟨i, hi, eq⟩ := bestAt last (fun j =>
      incoming move prev j + row j + score last move rows (some j))
    obtain ⟨path, tail⟩ := ih (some i)
    rw [← eq]
    exact ⟨i :: path, .step row prev hi tail⟩

-- Test adapter. Each line is a two-state matrix followed by observation pairs.
private def pairs : List Nat → List Row
  | a :: b :: rest => (fun i => if i = 0 then a else b) :: pairs rest
  | _ => []

def main : IO Unit := do
  let input ← IO.getStdin
  repeat
    let line ← input.getLine
    if line.isEmpty then break
    let fields := (line.trim.splitOn " ").filterMap String.toNat?
    match pairs fields with
    | a :: b :: rows =>
      IO.println (score 1 (fun i => if i = 0 then a else b) rows none)
    | _ => throw (IO.userError "missing move matrix")
