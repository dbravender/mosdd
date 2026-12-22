-- Successful explicit range after parsing, start < file.length and start ≤ last.
def run (file : List Nat) (start last : Nat) : List Nat :=
  let stop := min (file.length - 1) last + 1
  (file.drop start).take (stop - start)
