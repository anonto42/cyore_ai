# Tasks

## 1. Pick the GPT
- [ ] 1.1 Train `small` and `base` on the made-up-names corpus; compare on dev; keep the better
      one (size, speed, accuracy) and record the decision
- [ ] 1.2 int8 copy within 1 point of f32 on dev

## 2. intent
- [x] 2.1 Words list in the GPT meta (from the training requests)
- [x] 2.2 `eval-gpt --set human` (report only)
- [x] 2.3 Remove the joint model, the baseline and the seq2seq transformer; keep the shared types
- [x] 2.4 Tests green

## 3. agent
- [x] 3.1 Embed only the GPT; remove `Brain`, the fallback chain, `/brain`; `--brain` compatibility
- [x] 3.2 Typo correction from the GPT's word list
- [x] 3.3 Help, status and messages say one brain
- [x] 3.4 Tests green

## 3b. Learning
- [x] 3b.1 Learned tools reach the GPT corpus in exactly their taught forms (`--skills`)
- [x] 3b.2 `train-gpt --from` fine-tunes; `make release` fine-tunes after `teach`
- [x] 3b.3 Agent test: GPT-written learned commands run only in taught forms
- [x] 3b.4 Resumable training (`--resume`, `make gpt-resume`): tested with a kill -9 mid-epoch

## 4. Build and release
- [x] 4.1 Makefile: `make release` trains the GPT as needed; old targets removed
- [x] 4.2 Release workflow: one GPT training job per release, embedded by every platform build
- [ ] 4.3 Measure binary size, peak RAM, start-up and per-request time

## 5. Finish
- [ ] 5.1 One test look (owner present); record dev/test/human numbers next to the pair's
- [ ] 5.2 Docs and CHANGELOG
- [ ] 5.3 `make check`; `openspec validate use-gpt-only --strict`
