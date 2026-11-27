# Setup: toolchain, VS Code en project

> **Voor Claude**: begeleid de student stap voor stap. Laat hem elk commando **zelf typen**
> en de output delen. Leg bij elke stap kort uit **waarom**. Claude voert hier zelf niets
> uit (Regel 1). Versienummers en pakketnamen kunnen veranderd zijn; laat de student bij
> twijfel de officiële docs checken.

---

## A. Rust-toolchain (week 1, sessie 1)

1. **Wat is er geïnstalleerd?**
   - `rustc --version`, `cargo --version`, `rustup --version`
   - Werkt `rustup` niet, dan is Rust waarschijnlijk via `pacman` geïnstalleerd (pakket
     `rust`).
2. **Advies: gebruik `rustup`.** Daarmee beheer je componenten (clippy, rustfmt,
   rust-src) en updates zoals de Rust-docs het verwachten. Op CachyOS en Arch gaat dat
   met het pakket `rustup` via `pacman`. Dat vervangt het pakket `rust`. Daarna
   `rustup default stable`.
   - Vraag aan de student: "Wat is het verschil tussen een toolchain via je package
     manager en via rustup? Wat zijn de voor- en nadelen?"
3. **Componenten controleren**: `rustup component list --installed`. Je hebt in ieder
   geval `clippy`, `rustfmt` en `rust-src` nodig (die laatste gebruikt rust-analyzer).
   Ontbreekt er één, dan installeer je die met `rustup component add …`.
4. **Linker**: `cargo` heeft een C-linker nodig. Op CachyOS is `base-devel` (met `gcc`)
   meestal al aanwezig. Controleer dat met `gcc --version`.
5. **Updaten**: `rustup update`. Doe dat af en toe, niet midden in een week.
6. **PATH**: binaries die je met `cargo install` installeert, komen in `~/.cargo/bin`.
   Die map moet in je `PATH` staan (`echo $PATH`).

## B. VS Code

### B1. AI-functies uit

- Zoek in Settings naar **`chat.disableAIFeatures`** en vink die aan. Dat schakelt de
  ingebouwde AI-functies uit, zoals chat en inline suggestions, en ook de
  Copilot-extensies.
- Heb je Copilot- of andere AI-extensies geïnstalleerd, schakel die dan ook uit of
  verwijder ze.
- Dit kan ook per project, in de workspace-settings. Claude vraagt aan het begin van
  elke sessie of dit nog uit staat.

### B2. Extensies

| Extensie | ID | Waarom |
|---|---|---|
| **rust-analyzer** | `rust-lang.rust-analyzer` | Taalondersteuning: types, errors, go-to-definition. Onmisbaar. |
| **CodeLLDB** | `vadimcn.vscode-lldb` | Debugger. Stap door je code en bekijk variabelen, handig bij loops. |
| **Even Better TOML** | `tamasfe.even-better-toml` | Syntax en validatie voor `Cargo.toml`. |
| **Dependi** | `fill-labs.dependi` | Laat in `Cargo.toml` zien of crates up-to-date zijn (opvolger van "crates"). |
| *Error Lens* (optioneel) | `usernamehw.errorlens` | Toont errors inline. **Let op**: lees de volledige error alsnog in de terminal (`cargo build`), want die is veel rijker. |

> Gebruik je de open-source build van VS Code (`code` uit de repo's)? Dan komen extensies
> van Open VSX in plaats van de Microsoft Marketplace. rust-analyzer en CodeLLDB staan
> daar ook. Bij de rest moet je even zoeken.

### B3. Aanbevolen instellingen (workspace)

Laat de student deze instellingen zelf opzoeken in de Settings UI en aanzetten, of in
`.vscode/settings.json` zetten:
- **rust-analyzer: Check Command** op `clippy` (`rust-analyzer.check.command`). Zo zie
  je clippy-warnings meteen in de editor.
- **Format on Save** voor Rust, met rust-analyzer als formatter. Optioneel: `cargo fmt`
  blijft hoe dan ook een vaste stap in de refactor-fase.
- **Inlay hints** aan laten staan. Die tonen afgeleide types, wat heel leerzaam is.
  Vraag regelmatig: "Welk type denk je dat dit is?" en laat de student het daarna checken.

## C. Het project

1. Maak een map voor het project, bijvoorbeeld `~/projects/<naam-engine>`. Laat de student
   de naam zelf kiezen.
2. Zet `CLAUDE.md` en de map `docs/` in de root van die map.
3. In die map: `cargo init --lib`. Vraag:
   - "Wat is het verschil tussen een lib crate en een bin crate?"
   - "Welke bestanden heeft cargo aangemaakt, en wat doet elk ervan?"
   - "Heeft cargo ook een git-repo aangemaakt? Hoe check je dat?"
4. Controleer de `.gitignore` (er hoort `/target` in te staan) en vraag waarom.
5. Run `cargo test` en verken de gegenereerde voorbeeldtest (zie week 1, sessie 1).
6. Eerste commit: `chore: initial project setup`.

**Verwachte structuur (groeit per week)**

```
<project>/
├── CLAUDE.md
├── docs/                 ← alleen Claude schrijft hier
├── Cargo.toml
├── src/
│   ├── lib.rs
│   └── math/             ← week 1 (de student kiest de exacte indeling)
├── examples/             ← vanaf week 3: demo's
└── tests/                ← vanaf week 3: integration tests
```

## D. Kata-crate (week 1, sessie 2)

Een **apart** project naast de engine voor loop- en algoritme-oefeningen, zodat de
engine schoon blijft.
- Naast de engine-map: `cargo new --lib katas`. Ook hier geldt: tests eerst.
- Claude geeft de kata-opdrachten in woorden. De student schrijft tests en implementatie.
- Hier mag de student ook de ownership-puzzels uit week 2 uitproberen.

## E. Optioneel: Rustlings

Kleine oefeningen om syntax te drillen. Goed als warming-up van 10–15 minuten of voor
extra reps.
- Installeren: `cargo install rustlings`. Initialiseren **buiten** het engine-project:
  `rustlings init`, daarna `cd rustlings` en `rustlings`.
- Wordt `rustlings` niet gevonden, controleer dan of `~/.cargo/bin` in je `PATH` staat.
- Gebruik **niet** de ingebouwde hints of oplossingen zonder het eerst zelf te proberen.

## F. Week 3: window-dependencies

`minifb` heeft op Linux libraries nodig voor X11 en/of Wayland (zoals `libxkbcommon` en
`wayland`). Op een CachyOS-desktop zijn die meestal al aanwezig.
- Laat de student de sectie *Build instructions* in de README van `minifb` lezen
  (github.com/emoon/rust_minifb) en zelf de juiste pakketnamen voor Arch zoeken.
- Toevoegen met `cargo add minifb`. Vraag: "Wat is er in `Cargo.toml` en `Cargo.lock`
  veranderd, en waarom bestaan ze allebei?"

## G. Debuggen (vanaf week 2)

- CodeLLDB kan zelf een launch-configuratie aanmaken uit `Cargo.toml`. Ook tests debuggen
  kan, via de "Debug"-knop die rust-analyzer boven elke test toont.
- Gebruik de debugger vooral bij loops: zet een breakpoint in de loop en kijk per
  iteratie naar de variabelen. Vergelijk dat met je handmatige trace.
