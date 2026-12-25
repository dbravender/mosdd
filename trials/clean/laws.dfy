// @mutate Clean = ""
type Parts = seq<string>

predicate Name(x: string) {
  x != "" && x != "." && x != ".."
}

predicate Normal(root: bool, xs: Parts) {
  xs == [] ||
  (var prev := xs[..|xs|-1];
   var x := xs[|xs|-1];
   Normal(root,prev) && (Name(x) ||
     (x == ".." && !root && (prev == [] || prev[|prev|-1] == ".."))))
}

function {:isolate_assertions} Step(root: bool, xs: Parts, x: string): Parts
  ensures Normal(root,xs) ==> Normal(root,Step(root,xs,x))
  ensures '/' !in x && (forall y :: y in xs ==> '/' !in y) ==>
    (forall y :: y in Step(root,xs,x) ==> '/' !in y)
{
  if x == "" || x == "." then xs
  else if x == ".." && xs != [] && xs[|xs|-1] != ".." then xs[..|xs|-1]
  else if x == ".." && root then xs
  else (assert (xs + [x])[..|xs|] == xs; xs + [x])
}

// @spec:normal @spec:resume @spec:appendName
function Normalize(root: bool, xs: Parts): Parts
  ensures Normal(root, Normalize(root,xs))
  ensures (forall y :: y in xs ==> '/' !in y) ==>
    (forall y :: y in Normalize(root,xs) ==> '/' !in y)
{
  if xs == [] then [] else Step(root,Normalize(root,xs[..|xs|-1]),xs[|xs|-1])
}

lemma normal(root: bool, xs: Parts)
  ensures Normal(root,Normalize(root,xs))
{}

lemma Replay(root: bool, xs: Parts)
  requires Normal(root,xs)
  ensures Normalize(root,xs) == xs
{
  if xs != [] {
    var prev := xs[..|xs|-1];
    Replay(root,prev);
    assert xs == prev + [xs[|xs|-1]];
  }
}

lemma Extend(root: bool, xs: Parts, x: string)
  ensures Normalize(root,xs + [x]) == Step(root,Normalize(root,xs),x)
{
  assert (xs + [x])[..|xs|] == xs;
}

lemma {:induction false} SamePrefix(root: bool, xs: Parts, zs: Parts, ys: Parts)
  requires Normalize(root,xs) == Normalize(root,zs)
  ensures Normalize(root,zs + ys) == Normalize(root,xs + ys)
{
  if ys == [] { assert xs + ys == xs && zs + ys == zs; }
  else {
    var n := |ys|-1;
    SamePrefix(root,xs,zs,ys[..n]);
    assert ys == ys[..n] + [ys[n]];
    assert xs + ys == (xs + ys[..n]) + [ys[n]];
    assert zs + ys == (zs + ys[..n]) + [ys[n]];
    Extend(root,xs + ys[..n],ys[n]);
    Extend(root,zs + ys[..n],ys[n]);
  }
}

lemma resume(root: bool, xs: Parts, ys: Parts)
  ensures Normalize(root,Normalize(root,xs) + ys) == Normalize(root,xs + ys)
{
  Replay(root,Normalize(root,xs));
  SamePrefix(root,xs,Normalize(root,xs),ys);
}

lemma appendName(root: bool, xs: Parts, x: string)
  requires Name(x)
  ensures Normalize(root,xs + [x]) == Normalize(root,xs) + [x]
  ensures Normalize(root,xs + [x,".."]) == Normalize(root,xs)
{
  assert (xs + [x])[..|xs|] == xs;
  assert (xs + [x,".."])[..|xs|+1] == xs + [x];
  var ys := Normalize(root,xs);
  assert (ys + [x])[..|ys|] == ys;
}

// Split at the first slash. Skip empty segments.
function First(s: string): nat
  ensures First(s) <= |s|
  ensures First(s) < |s| ==> s[First(s)] == '/'
  ensures '/' !in s[..First(s)]
{
  if s == "" || s[0] == '/' then 0 else
  assert s[..1+First(s[1..])] == [s[0]] + s[1..][..First(s[1..])];
  1 + First(s[1..])
}

function Split(s: string): Parts
  ensures forall x :: x in Split(s) ==> '/' !in x
{
  var n := First(s);
  (if n == 0 then [] else [s[..n]]) +
    (if n == |s| then [] else Split(s[n+1..]))
}

function Join(xs: Parts): string {
  if xs == [] then "" else if |xs| == 1 then xs[0]
  else xs[0] + "/" + Join(xs[1..])
}

predicate Root(s: string) { s != "" && s[0] == '/' }

function Render(root: bool, xs: Parts): string {
  if root then "/" + Join(xs) else if xs == [] then "." else Join(xs)
}

// @spec:bridge @spec:rendered @spec:stable
function Clean(s: string): string {
  Render(Root(s),Normalize(Root(s),Split(s)))
}

predicate Segments(xs: Parts) {
  forall x :: x in xs ==> x != "" && '/' !in x
}

lemma Valid(root: bool, xs: Parts)
  requires Normal(root,xs) && (forall x :: x in xs ==> '/' !in x)
  ensures Segments(xs)
{
  if xs != [] {
    Valid(root,xs[..|xs|-1]);
    assert xs == xs[..|xs|-1] + [xs[|xs|-1]];
  }
}

lemma RoundTrip(xs: Parts)
  requires Segments(xs)
  ensures Split(Join(xs)) == xs
  ensures xs != [] ==> Join(xs) != "" && !Root(Join(xs))
{
  if xs != [] {
    var x := xs[0];
    var s := Join(xs);
    assert x in xs;
    assert s[..|x|] == x;
    if First(s) < |x| { assert s[First(s)] in x; }
    if |xs| == 1 { assert xs == [x]; }
    else {
      assert s[|x|] == '/';
      if First(s) > |x| { assert s[|x|] in s[..First(s)]; }
      assert s[|x|+1..] == Join(xs[1..]);
      RoundTrip(xs[1..]);
      assert xs == [x] + xs[1..];
    }
  }
}

lemma rendered(s: string)
  ensures Clean(s) != "" && Root(Clean(s)) == Root(s)
{
  var xs := Normalize(Root(s),Split(s));
  Valid(Root(s),xs);
  RoundTrip(xs);
}

lemma stable(s: string)
  ensures Clean(Clean(s)) == Clean(s)
{
  var r := Root(s);
  var xs := Normalize(r,Split(s));
  rendered(s);
  Valid(r,xs);
  Replay(r,xs);
  RoundTrip(xs);
  if r {
    assert Clean(s)[1..] == Join(xs);
    assert First(Clean(s)) == 0;
    assert Split(Clean(s)) == xs;
  } else if xs == [] {
    assert First(".") == 1;
    assert "."[..1] == ".";
    assert Split(".") == ["."];
    assert Normalize(false,["."]) == [];
  }
}
