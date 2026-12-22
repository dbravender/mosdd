-- Relative components only. Each ordinary name has an opaque numeric identity.
inductive Part where
  | name (id : Nat)
  | dot
  | parent
  deriving DecidableEq, Repr

-- The head of the stack is the most recently appended component.
def step (stack : List Part) : Part → List Part
  | .dot => stack
  | .parent =>
    match stack with
    | .name _ :: rest => rest
    | _ => .parent :: stack
  | .name id => .name id :: stack

def run (path : List Part) : List Part :=
  (path.foldl step []).reverse

private def ordered (x y : Part) : Prop :=
  ∀ id, x = .name id → ∃ j, y = .name j

private theorem preserve (stack : List Part) (h : stack.reverse.Pairwise ordered)
    (p : Part) : (step stack p).reverse.Pairwise ordered := by
  cases p with
  | dot => exact h
  | name id => simp [step, List.pairwise_append, h, ordered]
  | parent =>
    cases stack with
    | nil => simp [step]
    | cons x xs =>
      cases x <;> simp [step, List.pairwise_append, ordered] at h ⊢ <;> exact h

theorem cleanParentPrefix (path : List Part) :
    (run path).Pairwise (fun x y => ∀ id, x = .name id → ∃ j, y = .name j) := by
  unfold run
  suffices ∀ stack : List Part, stack.reverse.Pairwise ordered →
      (path.foldl step stack).reverse.Pairwise ordered from this [] (by simp)
  induction path with
  | nil => exact fun _ h => h
  | cons p ps ih => exact fun stack h => ih _ (preserve stack h p)
