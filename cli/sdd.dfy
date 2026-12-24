// @mutate Clean = true
// @mutate Clean = false
// @mutate Visit = 0
// @mutate MissingSource = !linked && !frozen
// @mutate TestGap = 0
// @mutate Witness = failed
// @mutate RuleLoss = !present

// @spec:globalDrift @spec:restored
predicate Clean(was: bool, now: bool, same: bool)
  ensures Clean(was, now, same) <==> (!was && !now) || (was && now && same)
{
  was == now && (!was || same)
}

type Snapshot = map<string, string>

ghost predicate SameAt(a: Snapshot, b: Snapshot, p: string) {
  Clean(p in a, p in b, p in a && p in b && a[p] == b[p])
}

lemma globalDrift(verified: Snapshot, current: Snapshot, policy: string)
  requires (policy in verified) != (policy in current) ||
           (policy in verified && policy in current && verified[policy] != current[policy])
  ensures !SameAt(verified, current, policy)
  ensures verified != current
{}

lemma restored(verified: Snapshot, current: Snapshot)
  requires verified.Keys == current.Keys
  requires forall path :: path in verified ==> verified[path] == current[path]
  ensures verified == current
  ensures forall p: string :: SameAt(verified, current, p)
{}

// @spec:cycleSafety
function Visit(done: bool, pending: bool): bv8
  ensures Visit(done, pending) == 0 <==> !done && !pending
  ensures Visit(done, pending) == 1 <==> done
  ensures Visit(done, pending) == 2 <==> pending && !done
{
  if done then 1 else if pending then 2 else 0
}

lemma cycleSafety(pending: bool)
  ensures Visit(false, pending) == (if pending then 2 else 0)
{}

// @spec:coverageSafety
predicate MissingSource(inv: bool, frozen: bool, linked: bool)
  ensures !MissingSource(inv, frozen, linked) <==> linked || (frozen && !inv)
{
  !linked && (inv || !frozen)
}

function TestGap(inv: bool, linked: bool, shared: bool): bv8
  ensures TestGap(inv, linked, shared) == 0 <==> inv || (linked && !shared)
  ensures TestGap(inv, linked, shared) == 1 <==> !inv && !linked
  ensures TestGap(inv, linked, shared) == 2 <==> !inv && linked && shared
{
  if inv then 0 else if !linked then 1 else if shared then 2 else 0
}

lemma coverageSafety(frozen: bool)
  ensures MissingSource(true, frozen, false)
  ensures TestGap(false, false, false) != 0 && TestGap(false, true, true) != 0
{}

// @spec:mutationSafety
predicate Witness(target: bool, named: bool, failed: bool, related: bool)
  ensures Witness(target, named, failed, related) <==> (target || named) && failed && related
{
  failed && related && (target || named)
}

lemma mutationSafety(target: bool, named: bool, failed: bool, related: bool)
  requires Witness(target, named, failed, related)
  ensures failed && related && (target || named)
{}

// @spec:reviewSafety
predicate RuleLoss(present: bool, inv: bool, same: bool)
  ensures !RuleLoss(present, inv, same) <==> present && (!inv || same)
{
  !present || (inv && !same)
}

lemma reviewSafety(inv: bool, same: bool)
  ensures RuleLoss(false, inv, same)
  ensures RuleLoss(true, true, false)
{}
