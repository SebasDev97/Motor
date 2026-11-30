# Week 1: `Vec2` math library

> **For Claude**: every "Build" item describes **behaviour in words**. The student turns it
> into tests and implementation (Rule 0). Notes are for you. Never give away answers to
> comprehension questions before the student has tried.

## Week goal

A small, fully tested 2D vector library: the basis for everything that follows (positions,
velocities, directions). At the same time, typing Rust should start to feel familiar, and
the student should take their first measurements.

- **Rust concepts**: cargo, `#[test]`, `assert!`/`assert_eq!`, variables and mutability,
  scalar types, functions, expressions vs statements, control flow, structs, `impl`,
  methods vs associated functions, derive (`Debug`, `PartialEq`, `Clone`, `Copy`),
  operator traits, modules.
- **Algorithm focus**: simple loops (katas), working with floats, counting steps (big-O
  basics).
- **Performance focus**: debug vs release, the cost of a square root, struct size, a
  first timing experiment.
- **Done when**:
  - scalar helpers `clamp`, `approx_eq` and `lerp`;
  - `Vec2` with constructor, constants, `+`, `-`, unary `-`, scaling by a scalar (both
    sides), length, length², dot product, distance, normalize (with a deliberate choice
    for the zero vector) and lerp between vectors;
  - everything in its own module, with `cargo fmt` and `cargo clippy` clean;
  - ± 20+ tests, the kata crate with at least 5 katas, and the first entry in
    `performance-log.md`.

---

## Session 1: setup, diagnosis and first test

**Goal**: a working environment, a first level assessment, and the first own test from
red to green.

**Layout (± 2 hours)**
1. **Setup** (± 40 min): `setup.md` parts A, B and C. The student types everything.
2. **Diagnosis** (± 15 min): the questions from `profile.md` §Diagnosis. Record the
   outcome in `progress.md`.
3. **Reading** (± 25 min): Book §1.3 *Hello, Cargo!* and §11.1 *How to Write Tests*.
4. **Build** (± 35 min): see below.

**Comprehension questions after reading**
- What exactly does `cargo test` do before a single test runs?
- Why is the example test inside a module with `#[cfg(test)]`? What would happen without
  that line?
- What's the difference between `assert!` and `assert_eq!`? When do you use which?

**Build**
1. Explore the example test that `cargo init --lib` created. Have the student explain
   each part in their own words.
2. Make the test fail on purpose. Have the student read the output: what does it say,
   where, and why? (First practice of the compiler-error protocol.)
3. Remove the example code and start the first own function, **`clamp`**: limit a value
   to between a minimum and a maximum (floats).
   - A value inside the range stays the same.
   - A value below the minimum becomes the minimum.
   - A value above the maximum becomes the maximum.
   - A value exactly on a boundary stays that boundary.
   - Design question: what should happen when the minimum is larger than the maximum?
     The student decides and records the choice in a test, or in a note if they don't
     know yet how to test it.

**Performance question**: "`cargo test` and `cargo build` produce a *debug* build by
default. What do you think the difference with a *release* build is? We'll measure it in
session 5."

**Done when**: the environment works, `clamp` has at least 4 green tests, and commits are
made (`chore: initial project setup`, `feat(math): add clamp`).

**Notes for Claude**
- First session: set the tone. Every step is red → green → refactor → explain-back →
  commit, even for something small.
- If the student copies Book examples verbatim, have them explain every line.
- Afterwards (not before): point out that std also has `clamp` for floats. Ask how they
  could have found it (the std docs for `f32`). Let the student choose whether to use it
  or keep their own.

---

## Session 2: types, floats, functions and loops

**Goal**: use Rust's basic types and control flow fluently. Practice loops in the kata
crate. Compare floats safely.

**Reading** (± 30 min): Book §3.1 *Variables and Mutability*, §3.2 *Data Types*, §3.3
*Functions*, §3.5 *Control Flow* (pay close attention to the three kinds of loops).

**Comprehension questions**
- What's the difference between shadowing and `mut`? When do you choose which?
- Why does Rust have so many integer types (`i32`, `u8`, `usize`, …)? What is `usize`,
  and why does it exist?
- What's the difference between an expression and a statement? What does a semicolon at
  the end of a function's last line do?
- Why is `0.1 + 0.2 == 0.3` false? What does that mean for testing floats?

**Build: kata crate** (± 30 min, `setup.md` part D)
Follow the algorithm protocol: words, trace, edge cases, complexity, then TDD. Have the
student choose a loop form per kata and explain the choice.
1. Sum of all integers from 1 to n inclusive. (Edge cases: n = 0, n = 1.)
2. Factorial of n. (Edge case: n = 0. What happens with a large n? Overflow!)
3. Count how many numbers in a range are divisible by k.
4. Greatest common divisor of two numbers (Euclid's algorithm). Trace by hand on 48 and
   18 first.
5. Whether a number is prime. (Edge cases: 0, 1, 2, and large numbers. How far do you
   need to search?)

Do as many as fit. The rest are extra reps for later.

**Performance questions (with the katas)**
- Kata 1: "How many additions does your loop do for n = 1,000,000? Is there a way that
  doesn't depend on n?" (A closed formula. Keep both versions for session 5.)
- Kata 5: "How many divisions does your prime check do for a large prime? Can you halve
  that? Can you do much better?" (Up to the square root.)

**Build: engine** (± 40 min)
- **`approx_eq`**: two floats are "equal enough" when their difference is smaller than a
  given epsilon.
  - Equal values → true.
  - A difference smaller than epsilon → true.
  - A difference larger than epsilon → false.
  - Works for negative numbers, and argument order doesn't matter.
- **`lerp`** (linear interpolation) between a and b with factor t:
  - t = 0 gives a, t = 1 gives b, t = 0.5 gives the midpoint.
  - Design question: what does t outside [0, 1] do? Extrapolate or clamp? The student
    decides and tests the choice.
  - Use `approx_eq` in the tests for `lerp`.

**Done when**: at least 3 katas green (including kata 1 in two versions), and `approx_eq`
and `lerp` tested and committed.

**Notes for Claude**
- Loops are a weak spot. For every kata ask: "How many times does your loop run? What are
  the values after iterations 1 and 2?"
- Don't explain the difference between `0..n` and `0..=n`. Let the student discover it with
  a failing test.

---

## Session 3: structs and methods, `Vec2`

**Goal**: a custom type with data and behaviour, and a first encounter with ownership and
memory layout.

**Reading** (± 30 min): Book §5.1 *Defining and Instantiating Structs*, §5.2 *An Example
Program Using Structs*, §5.3 *Methods*. Skim Appendix C *Derivable Traits*.

**Comprehension questions**
- What's the difference between an associated function and a method? How do you call each?
- What do `self`, `&self` and `&mut self` mean as the first parameter? What happens to the
  caller in each case?
- Why does `assert_eq!` require your type to implement `PartialEq` and `Debug`?
- A Rust struct vs a C# `class` and a C# `struct`: what's similar, what isn't?

**Build: `Vec2`** (two f32 components, x and y)
- A constructor that stores x and y.
- A constant for the zero vector (and optionally one for (1, 1)).
- **length²**: (3, 4) gives 25.
- **length**: (3, 4) gives 5; the zero vector gives 0.
- **dot product**: perpendicular vectors give 0; for (1, 2) · (3, 4) the student can work
  out the expected number by hand.
- **distance** between two points: (0, 0) and (3, 4) are 5 apart, and the distance is the
  same in both directions.

**Ownership preview** (± 15 min): have the student pass a `Vec2` **by value** to a
function and use it again afterwards. What does the compiler say? Follow the compiler-error
protocol. Then: "What does `derive(Clone, Copy)` do? Why is it fine for `Vec2`? Would you
also do it for a struct containing a `Vec`?" The full explanation comes in week 2.

**Performance questions**
- "Why would length² exist if length already exists?" Let the student come up with
  performance: a square root is more expensive, and comparing distances works without one.
- "How many bytes is a `Vec2`? Predict, then check with `std::mem::size_of`." (Write the
  check as a test.) "What would it be with `f64`? What does that mean for 10,000 positions?"

**Done when**: `Vec2` with the methods above, all tested (using `approx_eq` where needed)
and committed.

**Notes for Claude**
- Length uses a square root. Let the student find out in the `f32` docs how.

---

## Session 4: traits and operators

**Goal**: make `Vec2` feel like a built-in type, with `a + b` instead of `a.add(b)`.

**Reading** (± 30 min):
- Book §10.2 *Defining Shared Behavior with Traits*, up to and including "Traits as
  Parameters".
- Book §20.2 *Advanced Traits*, the part on operator overloading.
- The std docs for `std::ops::Add`, `std::ops::Mul` and `std::ops::Neg`. Look at the
  examples there and ask: what is `Output`?

**Comprehension questions**
- What's the difference between a Rust trait and a C#/Java interface?
- What is the associated type `Output`, and why isn't it a generic parameter?
- Can you make both "vector times number" and "number times vector" work? What do you
  need to implement, and for which type? (Preview of the orphan rule.)

**Build**
- Add and subtract two vectors, per component.
- Negate a vector with unary minus.
- Vector times scalar and scalar times vector, with the same result.
- Optional: add-and-assign (`+=`).
- **normalize**: the result has length 1 and the same direction.
  - Design question: what about the zero vector? Return the zero vector, return an
    `Option`, or panic? Discuss the trade-offs. `Option` is a preview of week 2. The
    student decides and records the choice in a test.
- **lerp between vectors**: reuse the scalar `lerp`. What does that mean for duplication?

**Performance questions**
- "Does `a + b` cost more than adding the components by hand? Why (not)?" (Zero-cost
  abstraction; `Copy` types passed by value; inlining. Explain only after the student has
  guessed.)
- "Normalize divides by the length. How many square roots and divisions does that take?
  Could you do it with one division and a few multiplications?"

**Done when**: all operators and normalize tested and committed; clippy clean.

**Notes for Claude**
- Syntax examples in an unrelated domain help here, e.g. implementing a std trait for a
  `Recipe` type. Mind the check from `method.md` §2: the example must not be `Add` for a
  type with two numbers.
- Ask afterwards: "Which operator was hardest, and why?"

---

## Session 5: modules, cleanup, first measurement, quiz and reflection

**Goal**: organize the code neatly, take the first real measurement, and close the week.

**Reading** (± 20 min): Book §7.1 *Packages and Crates*, §7.2 *Control Scope and Privacy
with Modules*, §7.5 *Separating Modules into Different Files*. Skim the *Benchmarking*
chapter of *The Rust Performance Book*.

**Comprehension questions**
- What's the difference between a package, a crate and a module?
- Why can tests in the same file access private functions, but tests in `tests/` can't?
- What does `pub` decide? What happens if you forget it?

**Build** (± 35 min)
- Move the math into its own `math` module, with `Vec2` in its own file. The student
  decides the layout and explains it. All tests stay green. This is a refactor: no new
  behaviour.
- `cargo fmt` and `cargo clippy` clean. A naming review through questions (`method.md` §7).

**Optimization assignment** (± 30 min, in the kata crate)
1. **Predict**: kata 1 in two versions (loop vs closed formula) for a large n. Which is
   faster, and by what factor? And how much slower is a debug build than a release build?
2. **Measure**: time both versions with `std::time::Instant`, first with `cargo run`
   (debug), then with `cargo run --release`. The student writes the timing code. Use a
   small `main` or an example in the kata crate.
3. **Surprise**: in release, the loop may suddenly be about as fast as the formula, or
   take "0 ns". Ask: "What could the compiler have done? Is the result even used?" Let the
   student research it (hint ladder; docs: `std::hint::black_box`).
4. **Record** the result in `docs/performance-log.md`: machine, prediction, numbers,
   explanation. First fill in the *Machines* table with the student.

**Weekly quiz** (± 20 min, 5–8 questions). Example topics: expression vs statement, `mut`
vs shadowing, `Copy` vs move, `&self` vs `self`, what `Output` means in `Add`, why
`approx_eq`, `pub` and modules, the TDD cycle, debug vs release, why length² exists.

**Weekly reflection** in `progress.md` (± 10 min).

**Planning** (Claude, after the session): adjust `week-02-framebuffer/plan.md` based on
this week, and write `week-03-*/plan.md` and `progress.md` (`method.md` §10).
