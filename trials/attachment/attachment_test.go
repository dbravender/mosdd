package attachment

import (
	"fmt"
	"mime"
	"strings"
	"testing"
)

// @spec:duplicate @spec:single @spec:parts
func TestGrid(t *testing.T) {
	choices := []parameter{
		{"filename", "default.txt"}, {"filename", "second"}, {"filename", ""},
		{"filename*", "UTF-8'en'caf%C3%A9+1"}, {"filename*", "latin1''A"}, {"filename*", "utf-8''%ZZ"},
		{"filename*0", "a"}, {"filename*0*", "utf-8''%41"}, {"filename*0*", "bad"},
		{"filename*1", "b"}, {"filename*1*", "%20c"}, {"filename*1*", "%xx"},
		{"filename*2", "d"}, {"filename*2*", "%21"}, {"filename*3", "z"}, {"filename*01", "ignored"},
	}
	total, control, bad := 0, 0, 0
	var visit func([]parameter)
	visit = func(ps []parameter) {
		var header strings.Builder
		header.WriteString("attachment")
		var simple result
		for _, p := range ps {
			fmt.Fprintf(&header, "; %s=%q", p.key, p.value)
			if p.key == "filename" {
				simple = result{p.value, true, false}
			}
		}
		_, params, err := mime.ParseMediaType(header.String())
		name, ok := params["filename"]
		want := result{name, ok, err != nil}
		if simple != want {
			control++
		}
		if got := resolve(ps); got != want {
			if bad == 0 {
				t.Errorf("%s got %+v want %+v", header.String(), got, want)
			}
			bad++
		}
		total++
		if len(ps) < 3 {
			for _, p := range choices {
				visit(append(ps, p))
			}
		}
	}
	visit(nil)
	t.Logf("cases %d control misses %d reconstruction misses %d", total, control, bad)
	if total != 4369 || control == 0 {
		t.Fatal("unexpected grid or ineffective control")
	}
}
