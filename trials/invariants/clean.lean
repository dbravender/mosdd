-- Translation of ../blind/clean.go. The Go slice's last item is the Lean list head.
abbrev Stack := List String

def step (root : Bool) (s : Stack) (x : String) : Stack :=
  if x = "" ∨ x = "." then s
  else if x = ".." then
    match s with
    | y :: ys => if y ≠ ".." then ys else if root then s else x :: s
    | [] => if root then [] else [x]
  else x :: s

def normalize (root : Bool) (xs : Stack) :=
  (xs.foldl (step root) []).reverse

def clean (path : String) : String :=
  let root := path.startsWith "/"
  let result := String.intercalate "/" (normalize root (path.splitOn "/"))
  if root then "/" ++ result else if result = "" then "." else result

-- Spec predicate, expressed in stack order. A parent can sit only on another
-- parent or on the empty stack, and only on a relative path.
inductive Normal (r : Bool) : Stack → Prop where
  | empty : Normal r []
  | name {s x} : Normal r s → x ≠ "" → x ≠ "." → x ≠ ".." → Normal r (x :: s)
  | parent {s} : Normal r s → r = false → (s = [] ∨ s.head? = some "..") →
      Normal r (".." :: s)

variable {r : Bool} {s : Stack}

theorem preserve (h : Normal r s) (x : String) : Normal r (step r s x) := by
  by_cases skip : x = "" ∨ x = "."
  · simpa [step, skip]
  by_cases up : x = ".."
  · subst x
    cases h with
    | empty =>
      cases r
      · exact Normal.parent .empty rfl (.inl rfl)
      · exact .empty
    | name h a b c => simpa [step, c] using h
    | parent h rel top =>
      subst r
      exact Normal.parent (.parent h rfl top) rfl (.inr rfl)
  · simp only [step, if_neg skip, if_neg up]
    exact .name h (fun e => skip (.inl e)) (fun e => skip (.inr e)) up

theorem normal (r : Bool) (xs : Stack) : Normal r (xs.foldl (step r) []) := by
  suffices ∀ s, Normal r s → Normal r (xs.foldl (step r) s) from this [] .empty
  induction xs with
  | nil => exact fun _ h => h
  | cons x xs ih => exact fun _ h => ih _ (preserve h x)

theorem replay (h : Normal r s) : s.reverse.foldl (step r) [] = s := by
  induction h with
  | empty => rfl
  | name h a b c ih => simp [List.foldl_append, ih, step, a, b, c]
  | @parent s h rel top ih =>
    subst r
    simp only [List.reverse_cons, List.foldl_append, ih, List.foldl_cons, List.foldl_nil]
    cases s with
    | nil => rfl
    | cons x xs =>
      simp at top
      subst x
      rfl

theorem stable (r : Bool) (xs : Stack) :
    normalize r (normalize r xs) = normalize r xs := by
  unfold normalize
  rw [replay (normal r xs)]

theorem resume (r : Bool) (xs ys : Stack) :
    normalize r (normalize r xs ++ ys) = normalize r (xs ++ ys) := by
  simp only [normalize, List.foldl_append, replay (normal r xs)]

-- One path per line for the finite comparison.
def main : IO Unit := do
  let input ← IO.getStdin
  let output ← IO.getStdout
  repeat
    let line ← input.getLine
    if line.isEmpty then break
    output.putStrLn (clean (line.dropRight 1))

-- Stability alone would also hold for a cleaner that drops every name.
theorem appendName (r : Bool) (xs : Stack) (x : String)
    (a : x ≠ "") (b : x ≠ ".") (c : x ≠ "..") :
    normalize r (xs ++ [x]) = normalize r xs ++ [x] ∧
    normalize r (xs ++ [x, ".."]) = normalize r xs := by
  simp [normalize, List.foldl_append, step, a, b, c]
