# Does SDD improve a small library?

On this one grid-snapping task, adding SDD did not improve delivery. All three plain Python libraries passed the independent cases on the first submission. Two shipped incorrect test expectations. Neither Dafny arm produced a complete working package on the first attempt.

## Design

Each model received the [same task](task.txt) in three fresh OpenRouter conversations. The Python arm got no additional implementation guidance. Both Dafny arms required a verified Dafny 4.11.0 core, a thin Python adapter and the same build and import instructions. The SDD arm also received the skill. The prompt requested raw files, with no tool access. The harness handled builds and tests. No previous reviews or hidden tests were supplied.

Each request allowed 8,000 completion tokens including reasoning. Reasoning effort was low for Claude and Gemini and disabled for DeepSeek across arms. After a build, packaging, SDD or submitted test failure, the model received one attempt to repair its files with its own diagnostics. A truncated empty answer counted as a failed attempt. We kept the final submission even when a repair introduced a regression. No manual fixes or verification bypasses.

## Results after at most one repair

A complete package must build, pass all 3,467 independent cases, and pass its own nonempty unittest suite. SDD compliance was checked separately. Parentheses show how many of six defects the submitted tests caught when also passing on an independent reference.

| OpenRouter model | Python | Dafny with Python | Dafny with Python and SDD |
| --- | --- | --- | --- |
| anthropic/claude-opus-4.8 | Complete on first attempt (6/6) | All cases passed, test file truncated | Empty first answer, then truncated adapter and missing tests |
| google/gemini-3.1-pro-preview | Complete (4/6) | Complete (5/6) | Nearest-point proof failed, comma-separated source paths rejected |
| deepseek/deepseek-v4-pro | Complete (5/6) | Executable code called a ghost function | Invalid Dafny syntax after fixing missing markers |
| Reported cost including repairs | $0.1305 | $0.4649 | $0.5390 |

Both working Dafny cores checked grid membership and distance. Neither contract required an even index on ties. For example, both 3 and 13 satisfy those conditions for value 8, step 10 and origin 3. Only 3 has an even index. The SDD submissions attempted explicit tie properties but none passed the entire gate.

This is one sample per model per arm on a small, fully specified task. The fixed output limit penalized longer submissions. A single repair does not reproduce an agent iterating with local tools. Results measure delivery under those constraints. They cannot establish effects on maintainability, larger tasks or model rankings. After the trial the skill clarified one path per line and incremental proof checks. Those edits have not been benchmarked.

## Recheck a submission

Review or isolate model code before running it. Keep this directory hidden from the model. From a submission directory in a fresh checkout, set STUDY to the absolute path of this directory. For Dafny submissions run the build first. For SDD submissions also run `mosdd lock` and `mosdd` in their own Git repository.

```sh
dafny build -t:py -o generated grid.dfy
export PYTHONPATH="$PWD:$PWD/generated-py"
python3 -B -m unittest test_grid
python3 -B "$STUDY/check.py"
python3 -B "$STUDY/mutations.py"
```

The oracle compares adjacent points by distance and index parity. Cases cover negative and positive indices, shifted origins, large integers, type errors and validation order. The mutation script substitutes a reference for the public API and prints the variant, test count, failures and errors. Only score nonempty suites with a clean reference run. Count a defect once if it causes any failure or error. The six variants reorder validation, accept integer subclasses, ignore origin, lose precision, always round ties up or mishandle negative ties.
