# Roadmap: 2D game engine in Rust

> 12 weeks at a glance. Each week has **5 sessions of ± 2 hours**, reading included.
> With the performance focus some weeks take 6 (see `method.md` §9). Only the next weeks are
> detailed per session in `docs/week-NN-*/plan.md`. The rest is outlined here and adjusted
> based on progress.

---

## Architecture principles (for the whole course)

1. **One library crate** for the engine. Demos live in `examples/` and run with
   `cargo run --example name`. Benchmarks live in `benches/`. In week 12 it becomes a
   Cargo workspace with a separate crate for the game.
2. **Functional core, imperative shell.** Logic (math, drawing into a buffer, collision,
   timing) is pure, testable code. The window, file system and clock are a thin layer
   around it. That keeps almost everything test-driven, and also benchmarkable without a
   window. A framebuffer is just memory, so you can test pixels.
3. **Build it yourself rather than use crates.** The only external crates are `minifb`
   (window, pixel buffer and input) and, from week 2, `criterion` (benchmarks) as a
   dev-dependency. The student builds everything else: math, rendering, image parsing,
   fonts, entities and collision.
4. **Software rendering.** Everything is drawn into the student's own `Vec` of pixels;
   `minifb` only shows it. A GPU backend (`wgpu`) is a possible extension after week 12.
5. **2D.** 3D is a possible later phase, well after week 12.
6. **Performance from the start.** Correct → measure → faster (`CLAUDE.md` Rule 3). From
   week 2, every part gets benchmarks, and the benchmarks stay as a regression safety net.
   The target: the engine stays comfortably within the 16.6 ms frame budget at 640×360.

---

## Overview

| Week | Engine part | Rust concepts | Algorithm / DS focus |
|---|---|---|---|
| 1 | `Vec2` math library | cargo, `#[test]`, types, functions, structs, `impl`, operator traits, `Copy`, modules | Simple loops (katas), big-O basics |
| 2 | Framebuffer & colors | **ownership & borrowing**, `Vec`, slices, `Option`, `match` | 2D → 1D indexing, nested loops, bit manipulation |
| 3 | Window + game loop | crates, `cargo add`, `std::time`, examples, integration tests | Fixed-timestep accumulator |
| 4 | Drawing primitives | integer types & casting, ranges, iterators | Bresenham, midpoint circle, clipping |
| 5 | Sprites & image parsing | `Result`, `?`, custom error types, `std::fs`, byte slices | Parsing binary formats, alpha blending |
| 6 | Input system | enums, `HashMap`/`HashSet`, `derive(Hash, Eq)`, `From`/`Into` | Edge detection, lookup tables |
| 7 | Entity storage (ECS-lite) | generics, **lifetimes**, split borrows | Generational indices, free list, SoA vs AoS |
| 8 | Collision & physics | traits & trait bounds, enum vs trait | AABB/circle tests, spatial grid |
| 9 | Scenes & resources | trait objects (`Box<dyn>`), `Rc`, `RefCell`, `Drop` | Stack, state machine, handles |
| 10 | Text rendering | `&str` vs `String`, UTF-8, `const`, `include_bytes!` | Glyph lookup, word wrapping |
| 11 | Performance deep dive | profilers, threads, `Send`/`Sync`, auto-vectorization | Profiling, parallelism, total frame budget |
| 12 | API & crate design | `pub`, re-exports, docs & doc tests, workspaces | — |

---

## Performance per week

Every week ends with an **optimization assignment**: predict, measure, one change, measure
again, record in `performance-log.md` (`method.md` §11). The "Emphasis" column shows the
focus, but all four recurring questions come back every week.

| Week | Benchmarks | Optimization assignment | Emphasis |
|---|---|---|---|
| 1 | No `criterion` yet: time with `std::time::Instant` in the kata crate | A loop vs a closed formula (sum 1..n), in debug vs release. And: why is the loop suddenly just as fast in release? | Big-O, debug vs release, `size_of::<Vec2>()` |
| 2 | Set up `criterion`. `clear`, filling the buffer via `set_pixel`, checkerboard | Loop order (row-first vs column-first), and filling a slice at once vs `set_pixel` per pixel | Cache, bounds checks, `Vec<Color>` vs `Vec<u32>` |
| 3 | Measure frame time in the game loop (update and render separately) | Zero allocations per frame: reuse buffers instead of creating them every frame | Frame budget, allocations |
| 4 | Lines, rects and circles, from small to screen-filling | `fill_rect` per row as a slice vs per pixel, and clip once vs check per pixel | Bounds checks, algorithm complexity |
| 5 | Blit and alpha blending; parsing a large file | Integer vs float blending, and fast paths for fully transparent or fully opaque | Arithmetic cost per pixel, allocations while parsing |
| 6 | Looking up input state | `HashMap` vs an array indexed by enum value | Hashing cost, constant factors vs big-O |
| 7 | Iterating over 1k, 10k and 100k entities | Array of structs vs struct of arrays | Cache, `size_of`, `Option` layout |
| 8 | Collision checks with 100, 1,000 and 10,000 objects | Naive O(n²) vs a uniform grid broad phase | Making big-O visible in charts |
| 9 | Scene update via `Box<dyn>` vs generics/enum | Dynamic vs static dispatch | Indirection, inlining |
| 10 | `draw_text` with an FPS counter | No `String` allocation per frame; glyph lookup via a table | Allocations, lookup cost |
| 11 | Profiling a full demo scene | Profiler-driven: tackle the biggest hotspot; then parallel rendering | Reading profilers, threads, auto-vectorization |
| 12 | All benchmarks as a regression suite | A performance section in the README with the key numbers | Where the engine stands vs the budget |

---

## Per week

### Week 1: `Vec2` math library
- **Goal**: a small, fully tested 2D vector library.
- **Done when**: `Vec2` with constructor, constants, add/subtract/negate/scale via
  operators, length, dot product, distance, normalize (with a deliberate choice for the
  zero vector) and lerp. Plus scalar helpers `clamp`, `approx_eq` and `lerp`. All in its
  own module, clippy-clean, ± 20+ tests. Also a separate kata crate with loop exercises,
  and the first measurements (debug vs release, loop vs formula) in the performance log.
- **Detailed in** `week-01-vec2/plan.md`.

### Week 2: Framebuffer & colors
- **Goal**: a pixel buffer in memory you can draw on and export as an image, with the
  first real benchmarks.
- **Done when**: a `Color` type with packing/unpacking to `minifb`'s `0RGB` format. A
  `Framebuffer` with dimensions, `clear`, `set_pixel`/`get_pixel` with chosen
  out-of-bounds behaviour, and access as a slice. A test pattern (checkerboard) and PPM
  export: the student opens their first self-rendered image. `criterion` set up, with
  benchmarks and the loop-order experiment logged.
- **Detailed in** `week-02-framebuffer/plan.md` (6 sessions).

### Week 3: Window & game loop
- **Goal**: the framebuffer in a real window, with a loop that updates in fixed time steps.
- **Build**:
  - a `minifb` window as a thin shell;
  - a fixed-timestep accumulator as pure, testable logic (input: elapsed time; output:
    number of updates and an interpolation factor);
  - a clock abstraction so time is testable;
  - ESC closes the window;
  - a first demo in `examples/` with a moving square;
  - frame-time measurement (update and render separately), shown in the console or title.
- **Read**: Book §7 (review), §11.3, §14.1. *Fix Your Timestep!* (Glenn Fiedler). *Game
  Programming Patterns*: Game Loop, Double Buffer. The `minifb` docs.
- **Done when**: the window opens, pixels move at a speed independent of the frame rate,
  the accumulator is fully tested, and the frame loop allocates nothing per frame.

### Week 4: Drawing primitives
- **Goal**: lines, rectangles and circles that clip neatly at the buffer edges.
- **Build**: horizontal and vertical lines, Bresenham lines in all directions, filled and
  outlined rectangles, circles (midpoint circle algorithm). Everything must clip. Stretch:
  filled triangles with a scanline approach.
- **Rust**: `i32` vs `usize`, `as` and its pitfalls, `checked_*`/`saturating_*`, ranges,
  iterators (Book §13.1–13.2).
- **Note**: an algorithm-heavy week. Follow the algorithm protocol strictly and trace each
  line on paper first.
- **Done when**: every primitive has pixel-level tests, including partly and fully
  off-screen; a demo draws a scene; benchmarks show row-wise filling beats per-pixel.

### Week 5: Sprites & image parsing
- **Goal**: load images and draw them onto the framebuffer quickly.
- **Build**:
  - the student's own parser for PPM (P6, binary) and uncompressed BMP (24/32-bit), with
    a custom error enum;
  - an `Image`/`Sprite` type;
  - blitting with clipping;
  - transparency via a color key;
  - alpha blending.
- **Rust**: Book §9 (all), `impl Display` and `std::error::Error`, `std::fs`,
  `u32::from_le_bytes`, byte slices.
- **Done when**: broken files give clean errors (tested with bytes inside the test), a
  demo shows sprites, alpha blending is tested on known values, and blit/blend are
  benchmarked.

### Week 6: Input system
- **Goal**: an input layer of the student's own, independent of `minifb`.
- **Build**: the student's own `Key` and `MouseButton` enums with an adapter from
  `minifb`; the states "down", "just pressed" and "just released" (edge detection:
  previous vs current frame); mouse position; action mapping (e.g. action "Jump" ← Space
  or W).
- **Rust**: Book §6 (review), §8.3, §19, `derive(Hash, Eq, PartialEq)`, `From`/`Into`.
- **Read**: *Game Programming Patterns*: Command.
- **Done when**: all state transitions are tested without a window, and a demo controls a
  sprite.

### Week 7: Entity storage (ECS-lite)
- **Goal**: manage many game objects without fighting the borrow checker.
- **Build**: a generational index allocator (spawn, despawn, detecting "dead" handles),
  storage per component, a simple query (e.g. all entities with position and velocity),
  and systems as functions.
- **Rust**: Book §10 (all, with emphasis on lifetimes), multiple `&mut` borrows and how to
  split them, `Option` combinators.
- **Read**: Catherine West, RustConf 2018 keynote (blog). *Game Programming Patterns*:
  Component, Data Locality.
- **Done when**: reused slots never return the wrong entity (tested), and a demo shows
  10,000+ moving entities within the frame budget.

### Week 8: Collision & simple physics
- **Goal**: detect and resolve collisions.
- **Build**: point-in-rect, AABB vs AABB, circle vs circle, AABB vs circle, penetration
  depth and resolution, Euler integration and gravity. A uniform grid as broad phase.
- **Rust**: traits and trait bounds; the design question "enum or trait for shapes?" and
  its trade-offs.
- **Read**: MDN *2D collision detection*. *Game Programming Patterns*: Spatial Partition.
- **Done when**: all collision functions are tested with edge cases (touching vs
  overlapping), a demo shows bouncing balls, and benchmarks show the grid vs naive
  crossover point.

### Week 9: Scenes & resource management
- **Goal**: menus, levels and pause as separate scenes; load assets only once.
- **Build**: a `Scene` trait (input, update, render), a scene stack (push/pop, e.g. a pause
  menu), and a resource manager with handles (reusing the generational indices).
- **Rust**: Book §15 and §18.2, `dyn` vs generics, `Rc`/`RefCell` and why handles are
  often better, `Drop`.
- **Read**: *Game Programming Patterns*: State.
- **Done when**: scene transitions are tested, and a demo has menu → game → pause.

### Week 10: Text rendering
- **Goal**: text on screen, and a debug overlay.
- **Build**: a bitmap font (a fixed-width glyph atlas in the student's own image format or
  as embedded bytes), `draw_text`, and an FPS counter / debug overlay. Stretch: word
  wrapping.
- **Rust**: Book §8.2, `&str` vs `String`, `chars()` vs `bytes()`, why you can't index a
  string with a number, `const`/`static`, `include_bytes!`.
- **Done when**: text layout is tested (glyph positions), and the overlay shows FPS and
  frame time without allocating per frame.

### Week 11: Performance deep dive
- **Goal**: from micro-benchmarks to the whole picture: where does the frame time go?
- **Build**:
  - profile a full demo scene with a sampling profiler (`samply` works on both machines;
    `perf` on Linux) and read the flame graph;
  - tackle the biggest hotspot that the profiler shows (not the one you guess);
  - parallel rendering: split the framebuffer into row bands across threads (`std::thread`
    scoped threads) and measure the speed-up;
  - auto-vectorization: does the compiler use SIMD for `clear` or blending? Check the
    assembly with Compiler Explorer and explain the result.
- **Rust**: Book §16, `Send`/`Sync`, `std::thread::scope`, release profile settings (Book
  §14.1), `#[inline]`, bounds-check elimination.
- **Read**: *The Rust Performance Book* (profiling chapters), *Game Programming Patterns*:
  Data Locality (review).
- **Done when**: a before/after profile of the demo scene, a measured speed-up from
  threads (with an explanation of why it isn't N×), and a frame-budget table per engine
  part in the performance log.

### Week 12: API & crate design, and the move to the game
- **Goal**: make the engine usable as a library.
- **Build**: a review of the public API, `///` docs and doc tests, `cargo doc`, a
  `prelude` module with `pub use`, a README with a performance section, and the conversion
  to a Cargo workspace (`engine` + `game`). Then a design document for the game in `docs/`.
- **Rust**: Book §7 (review), §14.2–14.3, *Rust API Guidelines*.
- **Done when**: `cargo doc` produces clean documentation, the game crate uses only the
  public API, and all benchmarks still run as a regression suite.

---

## Phase 2: the game (after week 12)

Only once the engine stands. The student picks the genre then. Claude helps scope it
through questions, such as which engine parts are missing. Same rules, weekly structure,
TDD and performance discipline.

## Possible extensions (later, only if the student wants)

- Camera/viewport and scaling, sprite animation, tilemaps
- Audio (own WAV parser, then an audio backend)
- A GPU backend with `wgpu` (*Learn Wgpu*)
- Explicit SIMD
- 3D (software rasterizer)
