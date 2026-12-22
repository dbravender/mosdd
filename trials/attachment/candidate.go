package attachment

import (
	"strconv"
	"strings"
)

type parameter struct{ key, value string }
type result struct {
	name              string
	present, conflict bool
}

func decode(s string, first bool) (string, bool) {
	if first {
		charset, rest, ok := strings.Cut(s, "'")
		if !ok || !(strings.EqualFold(charset, "utf-8") || strings.EqualFold(charset, "us-ascii")) {
			return "", false
		}
		_, s, ok = strings.Cut(rest, "'")
		if !ok {
			return "", false
		}
	}
	var out strings.Builder
	for len(s) > 0 {
		if s[0] != '%' {
			out.WriteByte(s[0])
			s = s[1:]
			continue
		}
		if len(s) < 3 {
			return "", false
		}
		b, err := strconv.ParseUint(s[1:3], 16, 8)
		if err != nil {
			return "", false
		}
		out.WriteByte(byte(b))
		s = s[3:]
	}
	return out.String(), true
}

func resolve(ps []parameter) result {
	values := make(map[string]string)
	for _, p := range ps {
		if previous, ok := values[p.key]; ok && previous != p.value {
			return result{conflict: true}
		}
		values[p.key] = p.value
	}
	name, present := values["filename"]
	fallback := result{name: name, present: present}
	if single, ok := values["filename*"]; ok {
		if decoded, valid := decode(single, true); valid {
			return result{name: decoded, present: true}
		}
		return fallback
	}
	var out strings.Builder
	for i := 0; ; i++ {
		key := "filename*" + strconv.Itoa(i)
		if plain, ok := values[key]; ok {
			out.WriteString(plain)
		} else if encoded, ok := values[key+"*"]; ok {
			part, _ := decode(encoded, i == 0)
			out.WriteString(part)
		} else if i == 0 {
			return fallback
		} else {
			return result{name: out.String(), present: true}
		}
	}
}
