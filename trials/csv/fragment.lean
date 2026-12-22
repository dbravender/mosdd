-- Inside a quoted field in CRLF mode, omitting delimiters and record ending.
def run (payload : List Nat) : List Nat :=
  payload.flatMap fun
    | 34 => [34, 34]
    | 13 => []
    | 10 => [13, 10]
    | b => [b]
