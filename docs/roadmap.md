# Roadmap: 2D game engine in Rust

> 12 weken op hoofdlijnen. Elke week bestaat uit **5 sessies van ± 2 uur**, inclusief
> lezen. Uitloop is toegestaan (zie `methode.md` §9). Alleen de eerstvolgende weken worden
> per sessie uitgewerkt in `docs/week-NN-*/plan.md`, de rest staat hier op hoofdlijnen en
> wordt bijgesteld op basis van de voortgang.

---

## Architectuurprincipes (gelden het hele traject)

1. **Eén library crate** voor de engine. Demo's leven in `examples/` en draaien met
   `cargo run --example naam`. In week 12 wordt het een Cargo workspace met een aparte
   crate voor de game.
2. **Functional core, imperative shell.** Logica (wiskunde, tekenen in een buffer,
   collision, timing) is pure, testbare code. Het window, het bestandssysteem en de
   klok zitten in een dunne laag eromheen. Zo blijft bijna alles test-driven te bouwen.
   Een framebuffer is gewoon geheugen, dus je kunt pixels testen.
3. **Zelf bouwen boven crates.** Externe crates zijn alleen `minifb` (window, pixel buffer
   en input) en later `criterion` (benchmarks) als dev-dependency. Al het andere bouwt de
   student zelf: wiskunde, rendering, image-parsing, fonts, entities en collision.
4. **Software rendering.** Alles wordt getekend in een eigen `Vec` met pixels, die
   `minifb` alleen laat zien. Een GPU-backend (`wgpu`) is een mogelijke uitbreiding na
   week 12.
5. **2D.** 3D is een mogelijke vervolgfase, ver na week 12.

---

## Overzicht

| Week | Engine-onderdeel | Rust-concepten | Algoritme/DS-focus |
|---|---|---|---|
| 1 | `Vec2` math library | cargo, `#[test]`, types, functies, structs, `impl`, operator traits, `Copy`, modules | Eenvoudige loops (kata's) |
| 2 | Framebuffer en kleuren | **ownership & borrowing**, `Vec`, slices, `Option`, `match` | Index-berekening 2D → 1D, geneste loops, bit-manipulatie |
| 3 | Window + game loop | crates, `cargo add`, `std::time`, examples, integration tests | Fixed-timestep accumulator |
| 4 | Drawing primitives | integer types en casting, ranges, iterators | Bresenham, midpoint circle, clipping |
| 5 | Sprites en image-parsing | `Result`, `?`, eigen error types, `std::fs`, byte slices | Binaire formaten parsen, alpha blending |
| 6 | Input-systeem | enums, `HashMap`/`HashSet`, `derive(Hash, Eq)`, `From`/`Into` | Edge detection, mapping-tabellen |
| 7 | Entity storage (ECS-lite) | generics, **lifetimes**, split borrows | Generational indices, free list, SoA vs AoS |
| 8 | Collision en physics | traits en trait bounds, enum vs trait | AABB/cirkel-tests, spatial grid |
| 9 | Scenes en resources | trait objects (`Box<dyn>`), `Rc`, `RefCell`, `Drop` | Stack, state machine, handles |
| 10 | Tekst-rendering | `&str` vs `String`, UTF-8, `const`, `include_bytes!` | Glyph lookup, word wrapping |
| 11 | Performance | release profiles, benchmarks, iterators vs loops, `Send`/`Sync` | Cache locality, profiling |
| 12 | API- en crate-design | `pub`, re-exports, docs en doc tests, workspaces | — |

---

## Per week

### Week 1: `Vec2` math library
- **Doel**: een kleine, volledig geteste 2D-vector library en scalaire helpers.
- **Klaar als**: `Vec2` met constructor, constanten, optellen/aftrekken/negeren/schalen
  via operators, lengte, dot product, afstand, normaliseren (met een bewuste keuze voor
  de nulvector) en lerp. Plus scalaire helpers `clamp`, `approx_eq` en `lerp`. Alles in
  een eigen module, clippy-schoon, ± 20+ tests. Daarnaast een aparte kata-crate met
  loop-oefeningen.
- **Uitgewerkt in** `week-01-vec2/plan.md`.

### Week 2: Framebuffer en kleuren
- **Doel**: een pixel buffer in geheugen waarop je kunt tekenen, en die je kunt exporteren
  als afbeelding.
- **Klaar als**: een `Color`-type met packing en unpacking naar het `0RGB`-formaat van
  `minifb`. Een `Framebuffer` met afmetingen, `clear`, `set_pixel`/`get_pixel` met
  bounds-gedrag en toegang als slice. Een testpatroon (dambord) en export naar PPM. De
  student opent zijn eerste zelf-gerenderde afbeelding.
- **Uitgewerkt in** `week-02-framebuffer/plan.md`.

### Week 3: Window en game loop
- **Doel**: de framebuffer in een echt window, met een loop die op vaste tijdstappen
  update.
- **Bouwen**:
  - een `minifb`-window als dunne shell;
  - een fixed-timestep accumulator als pure, testbare logica (input: verstreken tijd,
    output: het aantal updates en de interpolatie-factor);
  - een klok-abstractie zodat tijd testbaar is;
  - ESC sluit het window;
  - een eerste `examples/`-demo met een bewegend blokje.
- **Lezen**: Book §7 (herhaling) en §11.3, §14.1. *Fix Your Timestep!* (Glenn Fiedler).
  *Game Programming Patterns*: Game Loop, Double Buffer. `minifb`-docs.
- **Klaar als**: het window opent, er bewegen pixels met een snelheid die niet van de
  framerate afhangt, en de accumulator is volledig getest.

### Week 4: Drawing primitives
- **Doel**: lijnen, rechthoeken en cirkels tekenen, die netjes clippen aan de randen van
  de buffer.
- **Bouwen**: horizontale en verticale lijnen, Bresenham-lijnen in alle richtingen,
  gevulde en omlijnde rechthoeken, en cirkels (midpoint circle algorithm). Alles moet
  clippen. Stretch-doel: gevulde driehoeken met een scanline-aanpak.
- **Rust**: `i32` vs `usize`, `as` en de valkuilen ervan, `checked_*`/`saturating_*`,
  ranges, iterators (Book §13.1–13.2).
- **Let op**: dit is een algoritme-zware week. Gebruik het algoritme-protocol strikt en
  trace elke lijn eerst op papier.
- **Klaar als**: elke primitive heeft tests op pixelniveau, inclusief gedeeltelijk en
  volledig buiten beeld, en een demo tekent een scène.

### Week 5: Sprites en image-parsing
- **Doel**: afbeeldingen inladen en snel op de framebuffer tekenen.
- **Bouwen**:
  - een eigen parser voor PPM (P6, binair) en ongecomprimeerde BMP (24/32-bit), met een
    eigen error-enum;
  - een `Image`/`Sprite`-type;
  - blitting met clipping;
  - transparantie via een color key;
  - alpha blending.
- **Rust**: Book §9 (helemaal), `impl Display` en `std::error::Error`, `std::fs`,
  `u32::from_le_bytes`, slices van bytes.
- **Klaar als**: kapotte bestanden geven nette errors (getest met bytes in de test zelf),
  een demo toont sprites, en alpha blending is getest op bekende waarden.

### Week 6: Input-systeem
- **Doel**: een eigen input-laag die los staat van `minifb`.
- **Bouwen**: een eigen `Key`- en `MouseButton`-enum met een adapter vanuit `minifb`, de
  toestanden "ingedrukt", "net ingedrukt" en "net losgelaten" (edge detection: vorige vs
  huidige frame), de muispositie, en action mapping (bijv. de actie "Springen" ← Space of
  W).
- **Rust**: Book §6 (herhaling), §8.3, §19, `derive(Hash, Eq, PartialEq)`, `From`/`Into`.
- **Lezen**: *Game Programming Patterns*: Command.
- **Klaar als**: alle toestandsovergangen zijn getest zonder window, en een demo bestuurt
  een sprite.

### Week 7: Entity storage (ECS-lite)
- **Doel**: veel game-objecten beheren zonder vechten met de borrow checker.
- **Bouwen**: een generational index allocator (spawn, despawn, en het detecteren van
  "dode" handles), opslag per component, een eenvoudige query (bijvoorbeeld alle entities
  met positie én snelheid), en systems als functies.
- **Rust**: Book §10 (helemaal, met nadruk op lifetimes), meerdere `&mut`-borrows en
  hoe je ze splitst, `Option`-combinators.
- **Lezen**: Catherine West, RustConf 2018-keynote (blog). *Game Programming Patterns*:
  Component, Data Locality.
- **Klaar als**: hergebruikte slots geven geen verkeerde entity terug (getest), en een demo
  laat 1000+ bewegende entities zien.

### Week 8: Collision en eenvoudige physics
- **Doel**: botsingen detecteren en oplossen.
- **Bouwen**: point-in-rect, AABB vs AABB, cirkel vs cirkel, AABB vs cirkel,
  penetratiediepte en resolutie, Euler-integratie en zwaartekracht. Stretch-doel: een
  uniform grid als broad phase.
- **Rust**: traits en trait bounds, en de ontwerpvraag "enum of trait voor shapes?",
  met de trade-offs.
- **Lezen**: MDN *2D collision detection*. *Game Programming Patterns*: Spatial Partition.
- **Klaar als**: alle collision-functies zijn getest met randgevallen (raken vs overlappen),
  en een demo laat ballen stuiteren.

### Week 9: Scenes en resource management
- **Doel**: menu's, levels en pauze als losse scenes, en assets maar één keer laden.
- **Bouwen**: een `Scene`-trait (input, update, render), een scene stack (push/pop, bijv.
  een pauzemenu), en een resource manager met handles (hergebruik van de generational
  indices).
- **Rust**: Book §15 en §18.2, `dyn` vs generics, `Rc`/`RefCell` en waarom handles vaak
  beter zijn, `Drop`.
- **Lezen**: *Game Programming Patterns*: State.
- **Klaar als**: scene-overgangen zijn getest, en een demo heeft menu → spel → pauze.

### Week 10: Tekst-rendering
- **Doel**: tekst op het scherm, en een debug overlay.
- **Bouwen**: een bitmap font (een fixed-width glyph atlas in het eigen image-formaat of
  als embedded bytes), `draw_text`, en een FPS-teller of debug overlay. Stretch-doel:
  word wrapping.
- **Rust**: Book §8.2, `&str` vs `String`, `chars()` vs `bytes()`, waarom je een string
  niet met een getal kunt indexen, `const`/`static`, `include_bytes!`.
- **Klaar als**: tekst-layout is getest (posities van glyphs), en de overlay toont de FPS.

### Week 11: Performance
- **Doel**: meten, begrijpen en versnellen.
- **Bouwen**: `criterion`-benchmarks voor `clear`, `blit` en lijnen; profileren met
  `perf`/flamegraph; optimaliseren (per rij werken met slices in plaats van per pixel met
  bounds checks, geen allocaties per frame, data layout). Optioneel: parallel `clear` en
  `blit` met threads.
- **Rust**: Book §13.4, §14.1, §16 (basis), `Send`/`Sync`, `#[inline]`, bounds-check
  elimination.
- **Lezen**: *The Rust Performance Book*, de `criterion`-docs. *Game Programming Patterns*:
  Data Locality.
- **Klaar als**: er zijn voor- en na-metingen voor minstens 3 optimalisaties, met uitleg
  waarom ze helpen.

### Week 12: API- en crate-design, en de overstap naar de game
- **Doel**: de engine bruikbaar maken als library.
- **Bouwen**: een review van de publieke API, `///`-docs en doc tests, `cargo doc`, een
  `prelude`-module met `pub use`, een README, en de omzetting naar een Cargo workspace
  (`engine` + `game`). Daarna een ontwerpdocument voor de game in `docs/`.
- **Rust**: Book §7 (herhaling), §14.2–14.3, *Rust API Guidelines*.
- **Klaar als**: `cargo doc` geeft nette documentatie, en de game-crate gebruikt alleen de
  publieke API.

---

## Fase 2: de game (na week 12)

Pas als de engine staat. Het genre kiest de student dan zelf. Claude helpt via vragen bij
de scope, bijvoorbeeld met de vraag welke engine-onderdelen ontbreken. Werkwijze: dezelfde
regels, weekstructuur en TDD.

## Mogelijke uitbreidingen (later, alleen als de student wil)

- Camera/viewport en schaling, sprite-animatie, tilemaps
- Audio (eigen WAV-parser, en dan een audio-backend)
- Een GPU-backend met `wgpu` (*Learn Wgpu*)
- Multithreading in de engine
- 3D (software rasterizer)
