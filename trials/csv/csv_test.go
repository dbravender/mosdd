package csvtrial

import (
	"bytes"
	"encoding/csv"
	"strings"
	"testing"
)

// @spec:quote @spec:line @spec:row
func TestGrid(t *testing.T) {
	values := []string{"", "a", " a", "a ", "\u00a0x", "a,b", "a;b", "a界b", "\"", "\r", "\n", "\r\n", "a\rb", "\\."}
	total, control, bad := 0, 0, 0
	var visit func([]string)
	visit = func(row []string) {
		for _, sep := range ",;界" {
			for _, crlf := range []bool{false, true} {
				var buf bytes.Buffer
				w := csv.NewWriter(&buf)
				w.Comma = sep
				w.UseCRLF = crlf
				if err := w.Write(row); err != nil {
					t.Fatal(err)
				}
				w.Flush()
				if w.Error() != nil {
					t.Fatal(w.Error())
				}
				want := buf.String()
				fields := append([]string(nil), row...)
				for i, s := range fields {
					if strings.ContainsAny(s, string(sep)+"\r\n\"") {
						fields[i] = "\"" + strings.ReplaceAll(s, "\"", "\"\"") + "\""
					}
				}
				end := "\n"
				if crlf {
					end = "\r\n"
				}
				if strings.Join(fields, string(sep))+end != want {
					control++
				}
				if got := export(row, sep, crlf); got != want {
					if bad == 0 {
						t.Errorf("%q sep %q CRLF %t got %q want %q", row, sep, crlf, got, want)
					}
					bad++
				}
				total++
			}
		}
		if len(row) < 3 {
			for _, v := range values {
				visit(append(row, v))
			}
		}
	}
	visit(nil)
	t.Logf("cases %d control misses %d reconstruction misses %d", total, control, bad)
	if total != 17730 || control == 0 {
		t.Fatal("unexpected grid or ineffective control")
	}
}
