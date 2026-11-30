# Resources

> For Claude: point to sources as specifically as possible, with a section number and a
> concrete purpose ("Read §4.2 up to 'Mutable References'"). Free sources only at first.
> Suggest books only when the student is ready (see bottom).

## Core (free)

| Resource | Link | Use |
|---|---|---|
| **The Rust Programming Language** ("the Book") | https://doc.rust-lang.org/book/ | Primary reading. Sections are called "Book §x.y". Offline: `rustup doc --book` |
| **Rust by Example** | https://doc.rust-lang.org/rust-by-example/ | Short examples per concept, useful next to the Book |
| **Standard library docs** | https://doc.rust-lang.org/std/ | Learning to read docs is a goal in itself. Offline: `rustup doc --std` |
| **Rustlings** | https://rustlings.rust-lang.org/ | Syntax drill, as a warm-up or for extra reps |
| **Comprehensive Rust** (Google) | https://google.github.io/comprehensive-rust/ | Compact course; a good second explanation when the Book doesn't land |
| **The Cargo Book** | https://doc.rust-lang.org/cargo/ | Cargo, dependencies, workspaces, profiles |
| **Clippy lints** | https://rust-lang.github.io/rust-clippy/ | Look up why clippy complains |
| `rustc --explain EXXXX` | in the terminal | Explanation for every error code |

## Book: sections per week

| Week | Sections |
|---|---|
| 1 | §1.1–1.3, §3.1–3.5, §5.1–5.3, §7.1–7.2 and §7.5, §10.2 (start), §11.1, Appendix C, §20.2 (operator overloading) |
| 2 | §4.1–4.3, §6.1–6.3, §8.1, §9.2 (start), §14.1, Appendix B (operators) |
| 3 | §7 (review), §11.3, §14.1 |
| 4 | §13.1–13.2, §3.2 (review integer types) |
| 5 | §9.1–9.3 |
| 6 | §8.3, §19 |
| 7 | §10.1–10.3 |
| 8 | §10.2 (review), §18.2 |
| 9 | §15, §18.2–18.3 |
| 10 | §8.2 |
| 11 | §13.4, §14.1, §16 |
| 12 | §14.2–14.3 |

## Performance (free)

| Resource | Link | Week |
|---|---|---|
| **The Rust Performance Book** (Nicholas Nethercote) | https://nnethercote.github.io/perf-book/ | From 1: read the chapter matching the week's topic (benchmarking, build configuration, heap allocations, bounds checks, profiling) |
| **Criterion.rs book** | https://criterion-rs.github.io/book/ | 2: *Getting Started*; later: comparing functions, HTML reports |
| **`std::hint::black_box`** | https://doc.rust-lang.org/std/hint/fn.black_box.html | 1–2: why the compiler can make your benchmark meaningless |
| **`std::mem::size_of`** | https://doc.rust-lang.org/std/mem/fn.size_of.html | 1, 2, 7: struct sizes, padding, `Option` layout |
| **samply** | https://github.com/mstange/samply | 3 (first use), 11 (in depth) |
| **Compiler Explorer** | https://godbolt.org | 11: inspect assembly, check auto-vectorization |
| *Game Programming Patterns*: **Data Locality** | https://gameprogrammingpatterns.com/data-locality.html | 2 (loop order), 7, 11 |

## Game engine & game development (free)

| Resource | Link | Week |
|---|---|---|
| **Game Programming Patterns** (Robert Nystrom) | https://gameprogrammingpatterns.com/contents.html | Double Buffer (2–3), Game Loop (3), Command (6), Component and Data Locality (7, 11), Spatial Partition (8), State (9) |
| **Fix Your Timestep!** (Glenn Fiedler) | https://gafferongames.com/post/fix_your_timestep/ | 3 |
| **minifb** | https://github.com/emoon/rust_minifb (docs: https://docs.rs/minifb) | 3 |
| **RustConf 2018 closing keynote** (Catherine West): ECS and generational indices | https://kyren.github.io/2018/09/14/rustconf-talk.html | 7 |
| **2D collision detection** (MDN) | https://developer.mozilla.org/en-US/docs/Games/Techniques/2D_collision_detection | 8 |
| **Rust API Guidelines** | https://rust-lang.github.io/api-guidelines/ | 12 |
| **Learn Wgpu** (for later) | https://sotrh.github.io/learn-wgpu/ | Extension |

## Algorithms & formats

| Resource | Link | Week |
|---|---|---|
| **Netpbm PPM format** | https://netpbm.sourceforge.net/doc/ppm.html | 2, 5 |
| **Bresenham's line algorithm** (Wikipedia) | https://en.wikipedia.org/wiki/Bresenham%27s_line_algorithm | 4 |
| **Midpoint circle algorithm** (Wikipedia) | https://en.wikipedia.org/wiki/Midpoint_circle_algorithm | 4 |
| **BMP file format** (Wikipedia) | https://en.wikipedia.org/wiki/BMP_file_format | 5 |
| **Alpha compositing** (Wikipedia) | https://en.wikipedia.org/wiki/Alpha_compositing | 5 |

## Extra help with loops, data structures and algorithms

| Resource | Link | Use |
|---|---|---|
| **std::collections** overview | https://doc.rust-lang.org/std/collections/index.html | The section "When Should You Use Which Collection?", including the cost table |
| **Exercism, Rust track** | https://exercism.org/tracks/rust | Free exercises with tests; extra reps for loops and algorithms |
| **VisuAlgo** | https://visualgo.net | Algorithms and data structures visualized step by step |
| **Learn Rust With Entirely Too Many Linked Lists** | https://rust-unofficial.github.io/too-many-lists/ | Only after week 7: data structures and ownership in depth |

## Workflow

| Resource | Link |
|---|---|
| **Conventional Commits** | https://www.conventionalcommits.org/ |

## Books: later, when the student is ready

Claude suggests a book only when the moment fits, one at a time.

| When | Book | Why |
|---|---|---|
| After ± week 4–5 (basics in place) | **Programming Rust**, 2nd ed. (Blandy, Orendorff, Tindall; O'Reilly) | Deep explanation of memory, types and traits; strong on systems programming and performance |
| Alternative | **Rust in Action** (Tim McNamara; Manning) | Project-based systems programming |
| Around week 7–9 | **Hands-on Rust** (Herbert Wolverson; Pragmatic Bookshelf) | Game development in Rust with ECS; a good second view |
| Around week 11 | **Rust Atomics and Locks** (Mara Bos; free online) | Concurrency in depth, for parallel rendering |
| After week 12 | **Rust for Rustaceans** (Jon Gjengset; No Starch) | Advanced: API design, unsafe, idiomatic Rust |
| Phase 2 / later | **Game Engine Architecture** (Jason Gregory) | The reference work on engines (language-agnostic, large) |
| Optional | **Grokking Algorithms** (Aditya Bhargava; Manning) | Approachable explanation of algorithms; fits the weak spot |
