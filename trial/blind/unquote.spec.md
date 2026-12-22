# UnquoteChar(s string, quote byte) (value rune, multibyte bool, tail string, err error)

Source: unquote.go
Test: unquote_test.go

- [unit] Decode one unit only, leaving the exact unused suffix and nil error. Raw ASCII returns its byte with flag false. A raw high byte starts one UTF-8 rune with flag true, including replacement for a single invalid byte.
- [quotes] A raw single or double quote matching quote is invalid. Backslash followed by either quote is valid only for the matching quote argument. Other quote arguments impose no raw delimiter.
- [escape] Backslash accepts backslash and the ASCII control escapes a b f n r t v. These and quoted delimiters have flag false.
- [number] Backslash accepts exactly three octal digits up to 255, or x plus two hex digits as bytes (false). Lowercase u plus four or uppercase U plus eight hex digits must encode a Unicode scalar (true even for ASCII). Hex digits allow either case. Leave extra digits in the suffix.
- [error] Empty input, short or unknown escapes and all invalid cases return (0, false, "", ErrSyntax).
