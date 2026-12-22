package blind

import (
	"fmt"
	"strconv"
	"testing"
)

var ErrSyntax = strconv.ErrSyntax

func TestUnquoteGrid(t *testing.T) {
	total, bad := 0, 0
	for _, q := range []byte{0, 39, 34, 96} {
		check := func(s string) {
			total++
			a, b, c, d := UnquoteChar(s, q)
			w, x, y, z := strconv.UnquoteChar(s, q)
			if a != w || b != x || c != y || d != z {
				if bad == 0 {
					t.Errorf("%q quote %d got (%d,%t,%q,%v) want (%d,%t,%q,%v)", s, q, a, b, c, d, w, x, y, z)
				}
				bad++
			}
		}
		// @spec:error
		check("")
		check("\\")
		// @spec:unit @spec:quotes @spec:escape
		for i := range 256 {
			raw := string([]byte{byte(i), 'Z'})
			check(raw)
			check("\\" + raw)
		}
		// @spec:number
		for i := range 512 {
			check(fmt.Sprintf("\\%03oZ", i))
		}
		for i := range 256 {
			check(fmt.Sprintf("\\x%02xZ", i))
		}
		for i := range 65536 {
			check(fmt.Sprintf("\\u%04xZ", i))
		}
		for _, i := range []uint32{0, 65, 0xd7ff, 0xd800, 0xdfff, 0xe000, 0x10ffff, 0x110000, 0xffffffff} {
			check(fmt.Sprintf("\\U%08XZ", i))
		}
	}
	t.Logf("%d comparisons, %d mismatches", total, bad)
}
