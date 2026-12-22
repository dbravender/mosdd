package trial

import "sort"

// Positive IDs identify insertions. ID zero denotes a deletion targeting After.
// Values are Unicode code points. Return the visible IDs and their values.
type Event struct{ ID, After, Value int }

func Reference(events []Event) []int {
	nodes := map[int]Event{}
	dead := map[int]bool{}
	for _, e := range events {
		if e.ID == 0 {
			dead[e.After] = true
			continue
		}
		old, ok := nodes[e.ID]
		if !ok || e.After < old.After || e.After == old.After && e.Value < old.Value {
			nodes[e.ID] = e
		}
	}
	children := map[int][]int{}
	for _, e := range nodes {
		children[e.After] = append(children[e.After], e.ID)
	}
	var out []int
	var visit func(int)
	visit = func(id int) {
		ids := children[id]
		sort.Ints(ids)
		for _, child := range ids {
			if !dead[child] {
				out = append(out, child, nodes[child].Value)
			}
			visit(child)
		}
	}
	visit(0)
	return out
}
