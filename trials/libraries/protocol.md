# Feedback study protocol

Each of the three models received all nine task and workflow combinations in separate sessions. Editors returned files. The runner retained the latest version of each permitted file, created a new directory each turn and ran fixed commands. It returned the current file set and diagnostics on failure, without the full earlier chat. The models could neither issue arbitrary shell commands nor inspect the hidden checks. No human edited a submission. A missing or truncated submission consumed an attempt.

## Initial message

Substitute the task text from [tasks.json](tasks.json) for TASK.

```text
Develop a reusable Python 3.10 library in lib.py with unittest tests in test_lib.py. All inputs must be exact built-in Python integers. Reject bool, subclasses and floats with TypeError before ANY range check. Support arbitrary precision. Use exact built-in output types. No side effects, filesystem, external imports (except unittest, lib, module_), exec, or network. No CLI or main needed.
TASK
```

Append the following for both Dafny arms.

```text
Implement the logic once as executable top-level Dafny 4.11.0 in lib.dfy with meaningful verified postconditions on the requested behavior. Do not weaken the requirements. Keep the Python wrapper to input validation, conversions and a call via 'from module_ import default__ as core' then core.FunctionName(...). Use int (unbounded) in Dafny. A function returning (bool,int,int) compiles to a tuple. No includes, axioms, assumes, externs, skipped verification or plugins. Test through lib.py. Generated files are freshly built by the harness and put on PYTHONPATH.
```

Only for SDD, append `Use this SDD skill. Include at least one named invariant.` followed by the contents of [SKILL.md](retest/original-skill.txt) at the time of the trial (SHA-256 `d343682799d9c72a2178cd720d897051d8aab84533d911066be9e734b3d2556b`).

Append this final instruction for all three arms.

```text
You have a persistent working directory and at most five turns. After every turn an automated runner applies your file edits, builds any lib.dfy with dafny build -t:py, runs test_lib.py with python -m unittest, and for SDD projects checks mapping and proofs with sdd lock and sdd in a fresh Git project. You will receive actual diagnostics on failure. The run ends as soon as all required files, builds, gates and nonempty tests pass. You may develop incrementally. Keep output concise. Return ONLY changed files, each in full, starting with an exact line === filename === then raw contents without markdown fences or closing tags. Only lib.py and test_lib.py plus lib.dfy for Dafny projects and lib.spec.md and principles.md for SDD projects are supported. No commands. No existing files or project policy. The runner handles all Git, build, test and lock commands. Do not claim to have run commands.
```

## Execution

OpenRouter model IDs were `anthropic/claude-opus-4.8`, `google/gemini-3.1-pro-preview` and `deepseek/deepseek-v4-pro`. Maximum output per turn was 12,000 tokens including reasoning. Reasoning was low for Claude and Gemini and disabled for DeepSeek. Each model used the same setting across arms. No seed or temperature override. Up to 12 concurrent requests. The queue started with SDD, then Dafny and finally Python. These results do not compare latency.

Each project had a separate sandbox on macOS. Generated Python ran read-only with network disabled. The runner built `lib.dfy` using Dafny 4.11.0 with `-t:py -o ../generated --verification-time-limit 12` and a 45 second process limit. Python 3.10 loaded the submission and generated module, then ran unittest on test_lib with an eight second limit. SDD submissions additionally required an invariant entry, a Git repository, successful `sdd lock` and strict `sdd`. These last two commands had 65 second limits each. Dafny-only deliveries did not have to pass the SDD audit or supply a Markdown spec.

The runner stopped on the first local pass or after five attempts. It returned up to 2,200 characters per failing command, replacing the sandbox path. It asked for corrections preserving tests and requirements. It supplied no hidden-case, mutation or proof-probe results. Use the final attempt when scoring. Local success checks file presence and command outcomes. It does not guarantee compliance with every prose instruction, proof strength, or that the model ran the skill's suggested experiments.

## Score a reviewed submission

Run in an isolated copy. Set STUDY to the absolute directory containing this file. Omit the build for Python. For SDD use a fresh Git project and also run the two SDD commands above. Keep compiled output outside the project.

```sh
dafny build -t:py -o ../generated --verification-time-limit 12 lib.dfy
export PYTHONPATH="$PWD:$PWD/../generated-py"
python3 -B -m unittest test_lib
python3 -B "$STUDY/check.py" week
python3 -B "$STUDY/mutations.py" week
```

Replace `week` with `clock` or `bucket` as appropriate. Each mutation result records tests run, failures and errors. Require a nonempty clean reference run. Count a defect once if it triggers any failure or error. The six faults were selected for this study. Detection does not imply all variants of a bug are covered. For instance accepting all int subclasses also accepts bool, so a bool test may catch that mutant while missing other subclasses.

The calendar oracle walks to the first working day and skips complete weeks. The clock oracle intersects sets of minutes. The rate limiter oracle works in fractional token units. Cross-checks compared the calendar against a direct walk for 14,271 input pairs, the small limiter cases against tick-by-tick simulation, and all 18 mutants against the hidden cases. Each mutant changed at least one expected result.
