package attachment

import (
	"net/url"
	"strconv"
	"strings"
)

type parameter struct{ key, value string }
type result struct {
	name              string
	present, conflict bool
}

func decode(s string) (string, bool) {
	parts := strings.SplitN(s, "'", 3)
	if len(parts) != 3 || !(strings.EqualFold(parts[0], "utf-8") || strings.EqualFold(parts[0], "us-ascii")) {
		return "", false
	}
	text, err := url.PathUnescape(parts[2])
	return text, err == nil
}

func resolve(ps []parameter) result {
	m := map[string]string{}
	for _, p := range ps {
		if old, ok := m[p.key]; ok && old != p.value {
			return result{conflict: true}
		}
		m[p.key] = p.value
	}
	plain, ok := m["filename"]
	fallback := result{plain, ok, false}
	if v, found := m["filename*"]; found {
		if name, valid := decode(v); valid {
			return result{name, true, false}
		}
		return fallback
	}
	var out strings.Builder
	for i := 0; ; i++ {
		key := "filename*" + strconv.Itoa(i)
		if part, ok := m[key]; ok {
			out.WriteString(part)
			continue
		}
		v, ok := m[key+"*"]
		if !ok {
			if i == 0 {
				return fallback
			}
			return result{out.String(), true, false}
		}
		if i == 0 {
			v, _ = decode(v)
		} else {
			v, _ = url.PathUnescape(v)
		}
		out.WriteString(v)
	}
}
