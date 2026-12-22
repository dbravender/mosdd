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
