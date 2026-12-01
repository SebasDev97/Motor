# Week 1: `Vec2` math library (progress)

> **For Claude**: update at the end of every session. Newest session at the bottom of
> §Session log. This file is also the **template** for later weeks: copy the structure
> and leave out §Diagnosis.

**Status**: in progress  <!-- not started | in progress | done -->
**Next session**: 2 (continued)
**Overrun**: session 2 spans more than one session (building not yet started)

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

### Session 1: 2026-11-30
- **Done**: setup verified (AI off, clippy as check command, format on save); lib vs bin,
  `Cargo.toml` vs `Cargo.lock`, why `target/` is ignored; diagnosis; read Book §1.3 and
  §11.1; explored and deliberately failed the example test (`assert_ne!` and `assert!`);
  `clamp` (f32) with 4 tests: within range unchanged, below min → min, above max → max,
  all values equal.
- **Understood**: lib crate ≈ class library, the game/demos are the executables;
  `cargo test` builds a separate test binary with a harness; `#[cfg(test)]`; `assert_eq!`
  shows values while `assert!` only shows the expression; left/right is argument order,
  not actual/expected; last expression without `;` is the return value; type inference
  turns `3.0` into `f32` via the signature; private + unused in lib build → dead code
  warning; tests named as a spec.
- **Hard / got stuck on**: wrote the implementation for "below min" before seeing red
  (named it; reverted to the fake, but first kept the `if`, so it stayed green, which
  needed a trace to see). Mental arithmetic on `size_of` (said 12/16 bytes per `Vec2`,
  then 16/24; showed signs of frustration, "I'm dumb"; gave the table and moved on).
  Thought `f32` is the default float type and that an engine would use `f64`. Quick
  slips in traces (`3.0 < 4.0` read the wrong way round, largest = 2 in step 3).
- **Hint levels used**: lib vs bin → 3 (explained MonoGame/Laravel analogy); f32/f64
  default → 2 (Book §3.2); red step → 1–3; everything else → 1.
- **Performance**: prediction recorded: release ≈ 10× faster than debug (check in
  session 5). `f32` vs `f64` memory: 8 vs 16 bytes per `Vec2`, 80 KB vs 160 KB for
  10,000 positions → engine uses `f32`.
- **Commits**: `chore: initial commit`, `feat(math): add clamp`.
- **Open points for next time**:
  - Design decision: `clamp` **panics** when min > max ("caller bug, keep the standard
    value/min/max order", same as std `f32::clamp`). Not yet implemented: start
    session 2 with a `should_panic` test → red → green (~10 min).
  - Std `f32::clamp` exists (the compiler suggested `Ord::clamp`); ask whether to keep
    their own or use std after the panic is in.
  - Have them verify the `f64` default in Book §3.2 (assigned, not confirmed).
  - Ask "which fake passes your tests?" before every green; always paste red output.
  - Session ran long; student's wrap-up summary was cut short (red → green → refactor,
    tests named as a spec).
- **Review questions for next session**:
  1. What does `#[cfg(test)]` do, and why did the "function never used" warning appear
     in the lib build but not in the test build?
  2. Why must you see a test fail before you make it pass? What went wrong with the
     "below minimum" test today?
  3. Which float type does `3.0` get by default, and why does the engine use `f32`?

### Session 2: 2026-12-01 (part 1, continues next session)
- **Student's summary**: "Learned a lot about how Rust functions work, the difference
  between shadowing and `mut`, the three kinds of loops, and that my maths skills are as
  rusty as a sunken WW2 submarine." Has time for a longer session tomorrow.
- **Done**: review questions; between sessions the student added the `should_panic` test
  and NaN handling to `clamp` (commits `ced514e`, `9c2cbae`). Decided to **replace own
  `clamp` with std `f32::clamp`** ("don't reinvent the wheel unless there is custom
  behaviour") and removed it plus its tests. Read Book §3.1, §3.2, §3.3, §3.5 (took
  notes). Comprehension questions 1–4. Worked out the `approx_eq` algorithm in words
  (via a height example). Did **not** start building: no katas, no `approx_eq`/`lerp`.
- **Understood**: `#[cfg(test)]`; red "tests the test"; `f64` is the default float
  (confirmed); a Rust struct is just its fields, no object header (`Vec2` = 8 bytes with
  `f32`, 80 KB vs 160 KB for 10,000); cache line = 64 bytes (8 vs 4 `Vec2`s per line);
  shadowing = new variable (may change type, immutable unless `let mut`) vs `mut` = same
  variable, same type; integer sizes ↔ ranges; `usize` is as wide as an address, used
  for indices/lengths; expression vs statement; `;` on the last line → returns `()`
  (read it from the compiler error themselves); floats are binary, 0.1 not exact;
  `approx_eq` = |a − b| < epsilon.
- **Hard / got stuck on**: again added "8 bytes for the `Vec2` itself" (C#/Java object
  header intuition; fixed with one question). Said `f32` is 4 *bits*. Shadowing vs
  `mut`: kept answering with "type change"; a misread exercise (wrote line 2 without
  `let`) led to frustration ("what the fuck?") – my question was unclear, three explicit
  lines fixed it. Answers often half a question; needs the second half asked again.
  Absolute value / "compare against a tolerance" did not come unprompted; "maths isn't my
  strong suit, I'm terribly sorry" → broke it down to a concrete height example, then they
  got each step.
- **Hint levels used**: struct size → 1; `usize` width → 1; `;` → `()` → 1 (via compiler
  error); shadowing → 1 (plus a concrete exercise); `approx_eq` concept → 1 with several
  smaller steps (height example, |−5|).
- **Performance**: struct size and cache lines (`f32` vs `f64`); `usize` and `u8` preview
  for the framebuffer.
- **Commits**: `fe305b6 fix: removed clamp function in favour of std clamp`,
  `1cf8da0 fix: unused super::*`. Discussed: neither is a bug → `refactor`. First of the
  two was committed with a warning: run `cargo test` + `cargo clippy` clean before
  committing.
- **Open points for next time**:
  - Continue session 2 with **`approx_eq`** red step: first test (equal values → true),
    student picks name and parameters, predicts, pastes output. Then the other plan
    behaviours; ask "which fake passes your tests?" each time.
  - Then `lerp`, then katas (at least 3, kata 1 in two versions). Session 2 will need
    one or two more sessions → **overrun**.
  - Student hasn't yet looked up how std `clamp` is called (method on the value); ask.
  - Explicit wording in exercises (number the lines), and ask the second half of
    two-part questions separately.
  - Watch for self-deprecation around maths: go concrete (real-life numbers) fast.
  - Student left before the wrap-up summary; ask for it at the start of next session.
- **Review questions for next session**:
  1. What's the difference between shadowing and `mut`? What happens if you assign to a
     shadowed variable that wasn't declared `let mut`?
  2. Why does `usize` grow with the architecture, and what is it used for?
  3. In words: when are two floats "equal enough", and why can't you use `==`?
  4. (Spaced repetition) How many bytes is a `Vec2` with two `f32` fields, and why is
     there no extra overhead?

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
