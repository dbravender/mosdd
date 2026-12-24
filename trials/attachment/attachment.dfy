// @mutate Assemble = if xs == [] then "" else "x"
// Slots are already decoded. Present("") still consumes a slot.
datatype Slot = Missing | Present(text: string)

// @spec:gap
function Assemble(xs: seq<Slot>): string {
  if xs == [] || xs[0].Missing? then ""
  else xs[0].text + Assemble(xs[1..])
}

lemma gap(xs: seq<Slot>, ys: seq<Slot>)
  ensures Assemble(xs + [Missing] + ys) == Assemble(xs)
{
  if xs != [] {
    assert (xs + [Missing] + ys)[1..] == xs[1..] + [Missing] + ys;
    gap(xs[1..], ys);
  }
}

method {:test} Examples() {
  expect Assemble([Present("a"), Missing, Present("z")]) == "a";
  expect Assemble([Present(""), Present("b")]) == "b";
}
