# Pilot follow-up

The historical extractions and original Go submissions are fixed. For CSV, attachment names and byte ranges, a new agent received the spec before the Invariants heading and the API, and supplied candidate.go. Use the original grids and scoring. The other three already have blind submissions.

For each algorithm a reasoning agent received the same behavioral text plus a domain restriction. An independent translator saw the Go implementation and the domain restriction. Only the prover sees both the proposed claim and the frozen translation. These follow-up proofs concern specific operations. Keep the original nonblind proofs separately.
* clean: relative path consisting of ordinary nonempty names (abstract tokens), dot and parent. Output normalized components (empty list for current directory).
* glob: patterns over ASCII a, b, ?, * only. ASCII names including slash. Boolean result.
* unquote: backslash plus x and a list of ASCII bytes, quote zero; return Option (value, remaining bytes). 
* csv: quoted-field payload transformation in CRLF mode (output bytes excluding outer quotes).
* attachment: choice between plain fallback and a single filename* after successful or failed decoding. Inputs plain Option String, encoded Option (Option String) for presence and decode result, numbered assembly Option String, unique keys. Output Option String.
* ranges: valid start at less than size with valid explicit end at least start, naturals, successful response payload as list of bytes.
