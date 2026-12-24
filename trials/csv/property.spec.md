# CSV payload

Depends: csv.spec.md
Source: replay/candidate.go
Source: property.dfy
Test: property.dfy

quoted-field payload transformation in CRLF mode (output bytes excluding outer quotes).

## Invariants

- [csvPayloadLength] Payload length equals input length minus the count of CR plus the counts of LF and double quotes in the input.
