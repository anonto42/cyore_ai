# Tasks

- [x] 1. Baseline: record that `web_research` is 0/6 on dev for both brains (memorised brand tokens,
      fails on unseen topics)
- [x] 2. Widen the `{topic}` train pool in `catalog.rs` with ~28 diverse, single-word, non-program
      research subjects; none in the held-out topic pool
- [x] 3. Regenerate (`make commands-data`) — validates, held-out sets stay disjoint and unseen
- [x] 4. Retrain both brains; measure dev before/after. Result: joint dev intent 93.8%→94.2%,
      command 89.8%→91.0%; transformer 92.7%→94.2% / 89.4%→91.0% (unknown recall 77.4%→93.5%).
      `web_research` leaves both confusion lists; all 6 dev sentences now classify correctly at
      0.99–1.00 (was 0/6 for both brains). A guard test (`test_topic_pool_is_broad_and_not_programs`)
      keeps the pool broad and program-free.
- [x] 5. Docs (dataset/README.md, intent/README.md, CHANGELOG), `make check`,
      `openspec validate improve-topic-coverage --strict`. Owner's call: rebuild + one test look,
      recorded in `project-status.md`
