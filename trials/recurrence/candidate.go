package trial

import "time"

func Candidate(year, month, day, interval, slots int, clamp bool, excluded []int) []int {
	skip := make(map[int]bool, len(excluded))
	for _, date := range excluded {
		skip[date] = true
	}
	var result []int
	for i := 0; i < slots; i++ {
		last := time.Date(year, time.Month(month+i*interval+1), 0, 0, 0, 0, 0, time.UTC)
		d := day
		if d > last.Day() {
			if !clamp {
				continue
			}
			d = last.Day()
		}
		date := last.Year()*10000 + int(last.Month())*100 + d
		if !skip[date] {
			result = append(result, date)
		}
	}
	return result
}
