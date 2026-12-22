package blind

import (
	"path"
	"strings"
	"testing"
)

// @spec:parts @spec:parent @spec:root
func TestCleanGrid(t *testing.T) {
	total, bad := 0, 0
	var visit func([]string)
	visit = func(parts []string) {
		p := strings.Join(parts, "/")
		total++
		if got, want := Clean(p), path.Clean(p); got != want {
			if bad == 0 {
				t.Errorf("Clean(%q)=%q want %q", p, got, want)
			}
			bad++
		}
		if len(parts) < 6 {
			for _, s := range []string{"", ".", "..", "...", "a", "\\", "\xff"} {
				visit(append(parts, s))
			}
		}
	}
	visit(nil)
	t.Logf("%d comparisons, %d mismatches", total, bad)
}
