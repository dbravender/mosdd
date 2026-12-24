# Export one CSV row

Source: csv.go
Source: csv.dfy
Test: csv_test.go
Test: csv.dfy

- [quote] Quote fields containing the separator, CR, LF or double quote, starting with Unicode whitespace, or equal to `\.`. Double embedded quotes. Leave empty fields bare.
- [line] Use LF or CRLF to end the record. In CRLF mode discard every input CR and expand each LF to CRLF inside quoted fields. Otherwise preserve both.
- [row] Separate fields with the selected delimiter. Even a zero-field record emits a line ending.

## Invariants

- [noBareCR] In CRLF mode every CR emitted by the field escape step is followed by LF.
