// @mutate Choose = plain
datatype Option<T> = None | Some(value: T)

// Some(None) means filename* was present but decoding failed.
// @spec:attachmentSinglePriority
function Choose(plain: Option<string>, encoded: Option<Option<string>>, numbered: Option<string>): Option<string> {
  if encoded.Some? then (if encoded.value.Some? then encoded.value else plain)
  else if numbered.Some? then numbered else plain
}

lemma attachmentSinglePriority(plain: Option<string>, decoded: Option<string>, numbered: Option<string>)
  ensures Choose(plain, Some(decoded), numbered) == (if decoded.None? then plain else decoded)
{}

method {:test} Examples() {
  expect Choose(Some("plain"), Some(Some("")), Some("parts")) == Some("");
  expect Choose(Some("plain"), Some(None), Some("parts")) == Some("plain");
  expect Choose(None, None, Some("parts")) == Some("parts");
}
