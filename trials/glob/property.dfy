// @mutate Match = true
// ASCII literals, '?' and '*'. Span returns the two unconsumed suffixes.
datatype Result = Miss | Hit(pattern: string, tail: string)

function Span(p: string, s: string): Result
  ensures Span(p,s).Hit? ==> |Span(p,s).pattern| <= |p|
  ensures Span(p,s).Hit? && p != "" && p[0] != '*' ==> |Span(p,s).pattern| < |p|
  ensures Span(p,s).Hit? && '/' !in p ==> '/' !in Span(p,s).pattern
  ensures Span(p,s).Hit? && '/' !in p && '/' in s ==> '/' in Span(p,s).tail
{
  if p == "" || p[0] == '*' then Hit(p,s)
  else if s == "" || (if p[0] == '?' then s[0] == '/' else p[0] != s[0]) then Miss
  else
    assert s == [s[0]] + s[1..];
    Span(p[1..],s[1..])
}

// @spec:globRejectSlash
function Match(p: string, s: string, star: bool): bool
  ensures '/' !in p && '/' in s ==> !Match(p,s,star)
  decreases |p|, |s|
{
  if p != "" && p[0] == '*' then Match(p[1..],s,true)
  else
    var r := Span(p,s);
    if r.Hit? && r.pattern != "" then Match(r.pattern,r.tail,false)
    else if r.Hit? && r.tail == "" then true
    else if star && s != "" && s[0] != '/' then
      (assert s == [s[0]] + s[1..]; Match(p,s[1..],true))
    else false
}

lemma globRejectSlash(p: string, s: string)
  requires '/' !in p && '/' in s
  ensures !Match(p,s,false)
{}

method {:test} Examples() {
  expect Match("*?", "ab", false) && !Match("*?", "a/b", false);
  expect Match("a**b", "aab", false) && !Match("a?b", "ab", false);
}
