package blind

import "unicode/utf8"

func Match(pattern, name string) (bool, error) {
	ok := true
	for len(pattern) > 0 {
		star := pattern[0] == '*'
		for len(pattern) > 0 && pattern[0] == '*' {
			pattern = pattern[1:]
		}
		for {
			rest, tail, matched, err := span(pattern, name)
			if err != nil {
				return false, err
			}
			if matched && (rest != "" || tail == "") {
				pattern, name = rest, tail
				break
			}
			if !ok || !star || name == "" || name[0] == '/' {
				ok = false
				pattern = rest
				break
			}
			name = name[1:]
		}
	}
	return ok && name == "", nil
}

// Keep parsing after a mismatch so invalid syntax still wins.
func span(p, s string) (string, string, bool, error) {
	ok := true
	for p != "" && p[0] != '*' {
		c := p[0]
		p = p[1:]
		if s == "" {
			ok = false
		}
		switch c {
		case '?':
			if ok {
				_, n := utf8.DecodeRuneInString(s)
				ok = s[0] != '/'
				s = s[n:]
			}
		case '[':
			r, n := utf8.DecodeRuneInString(s)
			s = s[n:]
			invert := p != "" && p[0] == '^'
			if invert {
				p = p[1:]
			}
			found := false
			for {
				lo, valid := endpoint(&p)
				if !valid {
					return "", "", false, ErrBadPattern
				}
				hi := lo
				if p != "" && p[0] == '-' {
					p = p[1:]
					hi, valid = endpoint(&p)
					if !valid {
						return "", "", false, ErrBadPattern
					}
				}
				found = found || lo <= r && r <= hi
				if p != "" && p[0] == ']' {
					p = p[1:]
					break
				}
			}
			ok = ok && found != invert
		default:
			if c == '\\' {
				if p == "" {
					return "", "", false, ErrBadPattern
				}
				c, p = p[0], p[1:]
			}
			if ok {
				ok = s[0] == c
				s = s[1:]
			}
		}
	}
	return p, s, ok, nil
}

func endpoint(p *string) (rune, bool) {
	s := *p
	if s == "" || s[0] == '-' || s[0] == ']' {
		return 0, false
	}
	if s[0] == '\\' {
		s = s[1:]
	}
	r, n := utf8.DecodeRuneInString(s)
	*p = s[n:]
	return r, n > 0 && !(r == utf8.RuneError && n == 1)
}
