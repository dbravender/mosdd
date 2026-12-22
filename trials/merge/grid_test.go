package trial

import (
	"fmt"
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
				g.Add(strings.NewReplacer("[", "", "]", "").Replace(row), Reference(b, l, r), Candidate(b, l, r))
			}
		}
	}
	g.Check(t, 3375, `
def applyRow : List Nat → List Nat
  | n :: m :: xs => run (xs.take n) ((xs.drop n).take m) (xs.drop (n+m))
  | _ => []
`)
}
