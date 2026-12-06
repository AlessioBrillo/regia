# WFE-01 Increment 1 Execution Report

| ID | Case | Required Result | Observed Result | Status |
|---|---|---|---|---|
| W-01 | Process crash between steps | Resumes; no step lost | State: Completed | PASS |
| W-02 | Timeout after acceptance | OutcomeUnknown, reconciled | States: OutcomeUnknown -> Reconciled | PASS |
| W-03 | Retry and replay with same key | Exactly one effect | Effects: 1, State: Completed | PASS |
| W-04 | Double click / duplicate delivery | Exactly one execution | Effects: 1 | PASS |
| W-05 | Approval/proposal expired | Approval/proposal invalid | Error: Some("Approval outside window") | PASS |
| W-06 | Policy context changed | Denied / re-evaluated | Error: Some("Policy context changed") | PASS |
