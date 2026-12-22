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
