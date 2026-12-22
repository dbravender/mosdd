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
