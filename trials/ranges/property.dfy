// @mutate Payload = []
// @spec:rangesInclusiveLength
function Payload(file: seq<bv8>, start: nat, last: nat): seq<bv8>
  requires start < |file| && start <= last
{
  var end := if last < |file| then last else |file| - 1;
  file[start..end + 1]
}

lemma rangesInclusiveLength(file: seq<bv8>, start: nat, last: nat)
  requires start < |file| && start <= last
  ensures |Payload(file, start, last)| == (if last + 1 < |file| then last + 1 else |file|) - start
{}

method {:test} Examples() {
  expect Payload([5,6,7],1,1) == [6] && Payload([5,6,7],1,9) == [6,7];
}
