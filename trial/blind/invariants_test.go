package blind

import (
	"bytes"
	"os/exec"
	"strings"
	"testing"
)

// @spec:bridge
func TestTranslation(t *testing.T) {
	var input, want bytes.Buffer
	var paths []string
	var visit func([]string)
	visit = func(parts []string) {
		p := strings.Join(parts, "/")
		got := Clean(p)
		root := strings.HasPrefix(p, "/")
		if Clean(got) != got || root != strings.HasPrefix(got, "/") || got == "" {
			t.Fatalf("unstable or wrong root: %q -> %q", p, got)
		}
		ordinary := false
		if got != "." && got != "/" {
			for _, x := range strings.Split(strings.TrimPrefix(got, "/"), "/") {
				switch x {
				case "", ".":
					t.Fatalf("noncanonical %q", got)
				case "..":
					if root || ordinary {
						t.Fatalf("unresolved parent in %q", got)
					}
				default:
					ordinary = true
				}
			}
		}
		// Resume at each slash, preserving root even when the prefix has no components.
		for i := range p {
			if p[i] != '/' {
				continue
			}
			prefix := p[:i]
			if i == 0 {
				prefix = "/"
			}
			if Clean(Clean(prefix)+p[i:]) != got {
				t.Fatalf("resume failed on %q at %d", p, i)
			}
		}
		paths = append(paths, p)
		// Lean strings require UTF-8. Map FF to a distinct ordinary name absent from this grid.
		input.WriteString(strings.ReplaceAll(p, "\xff", "~") + "\n")
		want.WriteString(strings.ReplaceAll(got, "\xff", "~") + "\n")
		if len(parts) < 6 {
			for _, s := range []string{"", ".", "..", "...", "a", "\\", "\xff"} {
				visit(append(parts, s))
			}
		}
	}
	visit(nil)
	cmd := exec.Command("lean", "-DwarningAsError=true", "--run", "../invariants/clean.lean")
	cmd.Stdin = &input
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("Lean: %v %s", err, out)
	}
	if !bytes.Equal(out, want.Bytes()) {
		lines := strings.Split(string(out), "\n")
		for i, line := range strings.Split(want.String(), "\n") {
			if i >= len(lines) || lines[i] != line {
				t.Fatalf("translation mismatch at row %d, input %q", i, paths[min(i, len(paths)-1)])
			}
		}
		t.Fatal("extra Lean output")
	}
	t.Logf("%d translated paths agreed", len(paths))
}
