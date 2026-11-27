# Week 2: Framebuffer en kleuren

> **Voor Claude**: gedrag staat in woorden, de student schrijft tests en code (Regel 0).
> Pas dit plan aan het eind van week 1 aan op basis van `week-01-vec2/progress.md`. Ging
> ownership in sessie 3 van week 1 moeizaam, plan dan meer reps in sessie 1.

## Weekdoel

Een **pixel buffer in geheugen**: het canvas waar de hele engine later op tekent. Aan het
eind van de week opent de student zijn **eerste zelf-gerenderde afbeelding**. Dit is ook
de week van **ownership en borrowing**, het hart van Rust.

- **Rust-concepten**: stack vs heap, ownership, move vs copy, `Drop`, references en
  borrowing (`&` en `&mut`), slices, `Vec`, `Option`, `match`, `if let`, integer
  types en casting, bit-operatoren, een eerste kennismaking met `Result`.
- **Algoritme-focus**: 2D-coördinaten omrekenen naar een 1D-index (row-major), geneste
  loops, bit-manipulatie.
- **Klaar als**:
  - een `Color`-type (rood, groen, blauw en alpha als `u8`) met packing en unpacking naar
    het `0RGB`-formaat dat `minifb` verwacht (bovenste 8 bits genegeerd, dan R, G, B);
  - een `Framebuffer` met breedte, hoogte en pixels, met `clear`, `set_pixel` en
    `get_pixel` met bewust gekozen bounds-gedrag, en toegang tot de pixels als slice;
  - een dambord-testpatroon;
  - export naar PPM, eerst als bytes in geheugen (testbaar) en dan naar een bestand;
  - alles getest en clippy-schoon.

---

## Sessie 1: ownership, en het `Color`-type

**Doel**: het ownership-model echt begrijpen, en een eerste type met bit-manipulatie.

**Lezen** (± 30 min): Book §4.1 *What is Ownership?*, helemaal, rustig.

**Begripsvragen**
- Wat is het verschil tussen stack en heap? Waar staat een `Vec2`? En een `String`?
- Wat zijn de drie ownership-regels? Leg ze in eigen woorden uit.
- Wat is het verschil tussen move en copy? Waarom is `Vec2` uit week 1 `Copy` en een
  `String` niet?
- Koppeling met de diagnose: "Je zei in week 1 dat in jouw taal [antwoord]. Hoe werkt
  dat in Rust? Wie ruimt op, en wanneer?"

**Ownership-puzzels** (± 20 min): Claude geeft 4–6 korte snippets in een **ongerelateerd
domein**, bijvoorbeeld boektitels als `String` of een lijst met namen (zie `methode.md`
§2). Per snippet vraagt Claude: "Compileert dit? Zo nee, welke error verwacht je en op
welke regel?" De student checkt het in de kata-crate en leest de error zelf.

**Bouwen: `Color`** (± 50 min)
- Een kleur heeft vier componenten van 0–255: rood, groen, blauw en alpha.
- Een paar constanten: zwart, wit, rood, groen, blauw.
- **Packing** naar `u32` in `0RGB`-formaat. Rood (255, 0, 0) wordt dan het getal met
  alleen de bits 16–23 aan. De student schrijft eerst met de hand de bits uit voor één
  voorbeeldkleur (algoritme-protocol).
- **Unpacking** van `u32` terug naar een kleur. Ontwerpvraag: welke alpha krijg je terug?
- **Roundtrip**: inpakken en weer uitpakken geeft dezelfde kleur (rekening houdend met
  de keuze voor alpha).

**Klaar als**: de puzzels zijn gedaan, `Color` is getest en gecommit, en de student kan
move vs copy uitleggen zonder hulp.

**Aandachtspunten voor Claude**
- Bit-operatoren staan in Book Appendix B. Verwijs daarnaar en leg ze niet uit.
- Vraag bij shifts: "Wat gebeurt er als je een `u8` naar links schuift voordat je hem
  omzet naar `u32`?" Laat de student het met een test ontdekken.

---

## Sessie 2: `Vec` en de framebuffer-basis

**Doel**: een buffer met pixels op de heap, en de index-formule zelf afleiden.

**Lezen** (± 25 min): Book §8.1 *Storing Lists of Values with Vectors*. *Game Programming
Patterns*: **Double Buffer**, alleen de sectie "Motivation" (concept).

**Begripsvragen**
- Wat is het verschil tussen een array `[T; N]`, een `Vec<T>` en een slice `&[T]`?
- Waarom kan de compiler bij `v[10]` niet controleren of de index geldig is? Wat gebeurt
  er dan tijdens runtime? En wat doet `.get(10)` anders?
- Ontwerpvraag: sla je pixels op als `Vec<Color>` of als `Vec<u32>`? Kijk vooruit: in week
  3 wil `minifb` een slice van `u32`. Wat zijn de kosten van elke keuze (geheugen,
  conversie per frame)?

**Algoritme-protocol: de index-formule** (± 15 min)
- Teken een grid van 4 breed en 3 hoog op papier. Nummer de cellen rij voor rij vanaf 0.
- Welke index heeft (0, 0)? (3, 0)? (0, 1)? (2, 2)? En de laatste cel?
- Laat de student zelf de formule afleiden en in woorden opschrijven. Geef hem niet.

**Bouwen**
- Een nieuwe framebuffer met een breedte, een hoogte en een vulkleur:
  - heeft precies breedte × hoogte pixels;
  - elke pixel heeft de vulkleur;
  - breedte en hoogte zijn op te vragen.
- Een (private) helper die x en y omrekent naar een index. Test op de vier hoeken en op
  een punt in het midden, met dezelfde waarden als op papier.
- Ontwerpvraag: wat moet er gebeuren bij breedte of hoogte 0?

**Klaar als**: de framebuffer kan aangemaakt worden, de index-helper is getest, en alles
is gecommit.

**Aandachtspunten voor Claude**
- Vraag bij elke test: "Welke waarde verwacht je, en hoe heb je die uitgerekend?"
- Rekent de student breedte × hoogte uit met `u32`? Vraag dan wat er bij een heel grote
  buffer gebeurt.

---

## Sessie 3: bounds, `Option` en `match`

**Doel**: veilig omgaan met coördinaten buiten de buffer, en leren denken in "misschien
een waarde".

**Lezen** (± 30 min): Book §6.1 *Defining an Enum* (met de nadruk op `Option`), §6.2
*The match Control Flow Construct*, §6.3 *Concise Control Flow with if let and let...else*.

**Begripsvragen**
- Hoe verhoudt `Option` zich tot `null` in C# of TypeScript? Wat dwingt de compiler af
  dat C# niet afdwingt?
- Waarom moet een `match` exhaustive zijn? Wat is het voordeel daarvan?
- Ontwerpvraag: wat moet `set_pixel` doen buiten de buffer? Panic, stil negeren, of iets
  teruggeven? En `get_pixel`? Denk vooruit: in week 4 tekenen we lijnen die half buiten
  beeld vallen.
- Ontwerpvraag: welk type krijgen coördinaten, `usize` of `i32`? Wat gebeurt er met een
  lijn die links buiten beeld begint (x is negatief)? Mag de keuze later nog veranderen?

**Bouwen**
- `get_pixel` geeft de kleur op (x, y) terug, met het gedrag buiten de buffer dat de
  student gekozen heeft.
- `set_pixel` zet de kleur op (x, y). Na het zetten geeft `get_pixel` die kleur terug.
- Randgevallen als tests: x precies gelijk aan de breedte, y precies gelijk aan de
  hoogte, heel grote waarden, en negatieve waarden als de student `i32` kiest.
- `set_pixel` buiten de buffer verandert geen enkele pixel (als dat de keuze is).

**Klaar als**: het bounds-gedrag is bewust gekozen, uitgelegd en volledig getest.

**Aandachtspunten voor Claude**
- De keuze tussen `usize` en `i32` is een echte ontwerpbeslissing. Laat de student de
  trade-off verwoorden, en noteer zijn keuze in `progress.md` zodat je er in week 4 op
  kunt terugkomen.
- Een veelgemaakte fout is de bounds check met `<=` in plaats van `<`. Laat de randgeval-
  tests dat vangen, en wijs het niet vooraf aan.

---

## Sessie 4: borrowing, slices en geneste loops

**Doel**: begrijpen waarom de borrow checker bepaalde dingen weigert, en het eerste
geneste-loop-algoritme bouwen.

**Lezen** (± 30 min): Book §4.2 *References and Borrowing*, §4.3 *The Slice Type*.

**Begripsvragen**
- Wat is de regel voor `&` en `&mut` tegelijk? Waarom bestaat die regel? (Denk aan data
  races, en aan een `Vec` die groeit terwijl iemand een reference vasthoudt.)
- Waarom is "geef de pixels terug als slice" beter dan de `Vec` zelf teruggeven, of een
  kopie?
- Wat is het verschil tussen `&[u32]` en `&mut [u32]` als return type, en wat betekent
  dat voor de aanroeper?

**Bouwen**
- `clear` vult de hele buffer met één kleur.
- Toegang tot alle pixels als slice, alleen-lezen. De lengte is breedte × hoogte.
- **Dambord** met een gegeven celgrootte en twee kleuren. Volg het algoritme-protocol
  strikt:
  1. In woorden: wanneer krijgt een pixel kleur A en wanneer kleur B?
  2. Met de hand: een buffer van 4×4 met celgrootte 2. Kleur elke pixel op papier.
  3. Randgevallen: celgrootte 1, een celgrootte groter dan de buffer, een buffer die
     geen veelvoud van de celgrootte is. (Celgrootte 0: wat dan?)
  4. Tests op specifieke pixels: (0,0), (1,0), (2,0), (0,2) en (2,2), plus de
     randgevallen.
  5. Welke loop is de buitenste, rijen of kolommen? Waarom maakt dat uit voor het
     geheugen? (Voorproefje van week 11.)
- Optioneel: een horizontale gradiënt van zwart naar wit (integer-rekenen en casting).

**Borrow checker-oefening** (± 10 min): laat de student bewust een reference naar de
pixels vasthouden en tegelijk `set_pixel` aanroepen. Voorspel eerst, lees dan de error
(protocol), en leg uit waarom Rust dit weigert.

**Klaar als**: `clear`, slice-toegang en het dambord zijn getest, en de student kan de
borrow-regel uitleggen aan de hand van zijn eigen error.

**Aandachtspunten voor Claude**
- Geneste loops zijn het zwakke punt. Vraag tijdens het tracen: "Wat zijn x en y bij
  iteratie 5? Welke index is dat?" Gebruik de debugger (`setup.md` deel G) als de
  student vastloopt.

---

## Sessie 5: PPM-export, quiz en reflectie

**Doel**: de eerste afbeelding zien die de student zelf gerenderd heeft, en de week
afsluiten.

**Lezen** (± 20 min): de Netpbm-specificatie van PPM (`bronnen.md`), met de nadruk op de
header en het verschil tussen P3 (tekst) en P6 (binair). Lees daarnaast het begin van
Book §9.2 *Recoverable Errors with Result*, tot "Propagating Errors".

**Begripsvragen**
- Waarom splitsen we "maak de bytes van de afbeelding" (puur) en "schrijf naar een
  bestand" (IO)? Wat betekent dat voor testbaarheid? (Functional core, imperative shell:
  zie `roadmap.md`.)
- Wat is `Result`, en hoe verschilt het van een exception in C# of Java?
- Wat zou er mis kunnen gaan bij het schrijven van een bestand?

**Bouwen** (± 50 min)
- **Naar PPM-bytes in geheugen** (kies P3 of P6 en beargumenteer die keuze):
  - De header klopt voor een buffer van 2×1 (magic number, breedte, hoogte, max-waarde).
  - De pixeldata staat in de goede volgorde (rij voor rij) en heeft de goede lengte.
  - Alpha wordt genegeerd. Waarom? Kan PPM alpha opslaan?
- **Naar een bestand schrijven**: een functie die een pad krijgt en een `Result`
  teruggeeft. Deze wordt niet automatisch getest. De student checkt het handmatig.
- **Handmatige check**: render een dambord, exporteer het, en open het in een image viewer.

**Weekquiz** (± 20 min, 5–8 vragen). Onderwerpen: de ownership-regels, move vs copy vs
borrow, `&` vs `&mut`, slices, `Option` vs `null`, exhaustive `match`, de index-formule,
en waarom we IO scheiden van logica.

**Weekreflectie** in `progress.md`.

**Plannen** (Claude, na de sessie): pas het plan van week 3 aan, en schrijf het plan en
progress-bestand voor week 4 (`methode.md` §10). Neem de keuze voor het coördinaat-type
(`usize`/`i32`) mee in de planning van week 4.
