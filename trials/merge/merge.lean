private def commonLength : List Nat → List Nat → Nat
  | x :: xs, y :: ys => if x == y then 1 + commonLength xs ys else 0
  | _, _ => 0

private def edit (base branch : List Nat) : Nat × Nat × List Nat :=
  let start := commonLength base branch
  let rest := branch.drop start
  let n := commonLength (base.drop start).reverse rest.reverse
  (start, base.length - n, rest.take (rest.length - n))

def run (base left right : List Nat) : List Nat :=
  if left == right || right == base then left
  else if left == base then right
  else
    let l := edit base left
    let r := edit base right
    let ((a, b, x), (c, d, y)) := if l.1 > r.1 then (r, l) else (l, r)
    if b < c || (b == c && a != c) then
      base.take a ++ x ++ (base.drop b).take (c - b) ++ y ++ base.drop d
    else
      [0] ++ left ++ [0] ++ right ++ [0]

-- Lists identify nil and empty slices. Both theorems cover elementwise
-- behavior only. The model has no observable nilness bit.
theorem unchangedRight (base left right : List Nat) (h : right = base) :
    run base left right = left := by
  simp [run, h]

private theorem commonBound (xs ys : List Nat) :
    commonLength xs ys ≤ xs.length := by
  induction xs generalizing ys with
  | nil => simp [commonLength]
  | cons x xs ih =>
    cases ys with
    | nil => simp [commonLength]
    | cons y ys =>
      simp only [commonLength, List.length_cons]
      have := ih ys
      split <;> omega

private theorem editFacts (base branch : List Nat) (h : 0 ∉ branch) :
    (edit base branch).1 ≤ (edit base branch).2.1 ∧
    0 ∉ (edit base branch).2.2 := by
  have p := commonBound base branch
  have q := commonBound (base.drop (commonLength base branch)).reverse
    (branch.drop (commonLength base branch)).reverse
  simp only [List.length_reverse, List.length_drop] at q
  unfold edit
  constructor
  · dsimp
    omega
  · exact fun m => h (List.mem_of_mem_drop (List.mem_of_mem_take m))

theorem branchExchange (base left right : List Nat)
    (hb : 0 ∉ base) (hl : 0 ∉ left) (hr : 0 ∉ right)
    (lbl : left ≠ base) (rbl : right ≠ base) (lr : left ≠ right) :
    (run base left right = run base right left ∧ 0 ∉ run base left right) ∨
    (run base left right = [0] ++ left ++ [0] ++ right ++ [0] ∧
     run base right left = [0] ++ right ++ [0] ++ left ++ [0]) := by
  have fl := editFacts base left hl
  have fr := editFacts base right hr
  simp only [run, beq_eq_false_iff_ne.mpr lr, beq_eq_false_iff_ne.mpr lr.symm,
    beq_eq_false_iff_ne.mpr lbl, beq_eq_false_iff_ne.mpr rbl, Bool.or_self,
    Bool.false_eq_true, ↓reduceIte]
  generalize edit base left = l at *
  generalize edit base right = r at *
  obtain ⟨a,b,x⟩ := l
  obtain ⟨c,d,y⟩ := r
  dsimp only at *
  have ht (i : Nat) : 0 ∉ base.take i := fun m => hb (List.mem_of_mem_take m)
  have hd (i : Nat) : 0 ∉ base.drop i := fun m => hb (List.mem_of_mem_drop m)
  have hm (i j : Nat) : 0 ∉ (base.drop i).take j :=
    fun m => hd i (List.mem_of_mem_take m)
  -- Equal starts force a conflict because neither edit ends before it starts.
  by_cases eq : a = c
  · subst c
    right
    simp [show ¬b < a by omega, show ¬d < a by omega]
  by_cases h : a > c
  case' pos => simp only [if_pos h, if_neg (show ¬c > a by omega)]
  case' neg => simp only [if_neg h, if_pos (show c > a by omega)]
  all_goals
    split
    · exact Or.inl ⟨rfl, by simp only [List.mem_append, ht, hd, hm, fl.2, fr.2,
        or_self, not_false_eq_true]⟩
    · exact Or.inr ⟨rfl, rfl⟩
