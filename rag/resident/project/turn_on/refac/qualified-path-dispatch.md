# Qualified-path cleanup — dispatch

Use one prompt per subagent. Assign all five independently; no Rust path is assigned twice.

Source report: `/tmp/cargo-test-oKhCjF/architecture.txt`. The prompts contain the selected diagnostics so agents do not depend on the temporary report. Of 519 reports, 278 already carry a variant collision hint and were not assigned. The other 241 reports are grouped by file; agents must still distinguish real collisions from conservative diagnostics or coincidental spelling.

| Agent | Files | Diagnostics |
| --- | ---: | ---: |
| [01](qualified-path-agent-01.md) | 27 | 49 |
| [02](qualified-path-agent-02.md) | 27 | 48 |
| [03](qualified-path-agent-03.md) | 28 | 50 |
| [04](qualified-path-agent-04.md) | 26 | 52 |
| [05](qualified-path-agent-05.md) | 31 | 42 |

After the batches finish, collect the unresolved cases and reasons. Run the provided `runTests` command from the Resident project directory. Keep genuine collisions that need refactoring, including the reserved `Cpu` case, separate from import corrections. If `runTests` stops before running Resident tests, record its new report and verify compilation separately if needed.
