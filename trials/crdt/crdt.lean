import Init

abbrev Event := Nat × Nat × Nat

def insertNode (e : Event) : List Event → List Event
  | [] => [e]
  | old :: rest =>
    if e.1 < old.1 then e :: old :: rest
    else if e.1 = old.1 then
      if e.2.1 < old.2.1 || (e.2.1 == old.2.1 && e.2.2 < old.2.2)
      then e :: rest else old :: rest
    else old :: insertNode e rest

def visit (nodes : List Event) (dead : List Nat) (parent : Nat) : Nat → List Nat
  | 0 => []
  | depth + 1 =>
    nodes.flatMap fun (id, after, value) =>
      if after = parent then
        let children := visit nodes dead id depth
        if dead.contains id then children else id :: value :: children
      else []

def run (events : List (Nat × Nat × Nat)) : List Nat :=
  let nodes := events.foldl (fun acc e => if e.1 = 0 then acc else insertNode e acc) []
  let dead := events.filterMap fun (id, after, _) => if id = 0 then some after else none
  -- Each node has one parent, so a path from zero cannot repeat a node.
  visit nodes dead 0 nodes.length

set_option maxHeartbeats 2000000 in
private theorem commute (a b : Event) (xs : List Event) :
    insertNode a (insertNode b xs) = insertNode b (insertNode a xs) := by
  rcases a with ⟨i,p,v⟩
  rcases b with ⟨j,q,w⟩
  induction xs with
  | nil =>
    simp [insertNode]
    repeat' first | rfl | omega | split
    all_goals simp <;> omega
  | cons x xs ih =>
    rcases x with ⟨k,r,u⟩
    simp [insertNode, ih]
    repeat' first | rfl | (split <;> try omega) | simp [insertNode, ih]
    all_goals omega

-- List.nil is the only representation of an empty result. The model cannot
-- distinguish a nil Go slice from an allocated empty slice, or express negative IDs.
private def pairs (nodes : List Event) (parent : Nat) : Nat → List (Nat × Nat)
  | 0 => []
  | depth + 1 => nodes.flatMap fun (id, after, value) =>
    if after = parent then (id, value) :: pairs nodes id depth else []

private theorem visible (nodes : List Event) (dead : List Nat) (parent depth : Nat) :
    visit nodes dead parent depth =
    ((pairs nodes parent depth).filter fun p => !dead.contains p.1).flatMap
      (fun p => [p.1, p.2]) := by
  induction depth generalizing parent with
  | zero => rfl
  | succ depth ih =>
    rw [visit, pairs, List.filter_flatMap, List.flatMap_assoc]
    apply congrArg (fun f : Event → List Nat => nodes.flatMap f)
    funext ⟨i,a,v⟩
    by_cases h : a = parent <;> by_cases d : i ∈ dead <;> simp [h, d, ih, List.filter_cons]

private def nodesOf (events : List Event) :=
  events.foldl (fun acc e => if e.1 = 0 then acc else insertNode e acc) []

private def deadOf (events : List Event) :=
  events.filterMap fun (id, after, _) => if id = 0 then some after else none

def visiblePairs (events : List Event) :=
  let nodes := nodesOf events
  (pairs nodes 0 nodes.length).filter fun p => !(deadOf events).contains p.1

private theorem encode (events : List Event) :
    run events = (visiblePairs events).flatMap (fun p => [p.1, p.2]) :=
  visible (nodesOf events) (deadOf events) 0 (nodesOf events).length

theorem eventPermutation (xs ys : List Event) (h : xs.Perm ys) : run xs = run ys := by
  have hn : nodesOf xs = nodesOf ys := by
    unfold nodesOf
    apply h.foldl_eq'
    intro x _ y _ z
    by_cases hx : x.1 = 0 <;> by_cases hy : y.1 = 0 <;> simp [hx, hy, commute y x]
  have hd : (deadOf xs).Perm (deadOf ys) := h.filterMap _
  have he : (fun p : Nat × Nat => !(deadOf xs).contains p.1) =
      (fun p : Nat × Nat => !(deadOf ys).contains p.1) := by
    funext p
    simp [Bool.eq_iff_iff, List.contains_iff_mem, hd.mem_iff]
  rw [encode, encode]
  simp only [visiblePairs, hn, he]

theorem hideOnlyTarget (xs : List Event) (k : Nat) (_hk : k ≠ 0) :
    run xs = (visiblePairs xs).flatMap (fun p => [p.1, p.2]) ∧
    run (xs ++ [(0,k,0)]) =
      ((visiblePairs xs).filter fun p => p.1 != k).flatMap (fun p => [p.1, p.2]) := by
  refine ⟨encode xs, ?_⟩
  rw [encode]
  have hn : nodesOf (xs ++ [(0,k,0)]) = nodesOf xs := by simp [nodesOf]
  have hd : deadOf (xs ++ [(0,k,0)]) = deadOf xs ++ [k] := by simp [deadOf]
  simp only [visiblePairs, hn, hd, List.filter_filter]
  have eqDec (i : Nat) : (i == k) = decide (i = k) := by apply Bool.eq_iff_iff.mpr; simp
  simp [Bool.not_or, Bool.and_comm, bne, eqDec]
