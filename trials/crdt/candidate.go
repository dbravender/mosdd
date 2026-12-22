package trial

import "sort"

func Candidate(events []Event) []int {
	insertions := make(map[int]Event)
	hidden := make(map[int]bool)
	for _, e := range events {
		if e.ID == 0 {
			hidden[e.After] = true
			continue
		}
		old, ok := insertions[e.ID]
		if !ok || e.After < old.After || e.After == old.After && e.Value < old.Value {
			insertions[e.ID] = e
		}
	}
	children := make(map[int][]int)
	for id, e := range insertions {
		children[e.After] = append(children[e.After], id)
	}
	var result []int
	var visit func(int)
	visit = func(parent int) {
		sort.Ints(children[parent])
		for _, id := range children[parent] {
			if !hidden[id] {
				result = append(result, id, insertions[id].Value)
			}
			visit(id)
		}
	}
	visit(0)
	return result
}
