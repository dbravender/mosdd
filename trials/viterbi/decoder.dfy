// @mutate Score = 0
// The state indices are 0 through last. Costs are total on this range.
type Row = nat -> nat
type Moves = (nat,nat) -> nat

function Best(last: nat, f: Row): nat
  ensures Best(last,f) <= last
{
  if last == 0 then 0 else
  var j := Best(last-1,f);
  if f(j) <= f(last) then j else last
}

lemma BestLe(last: nat, f: Row, i: nat)
  requires i <= last
  ensures f(Best(last,f)) <= f(i)
{
  if i < last { BestLe(last-1,f,i); }
}

function Charge(move: Moves, prev: int, i: nat, row: Row): nat {
  row(i) + (if prev < 0 then 0 else move(prev,i))
}

// @spec:lowerBound @spec:attained @spec:bridge
function Score(last: nat, move: Moves, rows: seq<Row>, prev: int): nat
  decreases |rows|
{
  if rows == [] then 0 else
  var f := (i: nat) => Charge(move,prev,i,rows[0]) + Score(last,move,rows[1..],i);
  f(Best(last,f))
}

ghost predicate Route(last: nat, move: Moves, rows: seq<Row>, prev: int, path: seq<nat>, cost: nat)
  decreases |rows|
{
  if rows == [] then path == [] && cost == 0 else
  path != [] && path[0] <= last &&
  (var c := rows[0](path[0]) + (if prev < 0 then 0 else move(prev,path[0]));
   cost >= c && Route(last,move,rows[1..],path[0],path[1..],cost-c))
}

lemma lowerBound(last: nat, move: Moves, rows: seq<Row>, prev: int, path: seq<nat>, cost: nat)
  requires Route(last,move,rows,prev,path,cost)
  ensures Score(last,move,rows,prev) <= cost
  decreases |rows|
{
  if rows != [] {
    var i := path[0];
    lowerBound(last,move,rows[1..],i,path[1..],cost-Charge(move,prev,i,rows[0]));
    var f := (j: nat) => Charge(move,prev,j,rows[0]) + Score(last,move,rows[1..],j);
    BestLe(last,f,i);
  }
}

lemma attained(last: nat, move: Moves, rows: seq<Row>, prev: int) returns (path: seq<nat>)
  ensures Route(last,move,rows,prev,path,Score(last,move,rows,prev))
  decreases |rows|
{
  if rows == [] { path := []; }
  else {
    var f := (j: nat) => Charge(move,prev,j,rows[0]) + Score(last,move,rows[1..],j);
    var i := Best(last,f);
    var tail := attained(last,move,rows[1..],i);
    path := [i] + tail;
    assert path[1..] == tail;
  }
}
