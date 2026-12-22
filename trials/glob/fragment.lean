-- ASCII pattern alphabet a, b, ?, *. No syntax errors are possible.
-- Each chunk records whether a nonempty run of stars precedes it.
def chunks (star : Bool) (rev : List Nat) : List Nat → List (Bool × List Nat)
  | [] => [(star, rev.reverse)]
  | 42 :: ps =>
    if rev.isEmpty then chunks true [] ps
    else (star, rev.reverse) :: chunks true [] ps
  | p :: ps => chunks star (p :: rev) ps

def span : List Nat → List Nat → Option (List Nat)
  | [], s => some s
  | _ :: _, [] => none
  | p :: ps, c :: cs =>
    if (if p == 63 then c != 47 else p == c) then span ps cs else none

-- Commit to the first match, requiring an empty tail on the final chunk.
def seek (star finalChunk : Bool) (chunk : List Nat) (name : List Nat) :
    Option (List Nat) :=
  let tail := span chunk name
  if tail.any (fun s => !finalChunk || s.isEmpty) then tail
  else
    match name with
    | [] => none
    | c :: cs => if star && c != 47 then seek star finalChunk chunk cs else none

def matchChunks : List (Bool × List Nat) → List Nat → Bool
  | [], name => name.isEmpty
  | (star, chunk) :: rest, name =>
    match seek star rest.isEmpty chunk name with
    | none => false
    | some tail => matchChunks rest tail

def run (pattern name : List Nat) : Bool :=
  matchChunks (chunks false [] pattern) name
