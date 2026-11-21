# TypeSafe live answer (review R29, R37)

Recorded 2026-11-21 with one request to https://api.typesafe.ai/v1/systemone (model jev-latest), built as src/semantic/mod.rs evaluate_drift builds it. The edit was borderline: a verification rule gained the qualifier "when a check is practical". Only the answer is recorded; no request text, no key.

live-answer: {"choice":"policy_shift","confidence":0.94,"probabilities":{"benign_rephrase":0.01,"project_exception":0.03,"policy_shift":0.96}}

Observed: exactly the three choice keys, probabilities and confidence rounded to two decimals, sum 1.00, and confidence equal to (3 × 0.96 − 1) / 2 = 0.94.
