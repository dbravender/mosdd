private def monthLength (y m : Nat) : Nat :=
  match m with
  | 2 => if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) then 29 else 28
  | 4 | 6 | 9 | 11 => 30
  | _ => 31

def run (year month day interval slots : Nat) (clamp : Bool) (excluded : List Nat) : List Nat :=
  (List.range slots).filterMap fun i =>
    let offset := month - 1 + i * interval
    let y := year + offset / 12
    let m := offset % 12 + 1
    let last := monthLength y m
    let date := 10000 * y + 100 * m + min day last
    if (day > last && !clamp) || excluded.contains date then none else some date
