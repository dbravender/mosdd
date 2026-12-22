package trial

import (
	"fmt"
	"slices"
	"strings"
	"testing"
	"trials/internal/grid"
)

// @spec:copy @spec:edit @spec:combine @spec:conflict
func TestGrid(t *testing.T) {
	var g grid.Grid
	docs := [][]int{nil}
	for i := 1; i < 8; i++ {
		for _, n := range []int{1, 2} {
			docs = append(docs, append([]int{n}, docs[i-1]...))
		}
	}
	for _, b := range docs {
		for _, l := range docs {
			for _, r := range docs {
				row := fmt.Sprint(len(b), " ", len(l), " ", b, " ", l, " ", r)
				base, left, right := slices.Clone(b), slices.Clone(l), slices.Clone(r)
				got := Candidate(base, left, right)
				g.Add(strings.NewReplacer("[", "", "]", "").Replace(row), Reference(b, l, r), got)
				for i := range got {
					got[i] = -1
				}
				if !slices.Equal(base, b) || !slices.Equal(left, l) || !slices.Equal(right, r) {
					t.Fatalf("candidate modified or returned input storage: %s", row)
				}
			}
		}
	}
	g.Check(t, 3375, `
def applyRow : List Nat → List Nat
  | n :: m :: xs => run (xs.take n) ((xs.drop n).take m) (xs.drop (n+m))
  | _ => []
`)
}

func TestEmptyClone(t *testing.T) {
	for _, empty := range [][]int{nil, {}} {
		for _, got := range [][]int{Candidate(nil, empty, nil), Candidate([]int{1}, []int{1}, empty)} {
			if len(got) != 0 || (got == nil) != (empty == nil) {
				t.Fatalf("clone of %#v returned %#v", empty, got)
			}
		}
	}
}
