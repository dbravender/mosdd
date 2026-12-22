package trial

import "slices"

// Each positive integer denotes a line. Zero marks the start, divider and end of a conflict.
func Reference(base, left, right []int) []int {
	if slices.Equal(left, right) || slices.Equal(right, base) {
		return slices.Clone(left)
	}
	if slices.Equal(left, base) {
		return slices.Clone(right)
	}
	edit := func(branch []int) (int, int, []int) {
		start := 0
		for start < min(len(base), len(branch)) && base[start] == branch[start] {
			start++
		}
		n := 0
		for n < min(len(base), len(branch))-start && base[len(base)-1-n] == branch[len(branch)-1-n] {
			n++
		}
		return start, len(base) - n, branch[start : len(branch)-n]
	}
	a, b, x := edit(left)
	c, d, y := edit(right)
	if a > c {
		a, b, c, d, x, y = c, d, a, b, y, x
	}
	if b < c || b == c && a != c {
		return slices.Concat(base[:a], x, base[b:c], y, base[d:])
	}
	return slices.Concat([]int{0}, left, []int{0}, right, []int{0})
}
