newtype {:compile false} {:nativeType "ulong"} Offset = x: int | 0 <= x < 0x10000000000000000

// @spec:projection
// @mutate Selected = full || local
predicate Selected(full: bool, declared: bool, spec: bool, local: bool)
  ensures Selected(full,declared,spec,local) <==> full || declared || (local && spec)
{
  full || declared || (spec && local)
}

lemma projection(spec: bool, local: bool)
  ensures Selected(false,true,spec,local)
  ensures Selected(false,false,spec,local) <==> local && spec
{}

// @spec:canonicalRow
// @mutate Hex = 48 <= b <= 57 || 65 <= b <= 70 || 97 <= b <= 102
predicate Hex(b: bv8)
  ensures Hex(b) <==> 48 <= b <= 57 || 97 <= b <= 102
{
  48 <= b <= 57 || 97 <= b <= 102
}

// At a component boundary reject the empty name, "." and "..".
// @mutate Component = i < n
predicate Component(i: Offset, n: Offset, at: Offset -> bv8)
  requires i <= n
  ensures Component(i,n,at) <==>
    i < n && at(i) != 47 &&
    !(at(i) == 46 && (i+1 == n || at(i+1) == 47 ||
      (at(i+1) == 46 && (i+2 == n || at(i+2) == 47))))
{
  i < n && at(i) != 47 &&
    (at(i) != 46 || (i+1 < n && at(i+1) != 47 &&
      (at(i+1) != 46 || (i+2 < n && at(i+2) != 47))))
}

// @mutate SafeByte = at(i) != 47 || Component(i+1,n,at)
predicate SafeByte(i: Offset, n: Offset, at: Offset -> bv8)
  requires i < n
  ensures SafeByte(i,n,at) <==>
    at(i) != 0 && at(i) != 13 && (at(i) == 47 ==> Component(i+1,n,at))
{
  at(i) != 0 && at(i) != 13 && (at(i) != 47 || Component(i+1,n,at))
}

method ValidRow(width: Offset, expected: Offset, hash: Offset -> bv8,
                n: Offset, path: Offset -> bv8, reserved: bool, increasing: bool) returns (valid: bool)
  ensures valid <==>
    !reserved && increasing && width == expected && (width == 40 || width == 64) &&
    (forall k: Offset :: k < width ==> Hex(hash(k))) &&
    Component(0,n,path) && (forall k: Offset :: k < n ==> SafeByte(k,n,path))
{
  if reserved || !increasing || width != expected || (width != 40 && width != 64) || !Component(0,n,path) {
    return false;
  }
  var i: Offset := 0;
  while i < width
    invariant i <= width
    invariant forall k: Offset :: k < i ==> Hex(hash(k))
    decreases width-i
  {
    if !Hex(hash(i)) { return false; }
    i := i+1;
  }
  i := 0;
  while i < n
    invariant i <= n
    invariant forall k: Offset :: k < i ==> SafeByte(k,n,path)
    decreases n-i
  {
    if !SafeByte(i,n,path) { return false; }
    i := i+1;
  }
  return true;
}

lemma canonicalRow(i: Offset, n: Offset, path: Offset -> bv8)
  requires i < n && path(i) == 47 && SafeByte(i,n,path)
  ensures i+1 < n && path(i+1) != 47
  ensures path(i+1) == 46 ==> i+2 < n && path(i+2) != 47
  ensures path(i+1) == 46 && path(i+2) == 46 ==> i+3 < n && path(i+3) != 47
{}
