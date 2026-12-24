// @mutate Decode = Invalid
// Bytes after the fixed backslash and x, quote zero.
datatype Result = Invalid | Decoded(value: nat, rest: seq<bv8>)

function Digit(b: bv8): int {
  var n := b as int;
  if 48 <= n <= 57 then n - 48
  else if 65 <= n <= 70 then n - 55
  else if 97 <= n <= 102 then n - 87
  else -1
}

// @spec:unquoteHexTail
function Decode(tail: seq<bv8>): Result
  ensures Decode(tail).Decoded? <==> |tail| >= 2 && Digit(tail[0]) >= 0 && Digit(tail[1]) >= 0
{
  if |tail| < 2 || Digit(tail[0]) < 0 || Digit(tail[1]) < 0 then Invalid
  else Decoded(16 * Digit(tail[0]) + Digit(tail[1]), tail[2..])
}

lemma unquoteHexTail(tail: seq<bv8>)
  ensures Decode(tail).Decoded? ==> |tail| >= 2 && Decode(tail).rest == tail[2..]
{}

method {:test} Examples() {
  expect Decode([52,49,33]) == Decoded(65,[33]);
  expect Decode([97,70]) == Decoded(175,[]);
  expect Decode([48]).Invalid? && Decode([48,71]).Invalid?;
}
