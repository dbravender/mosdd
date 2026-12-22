import Init

/-- Each entry is the total cart quantity of one distinct bundle product,
including zero for an absent product. Each bundle uses one unit of each.
The empty list is outside the input domain and defaults to zero. -/
def run (counts : List Nat) : Nat :=
  match counts with
  | [] => 0
  | first :: rest => rest.foldl Nat.min first
