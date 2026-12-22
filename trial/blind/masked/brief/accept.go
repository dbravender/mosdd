package blind

func Accept(pattern, name string) (bool, error) {
	p, n := []rune(pattern), []rune(name)
	dp := make([]bool, len(n)+1)
	dp[0] = true
	i := 0
	read := func(class bool) (rune, bool) {
		if i == len(p) || class && (p[i] == ']' || p[i] == '-') {
			return 0, false
		}
		if p[i] == '\\' {
			i++
			if i == len(p) {
				return 0, false
			}
		}
		i++
		return p[i-1], true
	}
	for i < len(p) {
		var match func(rune) bool
		switch p[i] {
		case '*':
			i++
			for j, r := range n {
				dp[j+1] = dp[j+1] || dp[j] && r != '/'
			}
			continue
		case '?':
			i++
			match = func(r rune) bool { return r != '/' }
		case '[':
			i++
			neg := i < len(p) && p[i] == '^'
			if neg {
				i++
			}
			var spans [][2]rune
			for {
				lo, ok := read(true)
				if !ok {
					return false, Invalid
				}
				hi := lo
				if i < len(p) && p[i] == '-' {
					i++
					hi, ok = read(true)
					if !ok {
						return false, Invalid
					}
				}
				spans = append(spans, [2]rune{lo, hi})
				if i < len(p) && p[i] == ']' {
					i++
					break
				}
			}
			match = func(r rune) bool {
				for _, span := range spans {
					if span[0] <= r && r <= span[1] {
						return !neg
					}
				}
				return neg
			}
		default:
			lit, ok := read(false)
			if !ok {
				return false, Invalid
			}
			match = func(r rune) bool { return r == lit }
		}
		for j := len(n); j > 0; j-- {
			dp[j] = dp[j-1] && match(n[j-1])
		}
		dp[0] = false
	}
	return dp[len(n)], nil
}
