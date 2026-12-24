// @mutate Escape = xs
// Inside the quoted field in CRLF mode.
// @spec:csvPayloadLength
function Escape(xs: seq<bv8>): seq<bv8> {
  if xs == [] then [] else
  var tail := Escape(xs[1..]);
  if xs[0] == 13 then tail else if xs[0] == 10 then [13,10] + tail
  else if xs[0] == 34 then [34,34] + tail else [xs[0]] + tail
}

function Count(xs: seq<bv8>, b: bv8): nat {
  if xs == [] then 0 else (if xs[0] == b then 1 else 0) + Count(xs[1..], b)
}

lemma csvPayloadLength(xs: seq<bv8>)
  ensures |Escape(xs)| == |xs| - Count(xs, 13) + Count(xs, 10) + Count(xs, 34)
{
  if xs != [] {
    csvPayloadLength(xs[1..]);
  }
}

method {:test} Examples() {
  expect Escape([34,13,65,10]) == [34,34,65,13,10];
}
