package trial

import (
	"path"
	"testing"
)

// Compare both the decision and the kind of error with the installed Go library.
func compare(t *testing.T, p, n string) {
	want, e := path.Match(p, n)
	got, err := Match(p, n)
	if got != want || err != e {
		t.Errorf("pattern %q name %q: got (%v,%v), want (%v,%v)", p, n, got, err, want, e)
	}
}

func TestBoundaries(t *testing.T) {
	// @spec:choice The star can leave two UTF-8 continuation bytes for the question marks.
	if ok, err := Match("*??", "界"); !ok || err != nil {
		t.Errorf("expected a byte-split match, got %v, %v", ok, err)
	}
	for _, pair := range [][2]string{
		// @spec:whole
		{"", ""}, {"A", "a"}, {"a/b", "a//b"}, {`\*`, "*"}, {"\xff", "\xff"},
		// @spec:wild
		{"?", "界"}, {"?", "/"}, {"**", "a/b"}, {"?", "\xff"},
		// @spec:choice
		{"*a", "aa"}, {"*?*?", "é"}, {"*[^x]*b", "a/b"},
		// @spec:class
		{"[/]", "/"}, {"[^a]", "/"}, {"[z-a]", "z"}, {"[α-ω]", "β"}, {`[\-\]]`, "]"}, {"[*?]", "*"},
		// @spec:syntax
		{"x*[", "a"}, {"a\\", "b"}, {"[]", ""}, {"[a-]", "a"}, {"[\xff]", "a"}, {"[�]", "\xff"},
	} {
		compare(t, pair[0], pair[1])
	}
}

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
func TestGrid(t *testing.T) {
	patterns := words([]string{"a", "/", "?", "*", "[", "]", "^", "-", "\\", "é"}, 4)
	names := words([]string{"a", "/", "*", "é", "界", "\xff"}, 2)
	for _, p := range patterns {
		for _, n := range names {
			compare(t, p, n)
		}
	}
	t.Logf("%d patterns x %d names = %d cases", len(patterns), len(names), len(patterns)*len(names))
}
