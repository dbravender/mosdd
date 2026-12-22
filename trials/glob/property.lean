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

private theorem cleanChunks (ps rev : List Nat) (star : Bool)
    (hp : 47 ∉ ps) (hr : 47 ∉ rev) :
    ∀ pair ∈ chunks star rev ps, 47 ∉ pair.2 := by
  induction ps generalizing rev star with
  | nil => simp [chunks, hr]
  | cons p ps ih =>
    simp only [List.mem_cons, not_or] at hp
    by_cases h : p = 42
    · subst p
      simp only [chunks]
      split
      · exact ih [] true hp.2 (by simp)
      · intro pair hm
        rcases List.mem_cons.mp hm with rfl | hm
        · simpa using hr
        · exact ih [] true hp.2 (by simp) pair hm
    · rw [chunks]
      exact ih (p :: rev) star hp.2 (by simp [hp.1, hr])
      exact h

private theorem spanSlash (ps name tail : List Nat)
    (hp : 47 ∉ ps) (hs : 47 ∈ name) (he : span ps name = some tail) :
    47 ∈ tail := by
  induction ps generalizing name with
  | nil => simp [span] at he; exact he ▸ hs
  | cons p ps ih =>
    cases name with
    | nil => contradiction
    | cons c cs =>
      simp only [List.mem_cons, not_or] at hp
      rw [span] at he
      have hc : 47 ≠ c := by
        intro h
        subst c
        simp [Ne.symm hp.1] at he
      apply ih cs hp.2 (by simpa [hc] using hs)
      split at he <;> split at he <;> first | exact he | contradiction

private theorem seekSlash (star last : Bool) (ps name tail : List Nat)
    (hp : 47 ∉ ps) (hs : 47 ∈ name) (he : seek star last ps name = some tail) :
    47 ∈ tail := by
  induction name with
  | nil => contradiction
  | cons c cs ih =>
    rw [seek] at he
    split at he
    · exact spanSlash ps _ tail hp hs he
    · split at he
      · rename_i ok
        have hc : c ≠ 47 := by simpa using (Bool.and_eq_true _ _ |>.mp ok).2
        exact ih (by simpa [Ne.symm hc] using hs) he
      · contradiction

private theorem rejectChunks (pairs : List (Bool × List Nat)) (name : List Nat)
    (hp : ∀ pair ∈ pairs, 47 ∉ pair.2) (hs : 47 ∈ name) :
    matchChunks pairs name = false := by
  induction pairs generalizing name with
  | nil => cases name <;> simp_all [matchChunks]
  | cons pair rest ih =>
    obtain ⟨star, ps⟩ := pair
    rw [matchChunks]
    split
    · rfl
    · rename_i tail he
      exact ih tail (fun pair hm => hp pair (List.mem_cons_of_mem _ hm))
        (seekSlash star _ ps name tail (hp (star, ps) (by simp)) hs he)

theorem globRejectSlash (pattern name : List Nat)
    (hp : 47 ∉ pattern) (hs : 47 ∈ name) : run pattern name = false :=
  rejectChunks _ name (cleanChunks pattern [] false hp (by simp)) hs
