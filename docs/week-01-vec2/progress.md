# Week 1: `Vec2` math library (progress)

> **For Claude**: update at the end of every session. Newest session at the bottom of
> §Session log. This file is also the **template** for later weeks: copy the structure
> and leave out §Diagnosis.

**Status**: in progress  <!-- not started | in progress | done -->
**Next session**: 2 (continued)
**Overrun**: session 2 spans 3+ sessions (`approx_eq`, `lerp`, kata 1 done; katas 2–3
remain)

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

### Session 2: 2026-12-02 (part 2, continues next session)
- **Student's summary**: "I learned that I am not good with maths, but I do know
  programming. I didn't really learn anything new about Rust, but I did learn that I need
  to slow down and work red → green → refactor." (Claude's note: the maths slips were
  sign/typo/decimal-counting slips, all caught by tests or a one-line trace; the student
  found the absolute value fix and `.abs()` themselves.)
- **Done**: review questions 1–3 (Q4 skipped). **`approx_eq(x, y, epsilon)`** fully
  test-driven, 5 tests: equal values → true; difference bigger than epsilon → false;
  difference exactly epsilon (0.3/0.3, epsilon 0.0) → true, pinning `<=`; argument order
  doesn't matter (compares `(x, y)` with `(y, x)`); negative and positive far apart →
  false. Fake `true` first, triangulated with the "bigger than epsilon" test. Refactored
  `if`/`return` away to a single expression `difference.abs() <= epsilon`. Every
  immediately-green test proven by breaking the implementation (`<=` → `<`, removing
  `.abs()`).
- **Understood**: shadowing vs `mut` (incl. assigning to a shadowed non-`mut` variable
  fails); `usize` = address width, used for **indices and lengths** (needed two prompts;
  first said "a `Vec<i32>` will be usize"); epsilon as a caller-supplied parameter;
  boolean comparison as last expression; powers-of-two fractions are exact in binary;
  green-at-once tests must be proven by breaking the code; test names describe caller
  behaviour, not internals.
- **Hard / got stuck on**:
  - Float spec "when are two floats equal enough": first answered "0.3 for both"; needed
    the height example again before naming the difference, then got the absolute value
    unprompted.
  - Test data: "bigger than epsilon" test went through 0.300/0.301 (= epsilon), 0.3000/
    0.3001 with epsilon 0.001 (smaller!), epsilon 0.0001 (= boundary) before 0.3/0.6.
    Decimal place-value comparisons are error-prone → push for **wide margins** and whole
    numbers in test data.
  - Sign: `x - y` negative made the `if` skip (needed a step-by-step trace; called
    −0.3 > 0.0001 "true"). Typed `+` instead of `-` once.
  - Said `approx_eq(-1.0, 1.0, 0.001)` is true by gut; trace table fixed it.
  - Method-call syntax: thought `.abs()` applied to `epsilon` / the inputs instead of
    `difference` → explained `value.method()` acts on what's before the dot.
  - Accidentally made the argument-order test compare `(x, y)` with `(x, y)` (can never
    fail); found it with one question. Renamed a test to a duplicate name once.
  - Asked for the answer once ("just give it to me, it's a math thing") and twice
    self-deprecated ("genuinely terrible at math"). Smaller steps + concrete numbers
    worked each time.
- **Hint levels used**: `usize` use → 1; approx_eq spec → 1 (height example); test data
  / sign bug → 1 with many small steps; `.abs()` target → 3 (explained method syntax);
  breaking the order test → 1; naming → 1–3 (gave the *inputs*_returns_*output* pattern).
- **Performance**: no explicit performance question this session (gap). Ask next time.
- **Commits**: `9c09d02 feat(math): add approx_eq function`, `6edd0c9 test: added
  additional tests to approx_eq` (discussed: imperative mood + scope, e.g.
  `test(math): add …`).
- **Open points for next time**:
  - Not done: "two negative numbers close together → true" test (optional; current tests
    cover negatives). A −1 vs 1 test would catch the "`.abs()` on inputs" mistake; the
    −1.0/0.6 test does not. Consider raising as a mutation question.
  - Continue with **`lerp`** (plan session 2), then katas (≥ 3, kata 1 in two versions).
  - Still not asked: how std `clamp` is called (method on the value), which fits well
    with today's `value.method()` lesson.
  - Ask at least one performance question (e.g. "does `approx_eq` allocate? how many
    operations?").
  - Keep test data with wide margins; use trace tables early for sign/arithmetic.
  - Student felt they "learned nothing new about Rust". `lerp` and the katas bring new
    syntax (ranges, loop forms); make the Rust learning explicit in the wrap-up.
- **Review questions for next session**:
  1. In `difference.abs() <= epsilon`, what does `.abs()` act on, and why must it be the
     difference and not the inputs? (Hint for Claude: −1 vs 1.)
  2. A new test is green the moment you write it. How do you know it tests anything?
  3. Why can you write a reliable "exactly equal to epsilon" test with 0.5 or 0.25, but
     not with 0.1?
  4. (Spaced repetition) How many bytes is a `Vec2` with two `f32` fields, and why is
     there no extra overhead?

### Session 2: 2026-12-03 (part 3, WIP: student on a break, continues later)
- **Student's summary**: not yet given (student left for a break mid-session). Ask for
  it at the real end of this session.
- **Done**:
  - **`lerp(a, b, t)`** finished: 4 tests using `approx_eq` (all zero; 100→120 at 0.5;
    t = 1 → b; t = 2 → extrapolates to 30). Design decision: **no clamp**, extrapolation
    is intended and pinned by the t = 2 test ("bring your own clamp").
  - Comments: "extrapolation" → "interpolation"; removed a comment that restated the code
    step by step; switched `//` to a `///` doc comment after checking the editor hover
    showed nothing; read Book §14.2. Tried an `# Examples` doc-test (had a wrong expected
    value, missing crate path, int vs float), then chose to drop it. Final doc says t is
    not clamped and t > 1 / t < 0 are possible.
  - Performance Q: `lerp` doesn't allocate (only `f32`s, `Copy`), 3 operations, O(1).
    Named the heap "signs" (`Vec`, `String`, `format!`, `Box`, `collect`).
  - **Kata crate** created at `~/Motor/katas` (inside the engine repo, student's choice).
    `.gitignore` `/target` → `target/` so nested `target` folders are ignored (first try
    `*/target` un-ignored the root `target/`; caught via `git status`).
  - **Kata 1 (sum 1..=n)** in two versions, `u64` in and out:
    loop (`add_n_numbers`): words → trace → edge cases → O(n) → TDD (0 → fake 0, 1 →
    fake `n`, 4 → real loop). First loop used `1..n` (off by one, got 6 instead of 10);
    fixed with `1..=n` and could explain why `1..n + 1` overflows at `u64::MAX`.
    formula (`add_n_numbers_but_better`): derived Gauss by pairing (1+4, 2+3), checked an
    odd n by hand, found that divide-first loses the .5 in integer arithmetic, and
    settled on `((n + 1) * n) / 2` (one of two consecutive numbers is always even).
    Tests 0, 1, 4, 5. Mutation `(n / 2) * (n + 1)`: n = 1 and n = 5 go red.
- **Understood**: `//` vs `///` (only doc comments reach hover/`cargo doc`); doc examples
  are doc-tests; comments should say *why* / the contract, not restate the code; the
  degenerate case first so a fake passes, then triangulate; `use super::*` warns when the
  parent module is empty; `u64` makes negative n impossible at compile time; the sum
  overflows long before n does; `usize` = 64 bits on this machine, so no gain over `u64`;
  running total lives *before* the loop and starts at 0 (makes n = 0 free); Rust `for` is
  for-each over a range, `..` excludes and `..=` includes the end; empty range `1..=0` →
  body runs 0 times; integer division truncates; `t` in `lerp` = fraction of the gap,
  not a distance.
- **Hard / got stuck on**:
  - Trace started the running total at 1 (got 11 for n = 4); found it by comparing with
    1+2+3+4.
  - Rust `for` loop ("rust loops are weird"): knew C-style `for`, didn't see how to
    accumulate; trace table → "what must be remembered between steps?" unlocked it.
  - Integer division: said 5 / 2 → "15.0", then "4"; needed truncation explained
    (2.5 → 2) before getting (5+1)×2 = 12. Apologised ("2, sorry"); reassured.
  - Precedence: wrote `(n * n+1)/2` first; fixed with one question.
  - Ran `cargo test` in the wrong folder (engine tests ran); `cd` slips.
  - `.gitignore` pattern semantics (leading `/`, `*/` matches exactly one level).
  - Conventional Commits: forgot the `:` after the scope once.
  - Skipped running the mutation and pasting output ("not wasting the tokens"); also
    wrote the odd-n test without seeing it red first. Explained-back answers were short.
- **Hint levels used**: extrapolation vs interpolation → 1; doc comments → 2 (Book §14.2);
  heap signs → 3; `u64` vs `usize` → 2 (Book §3.2 table); Rust `for` → 2 (Book §3.5) then
  1 with trace table; `..=` → 3 (explained in words); integer division → 2 then 3;
  Gauss pairing → 1 with concrete numbers; `.gitignore` → 2 (`git help gitignore`).
- **Performance**: `lerp` allocation/operation count (above). Kata 1 loop O(n) vs formula
  O(1); overflow: sum hits the `u64` ceiling at n ≈ 6 billion. Both versions kept for the
  session 5 measurement. No numbers measured yet.
- **Commits**: `8addaed feat(math): add linear interpolation function` (after fixing the
  missing `:`), `fb20ba2 kata 1`, `c2c4b9d chore: added target/ to gitignore`,
  `5056090 kata 1 gauss formula`. Working tree clean.
- **Open points for next time**:
  - **Overrun**: session 2 is now in its 3rd sitting. Remaining: katas 2 and 3 (plan
    requires ≥ 3 katas). Next up: **kata 2, factorial**: words → trace → n = 0 edge case
    → what does overflow do (debug panic vs release wrap)? Look at `checked_mul`.
  - Kata 1 naming: `add_n_numbers_but_better` / `..._returns_whole_integer` don't say
    *how* / *what*. Suggest loop vs formula names when convenient (optional, katas).
  - Overflow nuance for later: `(n + 1) * n` overflows at about n ≈ 4.3 billion, earlier
    than the loop's sum (≈ 6 billion), because the intermediate is 2× the result.
    Good question for kata 2 or session 5.
  - Keep asking to see red output for every new test, including tests added "for
    documentation" (n = 5 never ran red against a mutated formula in the student's own
    output).
  - Still not asked: how std `clamp` is called (method on the value).
  - Ask for the end-of-session summary (2–3 sentences) and make the Rust learning
    explicit: doc comments, ranges `..`/`..=`, `for` as for-each, integer division,
    unsigned types.
- **Review questions for next session**:
  1. Why does `for number in 1..n` give 6 for n = 4, and why is `1..=n` better than
     `1..n + 1`?
  2. Your running total is declared before the loop and starts at 0. What breaks if it
     lives inside the loop, or starts at 1?
  3. Why is `(n / 2) * (n + 1)` wrong for `u64` while `(n * (n + 1)) / 2` is always
     exact? Which test catches the wrong one?
  4. (Spaced repetition) What's the difference between `//` and `///`, and what should
     a doc comment on a function tell the caller?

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
