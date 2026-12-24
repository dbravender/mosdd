// @mutate Normalize = xs
datatype Part = Name(id: nat) | Dot | Parent

predicate Ordered(xs: seq<Part>) {
  (forall x :: x in xs ==> !x.Dot?) &&
  (forall i,j :: 0 <= i < j < |xs| && xs[j].Parent? ==> xs[i].Parent?)
}

// @spec:cleanParentPrefix
function Normalize(xs: seq<Part>): seq<Part>
  ensures Ordered(Normalize(xs))
{
  if xs == [] then [] else
  var ys := Normalize(xs[..|xs|-1]);
  var x := xs[|xs|-1];
  if x.Dot? then ys
  else if x.Parent? && ys != [] && ys[|ys|-1].Name? then ys[..|ys|-1]
  else ys + [x]
}

lemma cleanParentPrefix(xs: seq<Part>)
  ensures forall i,j :: 0 <= i < j < |Normalize(xs)| && Normalize(xs)[i].Name? ==> !Normalize(xs)[j].Parent?
{}

method {:test} Examples() {
  expect Normalize([Parent, Dot, Name(1), Parent, Name(2)]) == [Parent, Name(2)];
}
