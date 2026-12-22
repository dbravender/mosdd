package ranges

import (
	"fmt"
	"strconv"
	"strings"
)

type response struct {
	status     int
	span, body string
}

func download(file, header string) response {
	full := response{200, "", file}
	invalid := response{416, "", ""}
	raw, bytes := strings.CutPrefix(header, "bytes=")
	if header == "" || bytes && strings.Trim(raw, " \t") == "" {
		return full
	}
	left, right, ok := strings.Cut(raw, "-")
	if !bytes || !ok {
		return invalid
	}
	left, right = strings.Trim(left, " \t"), strings.Trim(right, " \t")
	size := int64(len(file))
	var start int64
	stop := size
	if left == "" {
		n, err := strconv.ParseInt(right, 10, 64)
		if err != nil || strings.HasPrefix(right, "-") {
			return invalid
		}
		start = size - min(n, size)
	} else {
		i, err := strconv.ParseInt(left, 10, 64)
		if err != nil || i < 0 {
			return invalid
		}
		if i >= size {
			if size == 0 {
				return full
			}
			return response{416, fmt.Sprintf("bytes */%d", size), ""}
		}
		start = i
		if right != "" {
			last, err := strconv.ParseInt(right, 10, 64)
			if err != nil || last < start {
				return invalid
			}
			stop = min(size-1, last) + 1
		}
	}
	return response{206, fmt.Sprintf("bytes %d-%d/%d", start, stop-1, size), file[start:stop]}
}
