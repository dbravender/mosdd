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

-- Lists have one empty value, []. Equality preserves emptiness but cannot
-- distinguish a nil slice from an allocated empty slice in another runtime.
private theorem minMonthLength (y m : Nat) : 28 ≤ monthLength y m := by
  unfold monthLength
  split
  · split <;> decide
  all_goals decide

theorem shortDayClamp (year month day interval slots : Nat) (excluded : List Nat)
    (small : day ≤ 28) :
    run year month day interval slots true excluded =
    run year month day interval slots false excluded := by
  have never (y m : Nat) : ¬ day > monthLength y m :=
    Nat.not_lt_of_ge (Nat.le_trans small (minMonthLength y m))
  simp [run, never]

theorem slotPartition (year month day interval slots k : Nat) (clamp : Bool)
    (excluded : List Nat) (bound : k ≤ slots) :
    let shift := month - 1 + k * interval
    run year month day interval slots clamp excluded =
      run year month day interval k clamp excluded ++
      run (year + shift / 12) (shift % 12 + 1) day interval (slots - k) clamp excluded := by
  intro shift
  have ranges : List.range slots = List.range k ++
      (List.range (slots - k)).map (fun i => k + i) :=
    (congrArg List.range (Nat.add_sub_of_le bound).symm).trans List.range_add
  unfold run
  rw [ranges, List.filterMap_append, List.filterMap_map]
  apply congrArg (List.append _)
  apply congrArg (fun f => (List.range (slots - k)).filterMap f)
  funext i
  have offset : month - 1 + (k + i) * interval =
      12 * (shift / 12) + (shift % 12 + i * interval) := by
    rw [Nat.add_mul]
    unfold shift
    omega
  simp only [Function.comp_apply, offset, Nat.mul_add_div (by decide : 12 > 0),
    Nat.mul_add_mod, Nat.add_assoc, Nat.add_sub_cancel]

-- Regression derived after scoring the blind claims.
theorem century (y : Nat) (hundred : y % 100 = 0) (exception : y % 400 ≠ 0) :
    run y 2 29 1 1 false [] = [] := by
  simp [run, List.range_succ, monthLength, hundred, exception]
