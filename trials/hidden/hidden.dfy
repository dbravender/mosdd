// @mutate At = []
// A path either puts the next card in bucket b or tries the next bucket.
// Shared subtrees represent equal remaining pools and capacities.
type Cards = seq<nat>
type Caps = seq<nat>
type Voids = seq<set<nat>>
datatype Tree = Dead | Done | Fork(b: nat, take: Tree, skip: Tree, total: nat)

// @spec:sampling
function Size(t: Tree): nat {
  if t.Dead? then 0 else if t.Done? then 1 else t.total
}

// @spec:sampling @spec:bias
function Join(b: nat, take: Tree, skip: Tree): Tree {
  Fork(b, take, skip, Size(take) + Size(skip))
}

// @spec:voids
function Can(card: nat, c: Caps, v: Voids, b: nat): bool {
  b < |c| && c[b] > 0 && (b >= |v| || card / 10 !in v[b])
}

// @spec:voids
function Use(c: Caps, b: nat): Caps
  requires b < |c| && c[b] > 0
{
  c[b := c[b] - 1]
}

// @spec:voids @spec:sampling
ghost function Plan(cards: Cards, c: Caps, v: Voids, b: nat): Tree
  decreases |cards|, |c| - b
{
  if cards == [] then (if forall n :: n in c ==> n == 0 then Done else Dead)
  else if b >= |c| then Dead
  else Join(b, if Can(cards[0],c,v,b) then Plan(cards[1..],Use(c,b),v,0) else Dead,
            Plan(cards,c,v,b+1))
}

type Memo = map<(Cards,Caps),Tree>

// @spec:sampling
ghost predicate Valid(m: Memo, v: Voids) {
  forall k :: k in m ==> m[k] == Plan(k.0,k.1,v,0)
}

// Partition by remaining depth so an immutable map update copies only one layer.
// @spec:voids @spec:sampling
method Build(cards: Cards, c: Caps, v: Voids, b: nat, memo: array<Memo>) returns (t: Tree)
  requires |cards| < memo.Length
  requires forall i :: 0 <= i < memo.Length ==> Valid(memo[i],v)
  modifies memo
  ensures t == Plan(cards,c,v,b)
  ensures forall i :: 0 <= i < memo.Length ==> Valid(memo[i],v)
  decreases |cards|, |c| - b
{
  var layer := |cards|;
  var key := (cards,c);
  if cards == [] {
    t := if forall n :: n in c ==> n == 0 then Done else Dead;
  } else if b >= |c| {
    t := Dead;
  } else if b == 0 && key in memo[layer] {
    t := memo[layer][key];
  } else {
    var take := Dead;
    if Can(cards[0],c,v,b) {
      take := Build(cards[1..],Use(c,b),v,0,memo);
    }
    var skip := Build(cards,c,v,b+1,memo);
    t := Join(b,take,skip);
    if b == 0 {
      var m := memo[layer][key := t];
      assert Valid(m,v);
      memo[layer] := m;
    }
  }
}

// @spec:sampling
method Prepare(cards: Cards, c: Caps, v: Voids) returns (t: Tree)
  ensures t == Plan(cards,c,v,0)
{
  var memo := new Memo[|cards|+1](i => map[]);
  t := Build(cards,c,v,0,memo);
}

// @spec:sampling @spec:bias @spec:sound @spec:unique @spec:complete
function At(t: Tree, r: nat): seq<nat> {
  if !t.Fork? then []
  else if r < Size(t.take) then [t.b] + At(t.take,r)
  else At(t.skip,r - Size(t.take))
}

// Specify legality independently of branch counts and search order.
// @spec:voids
ghost predicate Legal(cards: Cards, c: Caps, v: Voids, xs: seq<nat>) {
  if cards == [] then xs == [] && (forall i :: 0 <= i < |c| ==> c[i] == 0)
  else xs != [] && (var i := xs[0];
    i < |c| && c[i] > 0 && (i < |v| ==> cards[0] / 10 !in v[i]) &&
    Legal(cards[1..],c[i := c[i]-1],v,xs[1..]))
}

ghost function Index(t: Tree, xs: seq<nat>): nat {
  if !t.Fork? || xs == [] then 0
  else if xs[0] == t.b then Index(t.take,xs[1..])
  else Size(t.take) + Index(t.skip,xs)
}

lemma sound(cards: Cards, c: Caps, v: Voids, b: nat, r: nat)
  requires r < Size(Plan(cards,c,v,b))
  ensures var t := Plan(cards,c,v,b); var xs := At(t,r);
    Legal(cards,c,v,xs) && (xs != [] ==> xs[0] >= b) && Index(t,xs) == r
  decreases |cards|, |c| - b
{
  var t := Plan(cards,c,v,b);
  if cards == [] {
    assert forall i :: 0 <= i < |c| ==> c[i] in c;
  } else {
    assert b < |c| && t.Fork?;
    if r < Size(t.take) {
      assert Can(cards[0],c,v,b);
      sound(cards[1..],Use(c,b),v,0,r);
      assert At(t,r)[1..] == At(t.take,r);
    } else {
      sound(cards,c,v,b+1,r-Size(t.take));
    }
  }
}

lemma unique(cards: Cards, c: Caps, v: Voids, r: nat, s: nat)
  requires r < Size(Plan(cards,c,v,0)) && s < Size(Plan(cards,c,v,0))
  ensures At(Plan(cards,c,v,0),r) == At(Plan(cards,c,v,0),s) ==> r == s
{
  sound(cards,c,v,0,r);
  sound(cards,c,v,0,s);
}

lemma complete(cards: Cards, c: Caps, v: Voids, b: nat, xs: seq<nat>)
  requires Legal(cards,c,v,xs) && (xs != [] ==> xs[0] >= b)
  ensures var t := Plan(cards,c,v,b); Index(t,xs) < Size(t) && At(t,Index(t,xs)) == xs
  decreases |cards|, |c| - b
{
  var t := Plan(cards,c,v,b);
  if cards == [] {
    assert forall n :: n in c ==> n == 0;
  } else {
    assert b < |c| && t.Fork?;
    if xs[0] == b {
      complete(cards[1..],Use(c,b),v,0,xs[1..]);
      assert xs == [b] + xs[1..];
    } else {
      complete(cards,c,v,b+1,xs);
    }
  }
}
