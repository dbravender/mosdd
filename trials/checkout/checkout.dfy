// @mutate Sets = xs[0]
// One total per distinct bundle member, including zero for missing members.
// @spec:addCompleteSets @spec:completeCount
function Sets(xs: seq<nat>): nat
  requires |xs| > 0
  ensures Sets(xs) in xs
  ensures forall n :: n in xs ==> Sets(xs) <= n
{
  if |xs| == 1 then xs[0] else
  assert xs == [xs[0]] + xs[1..];
  var tail := Sets(xs[1..]);
  if xs[0] < tail then xs[0] else tail
}

lemma completeCount(xs: seq<nat>)
  requires |xs| >= 2
  ensures Sets(xs) in xs && forall n :: n in xs ==> Sets(xs) <= n
{}

function Add(xs: seq<nat>, k: nat): seq<nat>
  ensures |Add(xs, k)| == |xs|
  ensures forall i :: 0 <= i < |xs| ==> Add(xs, k)[i] == xs[i] + k
{
  seq(|xs|, i requires 0 <= i < |xs| => xs[i] + k)
}

lemma addCompleteSets(xs: seq<nat>, k: nat)
  requires |xs| >= 2
  ensures Sets(Add(xs, k)) == Sets(xs) + k
{
  var ys := Add(xs, k);
  var i :| 0 <= i < |xs| && xs[i] == Sets(xs);
  var j :| 0 <= j < |ys| && ys[j] == Sets(ys);
  assert ys[i] in ys && xs[j] in xs;
}
