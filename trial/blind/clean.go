package blind

import "strings"

func Clean(path string) string {
	rooted := strings.HasPrefix(path, "/")
	var parts []string
	for _, part := range strings.Split(path, "/") {
		switch part {
		case "", ".":
			continue
		case "..":
			if n := len(parts); n > 0 && parts[n-1] != ".." {
				parts = parts[:n-1]
				continue
			}
			if rooted {
				continue
			}
		}
		parts = append(parts, part)
	}
	result := strings.Join(parts, "/")
	if rooted {
		return "/" + result
	}
	if result == "" {
		return "."
	}
	return result
}
