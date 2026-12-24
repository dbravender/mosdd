// @mutate Offset = 0
// Successful suffix requests after parsing.
// @spec:suffixBound
function Offset(size: nat, requested: nat): nat {
  if requested > size then 0 else size - requested
}

lemma suffixBound(size: nat, requested: nat)
  ensures Offset(size, requested) <= size
  ensures Offset(size, requested) + (if requested < size then requested else size) == size
{}

method {:test} Examples() {
  expect Offset(5,0) == 5 && Offset(5,2) == 3 && Offset(5,8) == 0;
}
