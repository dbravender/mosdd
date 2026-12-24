// @mutate Escape = xs
// Inside the quoted field in CRLF mode.
// @spec:noBareCR
function Escape(xs: seq<bv8>): seq<bv8> {
  if xs == [] then [] else
  var tail := Escape(xs[1..]);
  if xs[0] == 13 then tail else if xs[0] == 10 then [13,10] + tail
  else if xs[0] == 34 then [34,34] + tail else [xs[0]] + tail
}

predicate Paired(xs: seq<bv8>) {
  xs == [] || ((xs[0] != 13 || (|xs| >= 2 && xs[1] == 10)) && Paired(xs[1..]))
}

lemma noBareCR(xs: seq<bv8>)
  ensures Paired(Escape(xs))
{
  if xs != [] {
    noBareCR(xs[1..]);
    var ys := Escape(xs[1..]);
    if xs[0] == 13 { return; }
    assert Paired([10] + ys) by { assert ([10] + ys)[1..] == ys; }
    assert Paired([34] + ys) by { assert ([34] + ys)[1..] == ys; }
    assert ([13,10] + ys)[1..] == [10] + ys;
    assert Paired([13,10] + ys);
    assert ([34,34] + ys)[1..] == [34] + ys;
    assert Paired([34,34] + ys);
    assert ([xs[0]] + ys)[1..] == ys;
  }
}

method {:test} Examples() {
  expect Escape([65,13,10,34,66]) == [65,13,10,34,34,66];
  expect Escape([13,10,10,13]) == [13,10,13,10];
}
