package trial

import (
	"path"
	"unicode/utf8"
)

var ErrBadPattern = path.ErrBadPattern

// A term returns bytes consumed, or zero for no match. A nil term is a star.
type term func(string) int

func Match(pattern, name string) (bool, error) {
	var terms []term
	for len(pattern) > 0 {
		c := pattern[0]
		pattern = pattern[1:]
		switch c {
		case '*':
			terms = append(terms, nil)
		case '?':
			terms = append(terms, func(s string) int {
				if s[0] == '/' {
					return 0
				}
				_, n := utf8.DecodeRuneInString(s)
				return n
			})
		case '[':
			match, rest := class(pattern)
			if match == nil {
				return false, ErrBadPattern
			}
			terms = append(terms, match)
			pattern = rest
		default:
			if c == '\\' {
				if pattern == "" {
					return false, ErrBadPattern
				}
				c, pattern = pattern[0], pattern[1:]
			}
			terms = append(terms, func(s string) int {
				if s[0] == c {
					return 1
				}
				return 0
			})
		}
	}

	// Only the most recent star can move. Older choices are committed.
	pos, retry, start := 0, -1, 0
	for i := 0; ; {
		if i == len(terms) {
			if pos == len(name) {
				return true, nil
			}
		} else if terms[i] == nil {
			i++
			retry, start = i, pos
			continue
		} else if pos < len(name) {
			if size := terms[i](name[pos:]); size > 0 {
				pos += size
				i++
				continue
			}
		}
		if retry < 0 || start == len(name) || name[start] == '/' {
			return false, nil
		}
		start++
		i, pos = retry, start
	}
}

func class(s string) (term, string) {
	inverted := len(s) > 0 && s[0] == '^'
	if inverted {
		s = s[1:]
	}
	endpoint := func() rune {
		if s == "" || s[0] == '-' || s[0] == ']' {
			return -1
		}
		if s[0] == '\\' {
			s = s[1:]
		}
		r, n := utf8.DecodeRuneInString(s)
		if r == utf8.RuneError && n < 2 {
			return -1
		}
		s = s[n:]
		return r
	}
	var ranges [][2]rune
	for len(s) > 0 && s[0] != ']' {
		lo := endpoint()
		hi := lo
		if len(s) > 0 && s[0] == '-' {
			s = s[1:]
			hi = endpoint()
		}
		if lo < 0 || hi < 0 {
			return nil, ""
		}
		ranges = append(ranges, [2]rune{lo, hi})
	}
	if s == "" || len(ranges) == 0 {
		return nil, ""
	}
	return func(input string) int {
		r, n := utf8.DecodeRuneInString(input)
		for _, span := range ranges {
			if span[0] <= r && r <= span[1] {
				if inverted {
					return 0
				}
				return n
			}
		}
		if inverted {
			return n
		}
		return 0
	}, s[1:]
}
