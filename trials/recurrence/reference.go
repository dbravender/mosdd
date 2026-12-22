package trial

// Year 1..9999, month 1..12, day 1..31, positive interval, nonnegative slots.
// Stay in years 1..9999. Dates use YYYYMMDD. The requested day can exceed month length.
func Reference(year, month, day, interval, slots int, clamp bool, excluded []int) []int {
	blocked := map[int]bool{}
	for _, d := range excluded {
		blocked[d] = true
	}
	var out []int
	for i := 0; i < slots; i++ {
		offset := month - 1 + i*interval
		y, m := year+offset/12, offset%12+1
		last := [...]int{0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31}[m]
		if m == 2 && y%4 == 0 && (y%100 != 0 || y%400 == 0) {
			last++
		}
		if day > last && !clamp {
			continue
		}
		date := 10000*y + 100*m + min(day, last)
		if !blocked[date] {
			out = append(out, date)
		}
	}
	return out
}
