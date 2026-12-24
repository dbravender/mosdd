# Does SDD preserve behavior?

Paused by request after 85 of 90 main milestones and all 27 control milestones. The remaining Claude projects were stopped during round 10 for Dafny and round 7 for SDD. The five unfinished milestones are excluded. No further model calls are scheduled.

| Workflow | Main milestones passing every check | Control changes passing every check | Silent regressions across accepted changes |
| --- | ---: | ---: | ---: |
| Python | 8/30 | 7/9 | 1/27 |
| Dafny | 4/29 | 4/9 | 0/15 |
| SDD | 1/26 | 2/9 | 0/12 |

One DeepSeek Python change treated omitted caps as zero. It broke 376 previously passing cases. All three earlier test suites caught it. Formal projects had fewer opportunities to regress because more changes failed local gates. Many Claude attempts exhausted the token limit without returning files. The small sample cannot establish a difference in regression rates.

In the shared starter control, Claude and Gemini retained two exact arithmetic proofs during SDD optimization and lost them during plain Dafny optimization. Both SDD versions rejected both corresponding defects. All four versions verified a third defect that discarded overflow. All four test suites caught it.

In the main study, Gemini's SDD project replaced conservation with output length in round two. The original proof rejected an all-zero payout. All eight later accepted releases verified that defective copy and passed the refreshed SDD gate. Their tests caught it. This argues for comparing obligations across revisions and replaying old tests independently of the current suite. The study evaluated the CLI and skill together.

See the [protocol](protocol.md), [milestones](results.csv), [proof challenges](probes.csv), [zero-payout test](zero.csv) and [removed names](changes.csv). Name comparisons are a simple textual screen and cannot identify semantic weakening. Supplementary edge and historical test replay columns may be incomplete at shutdown. The primary scores use the original cumulative cases.
