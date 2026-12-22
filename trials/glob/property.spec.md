# Wildcard patterns

Depends: match.spec.md

patterns over ASCII a, b, ?, * only. ASCII names including slash. Boolean result.

## Invariants

- [globRejectSlash] Every name containing a slash produces false for every pattern in this domain.
