-- Unique keys. The outer option records filename* presence, the inner its
-- decode result. Numbered parts are supplied already assembled, if present.
def run (plain : Option String) (encoded : Option (Option String))
    (numbered : Option String) : Option String :=
  match encoded with
  | some (some name) => some name
  | some none => plain
  | none => numbered <|> plain

theorem attachmentSinglePriority (plain decoded numbered : Option String) :
    run plain (some decoded) numbered = (decoded <|> plain) := by
  cases decoded <;> rfl
