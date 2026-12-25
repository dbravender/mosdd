# Dependencies

Source: dependencies.dfy

## Invariants

- [dependencyOrder] Before completing a spec, process each unfinished dependency in declaration order. Skip completed dependencies and reject a back edge. Report earlier dependency errors before later missing inputs.
