-- Inside a quoted field in CRLF mode, omitting delimiters and record ending.
def run (payload : List Nat) : List Nat :=
  payload.flatMap fun
    | 34 => [34, 34]
    | 13 => []
    | 10 => [13, 10]
    | b => [b]

theorem csvPayloadLength (payload : List Nat) :
    (run payload).length = payload.length - payload.count 13 +
      payload.count 10 + payload.count 34 := by
  induction payload with
  | nil => rfl
  | cons b bs ih =>
    have bound := List.count_le_length (a := 13) (l := bs)
    unfold run at *
    simp only [List.flatMap_cons, List.length_append, List.length_cons, List.count_cons]
    split <;> simp_all <;> omega
