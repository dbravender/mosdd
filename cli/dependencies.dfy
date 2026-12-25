newtype {:compile false} {:nativeType "ulong"} Cursor = x: int | 0 <= x < 0x10000000000000000

// @spec:dependencyOrder
// Visit returns 0 for unseen, 1 for completed, 2 for active. The end cursor closes this frame.
// @mutate NextDependency = (n,1)
function NextDependency(start: Cursor, n: Cursor, state: Cursor -> bv8): (Cursor,bv8)
  requires start <= n
  ensures start <= NextDependency(start,n,state).0 <= n
  ensures forall k: Cursor :: start <= k < NextDependency(start,n,state).0 ==> state(k) == 1
  ensures NextDependency(start,n,state).0 == n <==> NextDependency(start,n,state).1 == 1
  ensures NextDependency(start,n,state).0 < n ==>
    state(NextDependency(start,n,state).0) != 1 &&
    NextDependency(start,n,state).1 == state(NextDependency(start,n,state).0)
  decreases n-start
{
  if start == n then (n,1)
  else if state(start) == 1 then NextDependency(start+1,n,state)
  else (start,state(start))
}

lemma dependencyOrder(start: Cursor, n: Cursor, state: Cursor -> bv8)
  requires start <= n
  ensures NextDependency(start,n,state).1 == 1 <==> (forall k: Cursor :: start <= k < n ==> state(k) == 1)
{
  var i := NextDependency(start,n,state).0;
  if i < n { assert state(i) != 1; }
}
