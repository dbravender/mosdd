// @mutate Run = r
// Element equality only. Go tests separately compare nilness and storage.
type Lines = seq<nat>
datatype Edit = Edit(start: nat, end: nat, text: Lines)

function Common(a: Lines, b: Lines, suffix: bool): nat
  ensures Common(a,b,suffix) <= |a| && Common(a,b,suffix) <= |b|
{
  if a == [] || b == [] then 0
  else if suffix then
    (if a[|a|-1] == b[|b|-1] then 1 + Common(a[..|a|-1],b[..|b|-1],true) else 0)
  else if a[0] == b[0] then 1 + Common(a[1..],b[1..],false) else 0
}

function Diff(base: Lines, branch: Lines): Edit
  ensures Diff(base,branch).start <= Diff(base,branch).end <= |base|
  ensures 0 !in branch ==> 0 !in Diff(base,branch).text
{
  var i := Common(base,branch,false);
  var n := Common(base[i..],branch[i..],true);
  Edit(i,|base|-n,branch[i..|branch|-n])
}

function Conflict(l: Lines, r: Lines): Lines {
  [0] + l + [0] + r + [0]
}

function Combine(b: Lines, x: Edit, y: Edit): Lines
  requires x.start <= x.end <= y.start <= y.end <= |b|
  ensures 0 !in b && 0 !in x.text && 0 !in y.text ==> 0 !in Combine(b,x,y)
{
  b[..x.start] + x.text + b[x.end..y.start] + y.text + b[y.end..]
}

// @spec:unchangedRight @spec:branchExchange
function Run(b: Lines, l: Lines, r: Lines): Lines {
  if l == r || r == b then l else if l == b then r else
  var x, y := Diff(b,l), Diff(b,r);
  if x.start < y.start && x.end <= y.start then Combine(b,x,y)
  else if y.start < x.start && y.end <= x.start then Combine(b,y,x)
  else Conflict(l,r)
}

lemma unchangedRight(b: Lines, l: Lines, r: Lines)
  requires r == b
  ensures Run(b,l,r) == l
{}

lemma branchExchange(b: Lines, l: Lines, r: Lines)
  requires b != l && b != r && l != r
  requires 0 !in b && 0 !in l && 0 !in r
  ensures (Run(b,l,r) == Run(b,r,l) && 0 !in Run(b,l,r)) ||
          (Run(b,l,r) == [0] + l + [0] + r + [0] && Run(b,r,l) == [0] + r + [0] + l + [0])
{}
