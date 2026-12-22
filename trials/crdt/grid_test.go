package trial

import (
	"fmt"
	"slices"
	"strings"
	"testing"
	"trials/internal/grid"
)

// @spec:insert @spec:delete @spec:visit @spec:emit
func TestGrid(t *testing.T) {
	var g grid.Grid
	add := func(es []Event) {
		var b strings.Builder
		for _, e := range es {
			fmt.Fprint(&b, e.ID, " ", e.After, " ", e.Value, " ")
		}
		input := slices.Clone(es)
		g.Add(b.String(), Reference(es), Candidate(input))
		if !slices.Equal(input, es) {
			t.Fatalf("candidate changed events: %v became %v", es, input)
		}
	}
	var visit func([]Event)
	visit = func(es []Event) {
		add(es)
		if len(es) == 4 {
			return
		}
		for _, e := range []Event{{1, 0, 65}, {2, 0, 66}, {2, 1, 66}, {3, 0, 67}, {3, 1, 67}, {3, 2, 67}, {0, 1, 0}, {0, 2, 0}, {0, 3, 0}} {
			visit(append(es, e))
		}
	}
	visit(nil)
	add([]Event{{1, 2, 65}, {2, 1, 66}})
	add([]Event{{1, 0, 90}, {1, 0, 65}})
	g.Check(t, 7383, `
def triples : List Nat → List (Nat × Nat × Nat)
  | a :: b :: c :: xs => (a,b,c) :: triples xs
  | _ => []
def applyRow xs := run (triples xs)
`)
}
