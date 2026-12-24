// @mutate NextQuality = 0
// @spec:dailyDecay @spec:doubleStartingQuality
function NextQuality(q: nat, days: int, conjured: bool): nat
  ensures NextQuality(q, days, conjured) <= q
{
  var rate := if conjured then 2 else 1;
  var loss := if days <= 0 then 2 * rate else rate;
  if q < loss then 0 else q - loss
}

lemma doubleStartingQuality(q: nat, days: int)
  ensures NextQuality(2 * q, days, true) == 2 * NextQuality(q, days, false)
{}

lemma dailyDecay(q: nat, days: int, conjured: bool)
  ensures NextQuality(q, days, conjured) ==
    (var loss := if days <= 0 then (if conjured then 4 else 2) else (if conjured then 2 else 1);
     if q <= loss then 0 else q - loss)
{}
