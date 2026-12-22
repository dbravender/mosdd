package csvtrial

import (
	"strings"
	"unicode"
	"unicode/utf8"
)

func export(row []string, sep rune, crlf bool) string {
	end := "\n"
	if crlf {
		end = "\r\n"
	}
	var out strings.Builder
	for i, value := range row {
		if i > 0 {
			out.WriteRune(sep)
		}
		first, _ := utf8.DecodeRuneInString(value)
		if value != "\\." && !unicode.IsSpace(first) && !strings.ContainsAny(value, string(sep)+"\r\n\"") {
			out.WriteString(value)
			continue
		}
		out.WriteByte('"')
		for j := 0; j < len(value); j++ {
			switch value[j] {
			case '"':
				out.WriteString("\"\"")
			case '\r':
				if !crlf {
					out.WriteByte('\r')
				}
			case '\n':
				out.WriteString(end)
			default:
				out.WriteByte(value[j])
			}
		}
		out.WriteByte('"')
	}
	out.WriteString(end)
	return out.String()
}
