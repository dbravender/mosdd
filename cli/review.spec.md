# Review

Source: review.dfy

## Invariants

- [preservation] For normalized clauses of existing declarations report exactly the removed postconditions and added preconditions. Recognize ensures and requires after whitespace or a closing parenthesis, including clauses with no space before the opening parenthesis. Preserve spaces and parentheses inside quoted string literals. Report removed tests and mutations even at the end of a list.
