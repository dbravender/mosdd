// @mutate MonthLength = 28
// Absolute zero-based month, with January of year y at 12*y.
// @spec:century @spec:leapCentury
function MonthLength(y: nat, m: nat): nat
  ensures 28 <= MonthLength(y, m) <= 31
{
  if m == 2 then
    (if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) then 29 else 28)
  else if m in {4,6,9,11} then 30 else 31
}

function Slot(t: nat, day: nat, clamp: bool, excluded: seq<int>): seq<nat> {
  var y, m := t / 12, t % 12 + 1;
  var last := MonthLength(y, m);
  var date := 10000*y + 100*m + (if day < last then day else last);
  if (day > last && !clamp) || date in excluded then [] else [date]
}

// @spec:slotPartition @spec:shortDayClamp
function Run(t: nat, day: nat, step: nat, slots: nat, clamp: bool, excluded: seq<int>): seq<nat>
  decreases slots
{
  if slots == 0 then [] else
  Slot(t, day, clamp, excluded) + Run(t + step, day, step, slots - 1, clamp, excluded)
}

lemma shortDayClamp(t: nat, d: nat, step: nat, n: nat, ex: seq<int>)
  requires 1 <= d <= 28
  ensures Run(t,d,step,n,true,ex) == Run(t,d,step,n,false,ex)
  decreases n
{
  if n > 0 {
    assert Slot(t,d,true,ex) == Slot(t,d,false,ex);
    shortDayClamp(t + step,d,step,n - 1,ex);
  }
}

lemma slotPartition(t: nat, d: nat, step: nat, n: nat, clamp: bool, ex: seq<int>, k: nat)
  requires k <= n
  ensures Run(t,d,step,n,clamp,ex) ==
    Run(t,d,step,k,clamp,ex) + Run(t + k*step,d,step,n-k,clamp,ex)
  decreases k
{
  if k > 0 {
    slotPartition(t + step,d,step,n-1,clamp,ex,k-1);
    assert t + step + (k-1)*step == t + k*step;
  }
}

lemma century(y: nat)
  requires y % 100 == 0 && y % 400 != 0
  ensures Run(12*y + 1,29,1,1,false,[]) == []
{}

lemma leapCentury(y: nat)
  requires y % 400 == 0
  ensures Run(12*y + 1,29,1,1,false,[]) == [10000*y + 229]
{}
