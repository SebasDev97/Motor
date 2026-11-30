# Week 1: `Vec2` math library (progress)

> **For Claude**: update at the end of every session. Newest session at the bottom of
> §Session log. This file is also the **template** for later weeks: copy the structure
> and leave out §Diagnosis.

**Status**: not started  <!-- not started | in progress | done -->
**Next session**: 1
**Overrun**: none

---

## Diagnosis (week 1 only)

> Fill in during session 1, using the questions from `profile.md` §Diagnosis.

- Memory model: GC frees memory: correct. First said the caller does **not** see an item
  added to a passed `List<T>`; corrected themselves after the struct/class question.
  Didn't know *when* GC frees memory (non-deterministic, after the last reference).
- Value vs reference: struct = value type, class = reference type, `List<T>` is a class.
  Correct and quick.
- Loop in words and trace: correct algorithm (start from the first element). Trace slip
  in step 3 (said largest = 2, meant 7). Empty list: saw it crashes. First fallback was
  "return 0"; with one guiding question saw that 0 lies (indistinguishable from `[0]`,
  wrong for all-negative lists). Introduced `Option` as a preview.
- Choosing test cases: first answer was a vague property, not concrete cases. Then chose
  single element and duplicates (good), but all cases had the max at the end. Found
  `[2, 1]` immediately when asked about a "return last element" fake. Missed negatives
  and the empty list (which had just been discussed).
- Performance intuition: "scales linearly", correct conceptually; gave no concrete step
  counts unprompted.
- **Conclusion**: matches the profile. Knows concepts by name but doesn't apply them
  automatically (e.g. reference semantics). Needs pushing on: precise traces (write them
  down), turning edge cases from the design discussion into tests, triangulation, and
  concrete numbers instead of "linear". Strong: responds well to one guiding question
  and self-corrects quickly.

---

## Session log

<!--
### Session N: <date>
- **Done**:
- **Understood**:
- **Hard / got stuck on**:
- **Hint levels used**: (concept → highest level, e.g. "ownership → 3")
- **Performance**: (questions discussed, measurements taken → see performance-log.md)
- **Commits**:
- **Open points for next time**:
- **Review questions for next session**:
  1.
  2.
  3.
-->

_(no sessions yet)_

---

## Weekly quiz

- **Score**:
- **Weak topics**:

## Weekly reflection

> Fill in during the last session of the week, together with the student.

- **What went well**:
- **What was hard**:
- **What I'm proud of**:
- **Optimization assignment, key lesson**:
- **What I want to do differently next week**:
- **Adjustments for next week's plan** (Claude):
