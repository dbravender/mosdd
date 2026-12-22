package blind

import "unicode/utf8"

func UnquoteChar(s string, quote byte) (value rune, multibyte bool, tail string, err error) {
	if len(s) == 0 {
		return 0, false, "", ErrSyntax
	}
	c := s[0]
	if c >= utf8.RuneSelf {
		r, n := utf8.DecodeRuneInString(s)
		return r, true, s[n:], nil
	}
	if c == quote && (c == '\'' || c == '"') {
		return 0, false, "", ErrSyntax
	}
	if c != '\\' {
		return rune(c), false, s[1:], nil
	}
	if len(s) < 2 {
		return 0, false, "", ErrSyntax
	}

	c = s[1]
	tail = s[2:]
	base, count := 16, 0
	switch c {
	case '\'', '"':
		if c != quote {
			return 0, false, "", ErrSyntax
		}
		value = rune(c)
	case '\\':
		value = '\\'
	case 'a':
		value = '\a'
	case 'b':
		value = '\b'
	case 'f':
		value = '\f'
	case 'n':
		value = '\n'
	case 'r':
		value = '\r'
	case 't':
		value = '\t'
	case 'v':
		value = '\v'
	case '0', '1', '2', '3', '4', '5', '6', '7':
		base, count = 8, 3
		tail = s[1:]
	case 'x':
		count = 2
	case 'u':
		count, multibyte = 4, true
	case 'U':
		count, multibyte = 8, true
	default:
		return 0, false, "", ErrSyntax
	}
	if len(tail) < count {
		return 0, false, "", ErrSyntax
	}
	for i := 0; i < count; i++ {
		d := tail[i]
		switch {
		case '0' <= d && d <= '9':
			d -= '0'
		case 'a' <= d && d <= 'f':
			d = d - 'a' + 10
		case 'A' <= d && d <= 'F':
			d = d - 'A' + 10
		default:
			return 0, false, "", ErrSyntax
		}
		if int(d) >= base {
			return 0, false, "", ErrSyntax
		}
		value = value*rune(base) + rune(d)
	}
	if !utf8.ValidRune(value) || (!multibyte && value > 255) {
		return 0, false, "", ErrSyntax
	}
	return value, multibyte, tail[count:], nil
}
