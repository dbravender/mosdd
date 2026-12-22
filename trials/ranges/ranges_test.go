package ranges

import (
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"
)

// @spec:syntax @spec:start @spec:suffix @spec:partial
func TestGrid(t *testing.T) {
	bounds := []string{"", "0", "1", "2", "7", "8", "9", "+1", " 3 ", "x", "-1", "9223372036854775808"}
	headers := []string{"", "bytes=", "items=0-2", "bytes=3", "bytes=  "}
	for _, a := range bounds {
		for _, b := range bounds {
			headers = append(headers, "bytes="+a+"-"+b)
		}
	}
	total, control, bad := 0, 0, 0
	for size := 0; size <= 8; size++ {
		file := "abcdefgh"[:size]
		for _, h := range headers {
			req := httptest.NewRequest("GET", "/", nil)
			req.Header.Set("Range", h)
			w := httptest.NewRecorder()
			w.Header().Set("Content-Type", "application/octet-stream")
			http.ServeContent(w, req, "", time.Time{}, strings.NewReader(file))
			want := response{w.Code, w.Header().Get("Content-Range"), ""}
			if w.Code != 416 {
				want.body = w.Body.String()
			}
			if want.status == 206 && want.body == file {
				control++
			}
			if got := download(file, h); got != want {
				if bad == 0 {
					t.Errorf("size %d %q got %+v want %+v", size, h, got, want)
				}
				bad++
			}
			total++
		}
	}
	t.Logf("cases %d control misses %d reconstruction misses %d", total, control, bad)
	if total != 1341 || control == 0 {
		t.Fatal("unexpected grid or ineffective control")
	}
}
