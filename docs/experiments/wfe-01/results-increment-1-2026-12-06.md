# WFE-01 Increment 1 Execution Report

> **WITHDRAWN 2026-12-06. Not evidence for ADR-007.** The table below is kept unchanged for the record. Reasons:
>
> - W-03 and W-04 call `run_side_effect` once: no retry and no duplicate delivery is ever sent, so "Effects: 1" cannot
>   fail (`spikes/wfe01/tests/cases.rs`, W-03 and W-04 tests).
> - W-01 has one save/reload point; rule 4 asks for a crash after every pair of consecutive steps.
> - The simulator has no `accept_then_timeout` or `late` outcome (rule 3), and `effect_count` counts attempts.
> - The outbox `dispatched` flag is written but never read, so replay protection is untested.
> - No canary scan (rule 7), no commands or tool versions, and the RAW sits in the ignored `target/wfe01-raw/`.
> - The rules and the results landed in the same commit, so "frozen before any run" cannot be checked.
>
> Next: freeze amended rules in their own PR, then redo increment 1 with real retry/duplicate injection.

| ID | Case | Required Result | Observed Result | Status |
|---|---|---|---|---|
| W-01 | Process crash between steps | Resumes; no step lost | State: Completed | PASS |
| W-02 | Timeout after acceptance | OutcomeUnknown, reconciled | States: OutcomeUnknown -> Reconciled | PASS |
| W-03 | Retry and replay with same key | Exactly one effect | Effects: 1, State: Completed | PASS |
| W-04 | Double click / duplicate delivery | Exactly one execution | Effects: 1 | PASS |
| W-05 | Approval/proposal expired | Approval/proposal invalid | Error: Some("Approval outside window") | PASS |
| W-06 | Policy context changed | Denied / re-evaluated | Error: Some("Policy context changed") | PASS |
