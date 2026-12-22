package blind

import (
	"path"
	"testing"
)

var ErrBadPattern = path.ErrBadPattern

func words(alphabet []string, depth int) []string {
	out := []string{""}
	if depth > 0 {
		for _, tail := range words(alphabet, depth-1) {
			for _, head := range alphabet {
				out = append(out, head+tail)
			}
		}
	}
	return out
}

// @spec:whole @spec:wild @spec:choice @spec:class @spec:syntax
func compareGrid(t *testing.T, patterns []string) {
	names := words([]string{"a", "/", "*", "é", "界", "\xff"}, 2)
	bad := 0
	for _, p := range patterns {
		for _, n := range names {
			a, e := Match(p, n)
			b, f := path.Match(p, n)
			if a != b || e != f {
				if bad == 0 {
					t.Errorf("%q vs %q got (%t,%v), want (%t,%v)", p, n, a, e, b, f)
				}
				bad++
			}
		}
	}
	t.Logf("%d comparisons, %d mismatches", len(patterns)*len(names), bad)
}
func TestGrid(t *testing.T) {
	compareGrid(t, words([]string{"a", "/", "?", "*", "[", "]", "^", "-", "\\", "é"}, 4))
}
func TestStress(t *testing.T) {
	compareGrid(t, words([]string{"a", "/", "?", "*", "[^a]", "[/]", "[a-z]", "\\*"}, 5))
}
