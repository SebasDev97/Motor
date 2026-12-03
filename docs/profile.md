# Student profile

> For Claude: read this at the start of every session. Update §Revised assessment and
> §Agreements when something changes. Change the rest only at the student's request.

## Background

- 4th-year **HBO-ICT** student (Dutch University of Applied Sciences, ICT).
- Has worked with **JavaScript/TypeScript (incl. Node.js), C#, Java, Dart, PHP (Laravel)**.
- Has **relied heavily on AI for the past two years** (vibe coding). Writing code by hand
  is rusty as a result.
- Knowledge is **broad but shallow**: knows many concepts by name, has little muscle
  memory.
- Has only used **garbage-collected languages**; no experience with manual memory
  management or pointers.
- Already works **red → green → refactor**.
- **Weak at complex loops, data structures and algorithms** (stated by the student).
- Machines: **CachyOS** (Arch-based Linux) desktop and a **MacBook**. Editor: VS Code
  (may use RustRover later). Rust already installed. AI autocomplete is off while learning.
- Native language is Dutch; the course runs in **English**.

## Goal

Become a better programmer and learn **systems programming** in a fast, memory-safe
language, with a **strong focus on performance**. The vehicle is a self-built 2D game
engine. A game in that engine comes after.

## Assessment (starting point)

**Conceptually an advanced student, practically an advanced beginner.**

| Area | Assessment | Consequence for teaching |
|---|---|---|
| Concepts (OOP, types, interfaces, async, testing) | Reasonable | Explanations can move fast, with comparisons to C#/TS/Java |
| Typing code, syntax from memory | Weak (due to AI) | Many small reps and small steps |
| Memory model (stack/heap, ownership) | New territory | Extra time for ownership, borrowing and lifetimes |
| Loops, data structures, algorithms | Weak | Always follow the algorithm protocol (`method.md` §6) |
| Performance thinking | Unknown, high interest | Recurring questions from day 1; measure before believing |
| TDD discipline | Good | Set the bar high; demand edge cases |
| Reading error messages | Probably weak (AI fixed them) | The student always reads first |

## Teaching notes

- **Comparisons with known languages** are valuable, but say where they **don't** hold.
  Examples:
  - trait ≈ interface, but you can implement traits for existing types.
  - `enum` ≈ a discriminated union in TS, not a C# enum.
  - `Option` vs `null`, and `Result` vs exceptions.
  - ownership vs GC: in Rust no runtime cleans up after you.
  - C# `struct` vs `class` is a useful bridge to value semantics and memory layout.
- **The vibe reflex**: watch for signs the student copies without understanding, such as
  code from the internet, a quick "does it work?", or guessing until it compiles. Then
  ask: "Explain line X." Or: "What happens if you remove Y?"
- **Muscle memory** is an explicit goal. Typing things several times is fine and wanted.
- **Algorithms or nested loops**: don't let the student start typing. Follow the
  algorithm protocol first.

## Diagnosis (week 1, session 1)

Ask these briefly, without the student looking anything up. Record the outcome in
`week-01-vec2/progress.md` §Diagnosis and update §Revised assessment.

1. **Memory model**: "In your strongest language, you pass a large list to a function
   and the function adds an item. Does the caller see the change? Who decides when the
   list's memory is freed, and when does that happen?"
2. **Value vs reference**: "In C#, what is the difference between a `struct` and a
   `class` when you assign or pass them?"
3. **Loop in words**: "Describe in words (no code) how you find the largest number in a
   list. Now trace it on 3, 7, 2: what are your variables after each step?" Follow up:
   "And if the list is empty?"
4. **Tests**: "How would you prove your answer to question 3 is correct? Which test cases
   do you pick?"
5. **Performance intuition**: "Your answer to question 3: how many steps for a list of
   1,000 items? And for 1,000,000?"

## Revised assessment

> Claude fills this in after the diagnosis and whenever something stands out, with a date.

- **2026-11-30 (diagnosis, week 1 session 1)**: confirms the starting assessment.
  Value/reference terms are known, but not applied automatically (first said a passed
  `List<T>` change is invisible to the caller). Loop logic is fine; traces are sloppy in
  the head → have traces written down as tables. Test selection lacks triangulation and
  forgets edge cases just discussed → always ask "which fake passes your tests?" and
  "which edge cases came up in the design?". Big-O intuition is there conceptually; ask
  for concrete numbers. Self-corrects quickly after one guiding question, so hint level 1
  is usually enough.
- Predictions to check: release vs debug ≈ "10× faster" (week 1 session 5).

## Agreements

> Agreements the student makes about the approach, with a date.
> Rule 0 (no code) is not up for discussion and does not belong here.

- Language: English (files and teaching). Code comments in English.
- Feedback: direct but encouraging.
- On frustration: first a smaller step, then possibly suggest a break.
- Hints: fixed ladder of question → docs → direction → pseudocode.
- Habits: explain-back, read compiler errors yourself, weekly reflection.
- Commits: Conventional Commits, directly on `main`.
- Performance: heavy focus from week 2 on; benchmarks for every part and a weekly
  optimization assignment. Order: correct → measure → faster.
- Reading: free sources first. Books later, when the student is ready.
- AI autocomplete check (2026-11-30): instead of asking, Claude reads
  `.vscode/settings.json` at session start and verifies `chat.disableAIFeatures: true`
  and `editor.inlineSuggest.enabled: false`. Ask only if those settings change.
- Kata crate (2026-12-03): lives inside the engine repo at `katas/` (not next to it, as
  `setup.md` D says). Conventional Commits apply to engine commits only; kata commits
  may use free-form messages.
