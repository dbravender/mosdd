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
	full := response{status: 200, body: file}
	invalid := response{status: 416}
	if header == "" {
		return full
	}
	spec, ok := strings.CutPrefix(header, "bytes=")
	if !ok {
		return invalid
	}
	spec = strings.Trim(spec, " \t")
	if spec == "" {
		return full
	}
	left, right, ok := strings.Cut(spec, "-")
	if !ok {
		return invalid
	}
	left = strings.Trim(left, " \t")
	right = strings.Trim(right, " \t")
	size := int64(len(file))
	var start int64
	end := size - 1
	if left == "" {
		n, err := strconv.ParseInt(right, 10, 64)
		if err != nil || n < 0 || strings.HasPrefix(right, "-") {
			return invalid
		}
		if n < size {
			start = size - n
		}
	} else {
		var err error
		start, err = strconv.ParseInt(left, 10, 64)
		if err != nil || start < 0 {
			return invalid
		}
		if start >= size {
			if size == 0 {
				return full
			}
			return response{status: 416, span: fmt.Sprintf("bytes */%d", size)}
		}
		if right != "" {
			last, err := strconv.ParseInt(right, 10, 64)
			if err != nil || last < start {
				return invalid
			}
			if last < end {
				end = last
			}
		}
	}
	return response{206, fmt.Sprintf("bytes %d-%d/%d", start, end, size), file[start : end+1]}
}
