# API Coverage — TypeSafe System One

> Full coverage by default. Opt-outs are explicit, reasoned decisions.

Phase 3 hardens UDE's one existing TypeSafe call (`ude sync push` classifying an edit to `.agents/AGENTS.md`, plans 03-05 and 03-06); it adds no new integration.

| capability | decision | reason |
|---|---|---|
| systemone.choice | INTEGRATE | |
| systemone.noul | OPT-OUT | not needed: the drift check asks one three-way choice question; the client's Noul request and answer types stay unused |
| systemone.score | OPT-OUT | not needed: the publish gate reads the choice answer's confidence and per-choice probabilities, so no separate score question is asked |
