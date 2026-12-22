package trial

import "slices"

func Candidate(base, left, right []int) []int {
	if slices.Equal(left, right) || slices.Equal(right, base) {
		return slices.Clone(left)
	}
	if slices.Equal(left, base) {
		return slices.Clone(right)
	}
	type edit struct {
		start, end int
		lines      []int
	}
	diff := func(branch []int) edit {
		start, end, stop := 0, len(base), len(branch)
		for start < end && start < stop && base[start] == branch[start] {
			start++
		}
		for end > start && stop > start && base[end-1] == branch[stop-1] {
			end--
			stop--
		}
		return edit{start, end, branch[start:stop]}
	}
	a, b := diff(left), diff(right)
	if a.start > b.start {
		a, b = b, a
	}
	if a.start == b.start || a.end > b.start {
		result := append([]int{0}, left...)
		result = append(result, 0)
		result = append(result, right...)
		return append(result, 0)
	}
	result := append([]int(nil), base[:a.start]...)
	result = append(result, a.lines...)
	result = append(result, base[a.end:b.start]...)
	result = append(result, b.lines...)
	return append(result, base[b.end:]...)
}
