# Week 2: Framebuffer & colors

> **For Claude**: behaviour in words; the student writes tests, code and benchmarks
> (Rule 0). Adjust this plan at the end of week 1 based on `week-01-vec2/progress.md`. If
> ownership was a struggle in week 1 session 3, plan more reps in session 1.
> This week has **6 sessions**: the performance focus gets its own session.

## Week goal

A **pixel buffer in memory**: the canvas the whole engine will draw on. By the end of the
week the student opens their **first self-rendered image** and has **real benchmarks**
with a logged optimization. This is also the week of **ownership and borrowing**, the heart
of Rust.

- **Rust concepts**: stack vs heap, ownership, move vs copy, `Drop`, references and
  borrowing (`&` and `&mut`), slices, `Vec`, `Option`, `match`, `if let`, integer types
  and casting, bit operators, a first look at `Result`, dev-dependencies, release profiles.
- **Algorithm focus**: 2D coordinates to a 1D index (row-major), nested loops, bit
  manipulation.
- **Performance focus**: heap allocation of the buffer, memory layout and cache (loop
  order), bounds checks per pixel, the frame budget at 640×360.
- **Done when**:
  - a `Color` type (red, green, blue and alpha as `u8`) with packing/unpacking to the
    `0RGB` format `minifb` expects (top 8 bits ignored, then R, G, B);
  - a `Framebuffer` with width, height and pixels, with `clear`, `set_pixel` and
    `get_pixel` with deliberately chosen out-of-bounds behaviour, and access to the pixels
    as a slice;
  - a checkerboard test pattern;
  - PPM export, first as bytes in memory (testable), then to a file;
  - `criterion` set up with benchmarks for `clear`, a full fill via `set_pixel`, and the
    checkerboard, at 640×360;
  - the loop-order and fill experiments in `performance-log.md`;
  - everything tested and clippy-clean.

---

## Session 1: ownership, and the `Color` type

**Goal**: really understand the ownership model, and a first type with bit manipulation.

**Reading** (± 30 min): Book §4.1 *What is Ownership?*, all of it, slowly.

**Comprehension questions**
- What's the difference between the stack and the heap? Where does a `Vec2` live? A
  `String`?
- What are the three ownership rules? Explain them in your own words.
- What's the difference between move and copy? Why is `Vec2` from week 1 `Copy` and a
  `String` isn't?
- Link to the diagnosis: "In week 1 you said that in your language [answer]. How does that
  work in Rust? Who cleans up, and when?"

**Ownership puzzles** (± 20 min): Claude gives 4–6 short snippets in an **unrelated
domain**, e.g. book titles as `String`s or a list of names (see `method.md` §2). Per
snippet Claude asks: "Does this compile? If not, which error do you expect, and on which
line?" The student checks in the kata crate and reads the error themselves.

**Build: `Color`** (± 50 min)
- A color has four components from 0–255: red, green, blue and alpha.
- A few constants: black, white, red, green, blue.
- **Packing** to a `u32` in `0RGB` format. Red (255, 0, 0) is then the number with only
  bits 16–23 set. The student first writes out the bits for one example color by hand
  (algorithm protocol).
- **Unpacking** a `u32` back to a color. Design question: which alpha do you get back?
- **Round trip**: packing then unpacking gives the same color (taking the alpha choice
  into account).

**Performance questions**
- "How many bytes is a `Color`? And a `u32`? Predict, then check with `size_of` in a test."
- "Packing costs a few shifts and ORs. If you pack every pixel every frame at 640×360, how
  many operations is that per second at 60 FPS? Is that a problem?" (Keep the answer for
  session 2's design question.)

**Done when**: puzzles done, `Color` tested and committed, and the student can explain move
vs copy without help.

**Notes for Claude**
- Bit operators are in Book Appendix B. Point there; don't explain them.
- On shifts ask: "What happens if you shift a `u8` left before converting it to `u32`?"
  Let the student discover it with a test.

---

## Session 2: `Vec` and the framebuffer basics

**Goal**: a buffer of pixels on the heap, and deriving the index formula yourself.

**Reading** (± 25 min): Book §8.1 *Storing Lists of Values with Vectors*. *Game Programming
Patterns*: **Double Buffer**, only the "Motivation" section (concept).

**Comprehension questions**
- What's the difference between an array `[T; N]`, a `Vec<T>` and a slice `&[T]`?
- Why can't the compiler check whether `v[10]` is valid? What happens at runtime? And what
  does `.get(10)` do differently?
- Design question: store pixels as `Vec<Color>` or as `Vec<u32>`? Look ahead: in week 3
  `minifb` wants a slice of `u32`. What does each choice cost (memory, conversion per
  frame)? Use the numbers from session 1.

**Algorithm protocol: the index formula** (± 15 min)
- Draw a grid 4 wide and 3 high on paper. Number the cells row by row from 0.
- Which index has (0, 0)? (3, 0)? (0, 1)? (2, 2)? And the last cell?
- Let the student derive the formula and write it down in words. Don't give it.

**Build**
- A new framebuffer with a width, a height and a fill color:
  - has exactly width × height pixels;
  - every pixel has the fill color;
  - width and height can be queried.
- A (private) helper that turns x and y into an index. Test the four corners and a point
  in the middle, with the same values as on paper.
- Design question: what should happen with width or height 0?

**Performance questions**
- "Where do the pixels live, stack or heap? How many bytes for 640×360? How many
  allocations does creating the buffer take?"
- "What's the difference between creating a `Vec` with all its elements at once and
  pushing them one by one? Look up `Vec::with_capacity`. How many allocations does
  repeated `push` cause?"

**Done when**: the framebuffer can be created, the index helper is tested, and everything
is committed.

**Notes for Claude**
- For every test ask: "Which value do you expect, and how did you compute it?"
- If the student computes width × height with `u32`, ask what happens with a very large
  buffer.

---

## Session 3: bounds, `Option` and `match`

**Goal**: handle coordinates outside the buffer safely, and learn to think in "maybe a
value".

**Reading** (± 30 min): Book §6.1 *Defining an Enum* (focus on `Option`), §6.2 *The match
Control Flow Construct*, §6.3 *Concise Control Flow with if let and let...else*.

**Comprehension questions**
- How does `Option` relate to `null` in C# or TypeScript? What does the compiler enforce
  that C# doesn't?
- Why must a `match` be exhaustive? What's the benefit?
- Design question: what should `set_pixel` do outside the buffer? Panic, silently ignore,
  or return something? And `get_pixel`? Look ahead: in week 4 we draw lines that are half
  off-screen.
- Design question: which type for coordinates, `usize` or `i32`? What happens to a line
  that starts left of the screen (negative x)? Can the choice still change later?

**Build**
- `get_pixel` returns the color at (x, y), with the out-of-bounds behaviour the student
  chose.
- `set_pixel` sets the color at (x, y). Afterwards `get_pixel` returns that color.
- Edge cases as tests: x exactly equal to the width, y exactly equal to the height, very
  large values, and negative values if the student chose `i32`.
- `set_pixel` outside the buffer changes no pixel at all (if that's the choice).

**Performance questions**
- "Filling the whole buffer with `set_pixel` does a bounds check per call. How many checks
  is that at 640×360? And then indexing the `Vec` checks again. How many in total?"
- "Is a bounds check expensive? Predict. We'll measure it in session 6."

**Done when**: the out-of-bounds behaviour is deliberately chosen, explained and fully
tested.

**Notes for Claude**
- The `usize` vs `i32` choice is a real design decision. Have the student put the
  trade-off into words, and record the choice in `progress.md` so you can come back to it
  in week 4.
- A common mistake is a bounds check with `<=` instead of `<`. Let the edge-case tests
  catch it; don't point it out in advance.

---

## Session 4: borrowing, slices and nested loops

**Goal**: understand why the borrow checker refuses certain things, and build the first
nested-loop algorithm.

**Reading** (± 30 min): Book §4.2 *References and Borrowing*, §4.3 *The Slice Type*.

**Comprehension questions**
- What's the rule for `&` and `&mut` at the same time? Why does it exist? (Think of data
  races, and a `Vec` that grows while someone holds a reference into it.)
- Why is "return the pixels as a slice" better than returning the `Vec` itself, or a copy?
- What's the difference between `&[u32]` and `&mut [u32]` as a return type, and what does
  that mean for the caller?

**Build**
- `clear` fills the whole buffer with one color.
- Read-only access to all pixels as a slice. Its length is width × height.
- **Checkerboard** with a given cell size and two colors. Follow the algorithm protocol
  strictly:
  1. In words: when does a pixel get color A, and when color B?
  2. By hand: a 4×4 buffer with cell size 2. Color every pixel on paper.
  3. Edge cases: cell size 1, a cell size larger than the buffer, a buffer that's not a
     multiple of the cell size. (Cell size 0: then what?)
  4. Complexity: how many pixels are touched? Does the cell size change that?
  5. Tests on specific pixels: (0,0), (1,0), (2,0), (0,2) and (2,2), plus the edge cases.
- Optional: a horizontal gradient from black to white (integer arithmetic and casting).

**Borrow-checker exercise** (± 10 min): have the student hold a reference to the pixels
while calling `set_pixel`. Predict first, then read the error (protocol), and explain why
Rust refuses.

**Performance questions**
- "In the checkerboard: which loop is the outer one, rows or columns? Draw the memory
  order of a 4×4 buffer. Which variant walks through memory in order?" (Measured in
  session 6.)
- "Does `clear` need a bounds check per pixel? Look at the methods on slices. Is there one
  that fills everything at once?"

**Done when**: `clear`, slice access and the checkerboard are tested, and the student can
explain the borrow rule using their own error.

**Notes for Claude**
- Nested loops are the weak spot. While tracing, ask: "What are x and y in iteration 5?
  Which index is that?" Use the debugger (`setup.md` part G) if the student gets stuck.

---

## Session 5: PPM export

**Goal**: see the first image the student rendered themselves.

**Reading** (± 25 min): the Netpbm PPM specification (`resources.md`), focusing on the
header and the difference between P3 (text) and P6 (binary). Also the start of Book §9.2
*Recoverable Errors with Result*, up to "Propagating Errors".

**Comprehension questions**
- Why do we split "make the image bytes" (pure) from "write to a file" (IO)? What does that
  mean for testability? (Functional core, imperative shell: see `roadmap.md`.)
- What is `Result`, and how does it differ from an exception in C# or Java?
- What could go wrong when writing a file?

**Build** (± 70 min)
- **To PPM bytes in memory** (choose P3 or P6 and justify):
  - The header is correct for a 2×1 buffer (magic number, width, height, max value).
  - Pixel data is in the right order (row by row) and has the right length.
  - Alpha is ignored. Why? Can PPM store alpha?
- **Write to a file**: a function that takes a path and returns a `Result`. Not tested
  automatically; the student checks it by hand. Write output to the `out/` folder.
- **Manual check**: render a checkerboard, export it, open it in an image viewer.

**Performance questions**
- "P3 or P6: which file is bigger for 640×360, and by how much? Which is faster to write?
  Why?"
- "How many allocations does your export do? Could the output buffer's size be known in
  advance?"

**Done when**: the export is tested, the first image is open on screen, and everything is
committed.

---

## Session 6: benchmarks, optimization assignment, quiz and reflection

**Goal**: set up real benchmarks, run the first optimization experiments, and close the
week.

**Reading** (± 20 min): the *Getting Started* chapter of the criterion book. Book §14.1
*Customizing Builds with Release Profiles*. *Game Programming Patterns*: **Data Locality**,
the start up to the section on the CPU cache.

**Comprehension questions**
- Why does criterion run a function many times instead of once? What is a warm-up for?
- What's the difference between the `dev` and `release` profiles? Which one does
  `cargo bench` use?
- What is a CPU cache, and why does the order in which you walk through memory matter?

**Build: benchmarks** (± 25 min, `setup.md` part H)
- Set up criterion as a dev-dependency, with a benchmark file in `benches/`.
- Benchmarks at **640×360**: `clear`, filling the whole buffer via `set_pixel`, and the
  checkerboard.
- Ask: "Do the results make sense compared to the frame budget? What percentage of 16.6 ms
  is a `clear`?"

**Optimization assignment** (± 40 min). Per experiment: predict, measure, one change,
measure again, record in `performance-log.md`. Tests stay green throughout.
1. **Loop order**: checkerboard with rows as the outer loop vs columns as the outer loop.
   Predict the factor first. Explain the result with the cache.
2. **Fill strategy**: `clear` via a loop of `set_pixel` vs filling the slice at once.
   Which costs are you removing (bounds checks, index computation, function calls)?
3. Optional: a larger buffer (e.g. 1920×1080). Does the loop-order difference grow? Why?

Commit each kept optimization separately (`perf(framebuffer): …`).

**Weekly quiz** (± 20 min, 5–8 questions). Topics: the ownership rules, move vs copy vs
borrow, `&` vs `&mut`, slices, `Option` vs `null`, exhaustive `match`, the index formula,
why IO is separated from logic, why loop order matters, what `cargo bench` measures.

**Weekly reflection** in `progress.md`.

**Planning** (Claude, after the session): adjust week 3's plan and write the plan and
progress file for week 4 (`method.md` §10). Carry over the coordinate-type choice
(`usize`/`i32`) and the benchmark results into week 4's planning.
