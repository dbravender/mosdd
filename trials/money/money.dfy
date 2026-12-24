// @mutate Allocate = if payment.cents < 0 || count <= 0 then Invalid else Allocated([payment])
datatype Currency = CAD | USD
datatype Money = Money(cents: int, currency: Currency)
datatype Allocation = Invalid | Allocated(shares: seq<Money>)

// @spec:invalid @spec:examples @spec:conserved @spec:ordered @spec:fair
function Allocate(payment: Money, count: int): Allocation
  ensures Allocate(payment,count).Invalid? <==> payment.cents < 0 || count <= 0
{
  if payment.cents < 0 || count <= 0 then Invalid else
  var base, extra := payment.cents / count, payment.cents % count;
  Allocated(seq(count, i => Money(if i < extra then base + 1 else base, payment.currency)))
}

ghost function Total(xs: seq<Money>): int {
  if xs == [] then 0 else Total(xs[..|xs|-1]) + xs[|xs|-1].cents
}

lemma ordered(p: Money, n: int)
  requires p.cents >= 0 && n > 0
  ensures Allocate(p,n).Allocated?
  ensures |Allocate(p,n).shares| == n
  ensures forall i :: 0 <= i < n ==>
    Allocate(p,n).shares[i] == Money(p.cents / n + (if i < p.cents % n then 1 else 0), p.currency)
{}

lemma Prefix(p: Money, n: int, k: nat)
  requires p.cents >= 0 && 0 <= k <= n && n > 0
  ensures Total(Allocate(p,n).shares[..k]) ==
    k * (p.cents / n) + (if k < p.cents % n then k else p.cents % n)
{
  ordered(p,n);
  if k > 0 {
    Prefix(p,n,k-1);
    var xs := Allocate(p,n).shares;
    assert xs[..k][..k-1] == xs[..k-1];
    assert xs[..k][k-1] == xs[k-1];
    assert k * (p.cents / n) == (k-1) * (p.cents / n) + p.cents / n;
  }
}

lemma conserved(p: Money, n: int)
  requires p.cents >= 0 && n > 0
  ensures Allocate(p,n).Allocated? && Total(Allocate(p,n).shares) == p.cents
{
  ordered(p,n);
  Prefix(p,n,n);
  assert Allocate(p,n).shares[..n] == Allocate(p,n).shares;
  assert p.cents == n * (p.cents / n) + p.cents % n;
}

lemma fair(p: Money, n: int, i: int, j: int)
  requires p.cents >= 0 && n > 0
  requires 0 <= i < n && 0 <= j < n
  ensures Allocate(p,n).Allocated? && |Allocate(p,n).shares| == n
  ensures 0 <= Allocate(p,n).shares[i].cents <= Allocate(p,n).shares[j].cents + 1
{
  ordered(p,n);
}

// @spec:invalid
// @spec:examples
method {:test} Examples() {
  expect Allocate(Money(-1,CAD), 2).Invalid?;
  expect Allocate(Money(1,USD), 0).Invalid?;
  expect Allocate(Money(1,CAD), -1).Invalid?;
  expect Allocate(Money(100,CAD), 3) == Allocated([Money(34,CAD), Money(33,CAD), Money(33,CAD)]);
  expect Allocate(Money(1,USD), 2) == Allocated([Money(1,USD), Money(0,USD)]);
  expect Allocate(Money(0,CAD), 1) == Allocated([Money(0,CAD)]);
  expect Allocate(Money(18446744073709551617,USD), 2) ==
    Allocated([Money(9223372036854775809,USD), Money(9223372036854775808,USD)]);
}
