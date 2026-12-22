package blind

import "unicode/utf8"

type interval struct {
	lo, hi rune
}

type token struct {
	kind byte
	lit  byte
	neg  bool
	set  []interval
}

func endpoint(s string) (rune, string, error) {
	if len(s) == 0 || s[0] == '-' || s[0] == ']' {
		return 0, s, Invalid
	}
	if s[0] == '\\' {
		s = s[1:]
	}
	r, n := utf8.DecodeRuneInString(s)
	if r == utf8.RuneError && n < 2 {
		return 0, s, Invalid
	}
	return r, s[n:], nil
}

func Accept(pattern, name string) (bool, error) {
	var tokens []token
	for len(pattern) > 0 {
		t := token{kind: pattern[0]}
		pattern = pattern[1:]
		switch t.kind {
		case '*', '?':
		case '[':
			if len(pattern) > 0 && pattern[0] == '^' {
				t.neg = true
				pattern = pattern[1:]
			}
			for {
				lo, rest, err := endpoint(pattern)
				if err != nil {
					return false, err
				}
				hi := lo
				pattern = rest
				if len(pattern) > 0 && pattern[0] == '-' {
					hi, pattern, err = endpoint(pattern[1:])
					if err != nil {
						return false, err
					}
				}
				t.set = append(t.set, interval{lo, hi})
				if len(pattern) > 0 && pattern[0] == ']' {
					pattern = pattern[1:]
					break
				}
			}
		case '\\':
			if len(pattern) == 0 {
				return false, Invalid
			}
			t.lit = pattern[0]
			pattern = pattern[1:]
		default:
			t.lit = t.kind
		}
		tokens = append(tokens, t)
	}

	i, j, retry, start := 0, 0, -1, 0
	for {
		if i == len(tokens) && j == len(name) {
			return true, nil
		}
		if i < len(tokens) && tokens[i].kind == '*' {
			i++
			retry, start = i, j
			continue
		}
		if i < len(tokens) && j < len(name) {
			t := tokens[i]
			ok, width := false, 1
			switch t.kind {
			case '?':
				ok = name[j] != '/'
				_, width = utf8.DecodeRuneInString(name[j:])
			case '[':
				r, n := utf8.DecodeRuneInString(name[j:])
				width = n
				for _, span := range t.set {
					if span.lo <= r && r <= span.hi {
						ok = true
						break
					}
				}
				ok = ok != t.neg
			default:
				ok = name[j] == t.lit
			}
			if ok {
				i++
				j += width
				continue
			}
		}
		if retry < 0 || start == len(name) || name[start] == '/' {
			return false, nil
		}
		start++
		i, j = retry, start
	}
}
