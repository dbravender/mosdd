package blind

import "unicode/utf8"

func Match(pattern, name string) (bool, error) {
	for len(pattern) > 0 {
		star := false
		for len(pattern) > 0 && pattern[0] == '*' {
			star = true
			pattern = pattern[1:]
		}
		i := 0
		inClass := false
	scan:
		for i < len(pattern) {
			switch pattern[i] {
			case '\\':
				if i+1 < len(pattern) {
					i++
				}
			case '[':
				inClass = true
			case ']':
				inClass = false
			case '*':
				if !inClass {
					break scan
				}
			}
			i++
		}
		chunk := pattern[:i]
		pattern = pattern[i:]
		for {
			rest, ok, err := matchChunk(chunk, name)
			if err != nil {
				return false, err
			}
			if ok && (len(pattern) > 0 || len(rest) == 0) {
				name = rest
				break
			}
			if !star || len(name) == 0 || name[0] == '/' {
				for len(pattern) > 0 {
					_, _, err := matchChunk(pattern, "")
					if err != nil {
						return false, err
					}
					break
				}
				return false, nil
			}
			name = name[1:]
		}
	}
	return len(name) == 0, nil
}

func matchChunk(chunk, name string) (string, bool, error) {
	ok := true
	for len(chunk) > 0 {
		if len(name) == 0 {
			ok = false
		}
		switch chunk[0] {
		case '?':
			if ok {
				ok = name[0] != '/'
				_, n := utf8.DecodeRuneInString(name)
				name = name[n:]
			}
			chunk = chunk[1:]
		case '[':
			r, n := utf8.DecodeRuneInString(name)
			name = name[n:]
			chunk = chunk[1:]
			negate := len(chunk) > 0 && chunk[0] == '^'
			if negate {
				chunk = chunk[1:]
			}
			found := false
			for {
				lo, rest, err := classRune(chunk)
				if err != nil {
					return "", false, err
				}
				chunk = rest
				hi := lo
				if chunk[0] == '-' {
					hi, chunk, err = classRune(chunk[1:])
					if err != nil {
						return "", false, err
					}
				}
				if lo <= r && r <= hi {
					found = true
				}
				if chunk[0] == ']' {
					chunk = chunk[1:]
					break
				}
			}
			ok = ok && found != negate
		default:
			if chunk[0] == '\\' {
				chunk = chunk[1:]
				if len(chunk) == 0 {
					return "", false, ErrBadPattern
				}
			}
			if ok {
				ok = name[0] == chunk[0]
				name = name[1:]
			}
			chunk = chunk[1:]
		}
	}
	return name, ok, nil
}

func classRune(s string) (rune, string, error) {
	if len(s) == 0 || s[0] == '-' || s[0] == ']' {
		return 0, "", ErrBadPattern
	}
	if s[0] == '\\' {
		s = s[1:]
	}
	r, n := utf8.DecodeRuneInString(s)
	if n == len(s) || (r == utf8.RuneError && n == 1) {
		return 0, "", ErrBadPattern
	}
	return r, s[n:], nil
}
