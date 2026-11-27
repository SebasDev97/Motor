# Bronnen

> Voor Claude: verwijs altijd zo specifiek mogelijk, met een sectienummer en een concreet
> doel ("Lees §4.2 tot 'Mutable References'"). Gebruik eerst alleen gratis bronnen.
> Boeken stel je pas voor als de student daar klaar voor is (zie onderaan).

## Kern (gratis)

| Bron | Link | Gebruik |
|---|---|---|
| **The Rust Programming Language** ("the Book") | https://doc.rust-lang.org/book/ | Primaire leesstof. Secties heten hier "Book §x.y". Lokaal en offline: `rustup doc --book` |
| **Rust by Example** | https://doc.rust-lang.org/rust-by-example/ | Korte voorbeelden per concept, handig naast de Book |
| **Standard library docs** | https://doc.rust-lang.org/std/ | Leren docs lezen is een doel op zich. Offline: `rustup doc --std` |
| **Rustlings** | https://rustlings.rust-lang.org/ | Syntax-drill, als warming-up of voor extra reps |
| **Comprehensive Rust** (Google) | https://google.github.io/comprehensive-rust/ | Compacte cursus, goede tweede uitleg als de Book niet landt |
| **Cargo Book** | https://doc.rust-lang.org/cargo/ | Cargo, dependencies, workspaces, profiles |
| **Clippy-lints** | https://rust-lang.github.io/rust-clippy/ | Opzoeken waarom clippy klaagt |
| `rustc --explain EXXXX` | in de terminal | Uitleg bij elke foutcode |

## Book: secties per week

| Week | Secties |
|---|---|
| 1 | §1.1–1.3, §3.1–3.5, §5.1–5.3, §7.1–7.2 en §7.5, §10.2 (begin), §11.1, Appendix C, §20.2 (operator overloading) |
| 2 | §4.1–4.3, §6.1–6.3, §8.1, §9.2 (begin), Appendix B (operators) |
| 3 | §7 (herhaling), §11.3, §14.1 |
| 4 | §13.1–13.2, §3.2 (herhaling integer types) |
| 5 | §9.1–9.3 |
| 6 | §8.3, §19 |
| 7 | §10.1–10.3 |
| 8 | §10.2 (herhaling), §18.2 |
| 9 | §15, §18.2–18.3 |
| 10 | §8.2 |
| 11 | §13.4, §14.1, §16 |
| 12 | §14.2–14.3 |

## Game engine en game development (gratis)

| Bron | Link | Week |
|---|---|---|
| **Game Programming Patterns** (Robert Nystrom) | https://gameprogrammingpatterns.com/contents.html | Double Buffer (2–3), Game Loop (3), Command (6), Component en Data Locality (7, 11), Spatial Partition (8), State (9) |
| **Fix Your Timestep!** (Glenn Fiedler) | https://gafferongames.com/post/fix_your_timestep/ | 3 |
| **minifb** | https://github.com/emoon/rust_minifb (docs: https://docs.rs/minifb) | 3 |
| **RustConf 2018 closing keynote** (Catherine West): ECS en generational indices | https://kyren.github.io/2018/09/14/rustconf-talk.html | 7 |
| **2D collision detection** (MDN) | https://developer.mozilla.org/en-US/docs/Games/Techniques/2D_collision_detection | 8 |
| **The Rust Performance Book** | https://nnethercote.github.io/perf-book/ | 11 |
| **Criterion.rs** | https://bheisler.github.io/criterion.rs/book/ | 11 |
| **Rust API Guidelines** | https://rust-lang.github.io/api-guidelines/ | 12 |
| **Learn Wgpu** (voor later) | https://sotrh.github.io/learn-wgpu/ | Uitbreiding |

## Algoritmes en formaten

| Bron | Link | Week |
|---|---|---|
| **Netpbm PPM-formaat** | https://netpbm.sourceforge.net/doc/ppm.html | 2, 5 |
| **Bresenham's line algorithm** (Wikipedia) | https://en.wikipedia.org/wiki/Bresenham%27s_line_algorithm | 4 |
| **Midpoint circle algorithm** (Wikipedia) | https://en.wikipedia.org/wiki/Midpoint_circle_algorithm | 4 |
| **BMP file format** (Wikipedia) | https://en.wikipedia.org/wiki/BMP_file_format | 5 |
| **Alpha compositing** (Wikipedia) | https://en.wikipedia.org/wiki/Alpha_compositing | 5 |

## Extra hulp bij loops, datastructuren en algoritmes

| Bron | Link | Gebruik |
|---|---|---|
| **std::collections**-overzicht | https://doc.rust-lang.org/std/collections/index.html | De sectie "When Should You Use Which Collection?" |
| **Exercism, Rust track** | https://exercism.org/tracks/rust | Gratis oefeningen met tests. Extra reps voor loops en algoritmes |
| **VisuAlgo** | https://visualgo.net | Algoritmes en datastructuren stap voor stap gevisualiseerd |
| **Learn Rust With Entirely Too Many Linked Lists** | https://rust-unofficial.github.io/too-many-lists/ | Pas na week 7: datastructuren en ownership in de diepte |

## Werkwijze

| Bron | Link |
|---|---|
| **Conventional Commits** | https://www.conventionalcommits.org/ |

## Boeken: later, als de student er klaar voor is

Claude stelt een boek pas voor als het moment past, en maar één tegelijk.

| Wanneer | Boek | Waarom |
|---|---|---|
| Na ± week 4–5 (basis staat) | **Programming Rust**, 2e editie (Blandy, Orendorff, Tindall; O'Reilly) | Diepe uitleg van geheugen, types en traits, sterk op systems programming |
| Alternatief | **Rust in Action** (Tim McNamara; Manning) | Projectgericht systems programming |
| Rond week 7–9 | **Hands-on Rust** (Herbert Wolverson; Pragmatic Bookshelf) | Game development in Rust, met ECS. Goede tweede blik |
| Na week 12 | **Rust for Rustaceans** (Jon Gjengset; No Starch) | Voor gevorderden: API-design, unsafe, idiomatisch Rust |
| Fase 2 / later | **Game Engine Architecture** (Jason Gregory) | Het naslagwerk over engines (taalonafhankelijk, groot) |
| Optioneel | **Grokking Algorithms** (Aditya Bhargava; Manning) | Toegankelijke uitleg van algoritmes, past bij het zwakke punt |
