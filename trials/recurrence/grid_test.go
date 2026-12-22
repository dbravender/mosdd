package trial

import (
	"fmt"
	"slices"
	"strings"
	"testing"
	"trials/internal/grid"
)

// @spec:months @spec:day @spec:exclude @spec:dates
func TestGrid(t *testing.T) {
	var g grid.Grid
	for _, y := range []int{1900, 2000, 2023, 2024} {
		var ends []int
		for i := 1; i <= 12; i++ {
			ends = append(ends, 10000*y+i*100+31)
		}
		for m := 1; m <= 12; m++ {
			for d := 28; d <= 31; d++ {
				for _, k := range []int{1, 2, 12} {
					for flag := range 2 {
						for _, ex := range [][]int{nil, {y*10000 + 228, y*10000 + 229}, ends} {
							row := fmt.Sprintf("%d %d %d %d %d %s", y, m, d, k, flag, strings.Trim(fmt.Sprint(ex), "[]"))
							input := slices.Clone(ex)
							g.Add(row, Reference(y, m, d, k, 14, flag == 1, ex), Candidate(y, m, d, k, 14, flag == 1, input))
							if !slices.Equal(input, ex) {
								t.Fatalf("candidate changed exclusions: %v became %v", ex, input)
							}
						}
					}
				}
			}
		}
	}
	g.Check(t, 3456, `
def applyRow : List Nat → List Nat
  | y :: m :: d :: k :: flag :: xs => run y m d k 14 (flag == 1) xs
  | _ => []
`)
}
