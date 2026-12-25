// @spec:preservation
// @mutate LostClause = was && guarantee
predicate LostClause(was: bool, current: bool, guarantee: bool, precondition: bool)
  ensures LostClause(was,current,guarantee,precondition) <==>
    (was && !current && guarantee) || (current && !was && precondition)
{
  was != current && (if was then guarantee else precondition)
}

lemma preservation(was: bool, current: bool)
  ensures LostClause(was,current,true,false) <==> was && !current
  ensures LostClause(was,current,false,true) <==> current && !was
{}

// @mutate Removed = false
predicate Removed(was: bool, current: bool)
  ensures Removed(was,current) <==> was && !current
{
  was && !current
}
