// The Rust backend uses u64 directly. Omit the redundant boxed type declaration.
newtype {:compile false} {:nativeType "ulong"} Index = x: int | 0 <= x < 0x10000000000000000

// @spec:mergeProgress
// The comparison gives (old key smaller, new key smaller, values equal).
// @mutate MatchRow = !left && !right
predicate MatchRow(left: bool, right: bool, equal: bool)
  ensures MatchRow(left,right,equal) <==> !left && !right && equal
{
  !left && !right && equal
}

ghost predicate Matching(cmp: (Index, Index) -> (bool,bool,bool), i: Index, j: Index) {
  var (left,right,equal) := cmp(i,j);
  !left && !right && equal
}

ghost predicate PairAt(cmp: (Index, Index) -> (bool,bool,bool), a: Index, b: Index, k: Index)
  requires a as int + k as int < 0x10000000000000000 && b as int + k as int < 0x10000000000000000
{
  Matching(cmp,a+k,b+k)
}

method NextChange(a: Index, b: Index, n: Index, m: Index, cmp: (Index, Index) -> (bool,bool,bool))
    returns (i: Index, j: Index, takeOld: bool, takeNew: bool)
  requires a <= n && b <= m
  ensures a <= i <= n && b <= j <= m && i-a == j-b
  ensures forall k: Index :: k < i-a ==> PairAt(cmp,a,b,k)
  ensures takeOld ==> i < n
  ensures takeNew ==> j < m
  ensures takeOld || takeNew <==> i < n || j < m
  ensures i < n && j < m ==> !Matching(cmp,i,j)
  ensures i < n && j < m ==> (takeOld == (cmp(i,j).0 || !cmp(i,j).1) && takeNew == !cmp(i,j).0)
{
  i,j := a,b;
  while i < n && j < m
    invariant a <= i <= n && b <= j <= m && i-a == j-b
    invariant forall k: Index :: k < i-a ==> PairAt(cmp,a,b,k)
    decreases n-i
  {
    var (left,right,equal) := cmp(i,j);
    if !MatchRow(left,right,equal) {
      return i,j,left || !right,!left;
    }
    assert PairAt(cmp,a,b,i-a);
    i,j := i+1,j+1;
  }
  return i,j,i<n,j<m;
}

lemma mergeProgress(i: Index, j: Index, n: Index, m: Index, takeOld: bool, takeNew: bool)
  requires i <= n && j <= m && (i < n || j < m)
  requires takeOld || takeNew
  requires takeOld ==> i < n
  requires takeNew ==> j < m
  ensures (n as int-i as int) + (m as int-j as int) >
    (n as int - (if takeOld then i+1 else i) as int) + (m as int - (if takeNew then j+1 else j) as int)
{}
