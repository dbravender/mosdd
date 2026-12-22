-- Translate the CRLF branch of the quoted-field byte loop.
def escape : List UInt8 → List UInt8
  | [] => []
  | b :: bs =>
    if b = 13 then escape bs
    else if b = 10 then 13 :: 10 :: escape bs
    else if b = 34 then 34 :: 34 :: escape bs
    else b :: escape bs

def paired : List UInt8 → Prop
  | [] => True
  | b :: bs => (b = 13 → bs.head? = some 10) ∧ paired bs

theorem noBareCR (input : List UInt8) : paired (escape input) := by
  induction input with
  | nil => trivial
  | cons b bs ih =>
    simp only [escape]
    split
    · exact ih
    split
    · exact ⟨fun _ => rfl, fun h => (by contradiction), ih⟩
    split
    · exact ⟨fun h => (by contradiction), fun h => (by contradiction), ih⟩
    · exact ⟨fun h => (by contradiction), ih⟩
