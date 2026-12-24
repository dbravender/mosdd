// @mutate Run = []
datatype Event = Event(id: nat, after: nat, value: nat)

predicate Before(a: Event, b: Event) {
  a.id < b.id || (a.id == b.id &&
    (a.after < b.after || (a.after == b.after && a.value <= b.value)))
}

lemma Minimum(es: set<Event>)
  requires es != {}
  ensures exists e :: e in es && forall x :: x in es ==> Before(e,x)
{
  var e: Event;
  var a :| a in es;
  var rest := es - {a};
  assert es == rest + {a};
  if rest == {} { e := a; }
  else {
    Minimum(rest);
    var b :| b in rest && forall x :: x in rest ==> Before(b,x);
    e := if Before(a,b) then a else b;
    forall x | x in es
      ensures Before(e,x)
    {
      if x != a { assert Before(b,x); }
    }
  }
  assert e in es && forall x :: x in es ==> Before(e,x);
}

// Take the least ID, breaking ties by (After, Value), then drop all other copies.
function Nodes(es: set<Event>): seq<Event> {
  if es == {} then [] else
  Minimum(es);
  var e :| e in es && forall x :: x in es ==> Before(e,x);
  var rest := set x | x in es && x.id != e.id;
  [e] + Nodes(rest)
}

function Visit(nodes: seq<Event>, parent: nat, depth: nat, todo: seq<Event>): seq<Event>
  decreases depth, |todo|
{
  if depth == 0 || todo == [] then [] else
  var e := todo[0];
  var rest := Visit(nodes,parent,depth,todo[1..]);
  if e.after == parent then [e] + Visit(nodes,e.id,depth-1,nodes) + rest else rest
}

function Visible(xs: seq<Event>, dead: set<nat>): seq<Event> {
  if xs == [] then [] else
  (if xs[0].id in dead then [] else [xs[0]]) + Visible(xs[1..],dead)
}

// @spec:eventPermutation @spec:hideOnlyTarget
function Pairs(xs: seq<Event>): seq<Event> {
  var nodes := Nodes(set e | e in xs && e.id != 0);
  var dead := set e | e in xs && e.id == 0 :: e.after;
  Visible(Visit(nodes,0,|nodes|,nodes),dead)
}

function Encode(xs: seq<Event>): seq<nat> {
  if xs == [] then [] else [xs[0].id,xs[0].value] + Encode(xs[1..])
}

function Run(xs: seq<Event>): seq<nat> {
  Encode(Pairs(xs))
}

lemma eventPermutation(xs: seq<Event>, ys: seq<Event>)
  requires multiset(xs) == multiset(ys)
  ensures Run(xs) == Run(ys)
{
  forall e: Event
    ensures e in xs <==> e in ys
  {
    assert multiset(xs)[e] == multiset(ys)[e];
  }
  assert (set e | e in xs && e.id != 0) == (set e | e in ys && e.id != 0);
  assert (set e | e in xs && e.id == 0 :: e.after) == (set e | e in ys && e.id == 0 :: e.after);
}

lemma Filter(xs: seq<Event>, dead: set<nat>, k: nat)
  ensures Visible(xs,dead + {k}) == Visible(Visible(xs,dead),{k})
{
  if xs != [] {
    Filter(xs[1..],dead,k);
    var tail := Visible(xs[1..],dead);
    var head := xs[0];
    assert ([head] + tail)[1..] == tail;
    assert [] + tail == tail;
    if head.id in dead {
      assert Visible(xs,dead) == tail;
    } else {
      assert Visible(xs,dead) == [head] + tail;
      assert Visible([head] + tail,{k}) ==
        (if head.id == k then [] else [head]) + Visible(tail,{k});
    }
  }
}

// State deletion independently of the traversal and visibility implementation.
ghost function Without(xs: seq<Event>, k: nat): seq<nat> {
  if xs == [] then [] else
  (if xs[0].id == k then [] else [xs[0].id,xs[0].value]) + Without(xs[1..],k)
}

lemma RemovePair(xs: seq<Event>, k: nat)
  ensures Encode(Visible(xs,{k})) == Without(xs,k)
{
  if xs != [] {
    RemovePair(xs[1..],k);
    var ys := Visible(xs[1..],{k});
    assert [] + ys == ys && ([xs[0]] + ys)[1..] == ys;
    if xs[0].id == k { assert [] + Without(xs[1..],k) == Without(xs[1..],k); }
  }
}

lemma hideOnlyTarget(xs: seq<Event>, k: nat)
  requires k > 0
  ensures Run(xs) == Encode(Pairs(xs))
  ensures Run(xs + [Event(0,k,0)]) == Without(Pairs(xs),k)
{
  var ys := xs + [Event(0,k,0)];
  var live := set e | e in xs && e.id != 0;
  var dead := set e | e in xs && e.id == 0 :: e.after;
  assert live == (set e | e in ys && e.id != 0);
  assert dead + {k} == (set e | e in ys && e.id == 0 :: e.after);
  var nodes := Nodes(live);
  Filter(Visit(nodes,0,|nodes|,nodes),dead,k);
  RemovePair(Pairs(xs),k);
}
