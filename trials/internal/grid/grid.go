// Package grid compares each candidate and its independently translated model with a reference.
package grid

import (
	"bytes"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

type Grid struct {
	rows, expected []string
	misses         int
	nilDiff        int
}

func (g *Grid) Add(input string, want, got []int) {
	if (want == nil) != (got == nil) {
		g.nilDiff++
	}
	if !slices.Equal(want, got) {
		if g.misses == 0 {
			fmt.Printf("first candidate mismatch %q: want %v got %v\n", input, want, got)
		}
		g.misses++
	}
	g.rows = append(g.rows, input)
	g.expected = append(g.expected, strings.ReplaceAll(fmt.Sprint(want), " ", ", "))
}

// A blank line represents a single empty list. EOF terminates the stream.
func (g *Grid) Check(t *testing.T, count int, adapter string) {
	t.Helper()
	if len(g.rows) != count {
		t.Fatalf("%d rows; expected %d", len(g.rows), count)
	}
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	model, err := os.ReadFile(filepath.Base(dir) + ".lean")
	if err != nil {
		t.Fatal(err)
	}
	program := string(model) + "\n" + adapter + `
def main : IO Unit := do
  let input ← IO.getStdin
  repeat
    let line ← input.getLine
    if line.isEmpty then break
    let values := ((line.dropRight 1).splitOn " ").filterMap String.toNat?
    IO.println (applyRow values)
`
	path := filepath.Join(t.TempDir(), "Check.lean")
	if err := os.WriteFile(path, []byte(program), 0600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("lean", "-DwarningAsError=true", "--run", path)
	cmd.Stdin = strings.NewReader(strings.Join(g.rows, "\n") + "\n")
	data, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("%v: %s", err, data)
	}
	lines := bytes.Split(bytes.TrimSuffix(data, []byte("\n")), []byte("\n"))
	if len(lines) != count {
		t.Fatalf("got %d Lean rows", len(lines))
	}
	bad := 0
	for i, want := range g.expected {
		if string(lines[i]) != want {
			if bad == 0 {
				t.Errorf("first translation mismatch %q: want %s got %s", g.rows[i], want, lines[i])
			}
			bad++
		}
	}
	if g.nilDiff > 0 {
		t.Errorf("%d nil versus empty differences", g.nilDiff)
	}
	t.Logf("%d inputs, %d candidate mismatches, %d Lean mismatches", count, g.misses, bad)
	if g.misses != 0 {
		t.Fail()
	}
}
