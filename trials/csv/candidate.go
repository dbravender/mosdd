package csvtrial

import (
	"strings"
	"unicode"
	"unicode/utf8"
)

func export(row []string, sep rune, crlf bool) string {
	var out strings.Builder
	newline := "\n"
	if crlf {
		newline = "\r\n"
	}
	for i, field := range row {
		if i > 0 {
			out.WriteRune(sep)
		}
		first, _ := utf8.DecodeRuneInString(field)
		if field != "\\." && !unicode.IsSpace(first) && !strings.ContainsAny(field, "\r\n\""+string(sep)) {
			out.WriteString(field)
			continue
		}
		out.WriteByte('"')
		field = strings.ReplaceAll(field, `"`, `""`)
		if crlf {
			field = strings.ReplaceAll(field, "\r", "")
			field = strings.ReplaceAll(field, "\n", newline)
		}
		out.WriteString(field)
		out.WriteByte('"')
	}
	out.WriteString(newline)
	return out.String()
}
