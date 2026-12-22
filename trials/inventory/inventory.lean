-- One day of quality changes for ordinary and Conjured items only.
-- sellIn is the starting value. conjured covers "Conjured" and the "Conjured " prefix.
def run (sellIn : Int) (quality : Nat) (conjured : Bool) : Nat :=
  let decay := if conjured then 2 else 1
  let quality := quality - decay
  if sellIn - 1 < 0 then quality - decay else quality

#guard run 1 5 false == 4
#guard run 0 5 true == 1
#guard run (-1) 1 true == 0

theorem doubleStartingQuality (q : Nat) (s : Int) :
    run s (2 * q) true = 2 * run s q false := by
  simp [run]
  split <;> omega
