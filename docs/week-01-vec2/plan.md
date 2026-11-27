# Week 1: `Vec2` math library

> **Voor Claude**: alle "Bouwen"-punten beschrijven **gedrag in woorden**. De student zet
> ze zelf om in tests en implementatie (Regel 0). De aandachtspunten zijn voor jou. Geef
> nooit de antwoorden op de begripsvragen weg voordat de student het geprobeerd heeft.

## Weekdoel

Een kleine, volledig geteste 2D-vector library. De basis voor alles wat komt: posities,
snelheden, richtingen. Tegelijk moet het typen van Rust weer vertrouwd voelen.

- **Rust-concepten**: cargo, `#[test]`, `assert!`/`assert_eq!`, variabelen en
  mutability, scalaire types, functies, expressions vs statements, control flow, structs,
  `impl`, methods vs associated functions, derive (`Debug`, `PartialEq`, `Clone`, `Copy`),
  operator traits, modules.
- **Algoritme-focus**: eenvoudige loops (kata's), werken met floats.
- **Klaar als**:
  - scalaire helpers `clamp`, `approx_eq` en `lerp`;
  - `Vec2` met constructor, constanten, `+`, `-`, unaire `-`, schalen met een scalair
    (beide kanten op), lengte, lengte², dot product, afstand, normaliseren (met een bewuste
    keuze voor de nulvector) en lerp tussen vectoren;
  - alles in een eigen module, met `cargo fmt` en `cargo clippy` schoon;
  - ± 20+ tests, en de kata-crate met minstens 5 kata's.

---

## Sessie 1: setup, diagnose en eerste test

**Doel**: een werkende omgeving, een eerste inschatting van het niveau, en de eerste
eigen test van rood naar groen.

**Indeling (± 2 uur)**
1. **Setup** (± 40 min): `setup.md` deel A, B en C. De student typt alles zelf.
2. **Diagnose** (± 15 min): de vragen uit `profiel.md` §Diagnose. Noteer de uitkomst in
   `progress.md`.
3. **Lezen** (± 25 min): Book §1.3 *Hello, Cargo!* en §11.1 *How to Write Tests*.
4. **Bouwen** (± 35 min): zie hieronder.

**Begripsvragen na het lezen**
- Wat doet `cargo test` precies, voordat er ook maar één test draait?
- Waarom staat de voorbeeldtest in een module met `#[cfg(test)]`? Wat zou er gebeuren
  zonder die regel?
- Wat is het verschil tussen `assert!` en `assert_eq!`? Wanneer gebruik je welke?

**Bouwen**
1. Verken de voorbeeldtest die `cargo init --lib` heeft gemaakt. Laat de student elk
   onderdeel in eigen woorden uitleggen.
2. Laat de test bewust falen. Laat de student de output lezen: wat staat er, waar en
   waarom? (Eerste keer het compiler-error-protocol oefenen.)
3. Verwijder de voorbeeldcode en start met de eerste eigen functie, **`clamp`**: een
   waarde begrenzen tussen een minimum en een maximum (floats).
   - Een waarde binnen het bereik blijft gelijk.
   - Een waarde onder het minimum wordt het minimum.
   - Een waarde boven het maximum wordt het maximum.
   - Een waarde precies op een grens blijft die grens.
   - Ontwerpvraag: wat moet er gebeuren als het minimum groter is dan het maximum? De
     student kiest en legt de keuze vast in een test, of in een notitie als hij nog
     niet weet hoe hij dat test.

**Klaar als**: de omgeving werkt, `clamp` heeft minstens 4 groene tests, en er zijn
commits gemaakt (`chore: initial project setup`, `feat(math): add clamp`).

**Aandachtspunten voor Claude**
- Dit is de eerste sessie. Zet de toon: elke stap rood → groen → refactor → explain-back
  → commit, ook bij iets kleins.
- Neemt de student de voorbeelden uit de Book letterlijk over? Laat hem dan elke regel
  uitleggen.
- Achteraf (niet vooraf): wijs erop dat std ook een `clamp` voor floats heeft. Vraag hoe
  hij dat had kunnen vinden (de std-docs voor `f32`). Laat de student kiezen of hij die
  gebruikt of de eigen versie houdt.

---

## Sessie 2: types, floats, functies en loops

**Doel**: de basistypen en control flow van Rust vlot leren gebruiken. Loops oefenen in
de kata-crate. Floats veilig vergelijken.

**Lezen** (± 30 min): Book §3.1 *Variables and Mutability*, §3.2 *Data Types*, §3.3
*Functions*, §3.5 *Control Flow* (let goed op de drie soorten loops).

**Begripsvragen**
- Wat is het verschil tussen shadowing en `mut`? Wanneer kies je welke?
- Waarom heeft Rust zoveel integer types (`i32`, `u8`, `usize`, …)? Wat is `usize` en
  waarom bestaat het?
- Wat is het verschil tussen een expression en een statement? Wat doet een puntkomma aan
  het eind van de laatste regel van een functie?
- Waarom is `0.1 + 0.2 == 0.3` onwaar? Wat betekent dat voor het testen van floats?

**Bouwen: kata-crate** (± 30 min, `setup.md` deel D)
Volg het algoritme-protocol: eerst in woorden, dan tracen, dan randgevallen, dan TDD.
Laat de student per kata bewust een loop-vorm kiezen en die keuze uitleggen.
1. De som van alle gehele getallen van 1 tot en met n. (Randgevallen: n = 0, n = 1.)
2. De faculteit van n. (Randgeval: n = 0. Wat gebeurt er bij een grote n? Overflow!)
3. Tellen hoeveel getallen in een bereik deelbaar zijn door k.
4. De grootste gemeenschappelijke deler van twee getallen (algoritme van Euclides). Eerst
   met de hand tracen op 48 en 18.
5. Bepalen of een getal een priemgetal is. (Randgevallen: 0, 1, 2, en grote getallen.
   Hoe ver hoef je te zoeken?)

Doe het minimale aantal dat in de tijd past. De rest dient als extra reps later.

**Bouwen: engine** (± 40 min)
- **`approx_eq`**: twee floats zijn "gelijk genoeg" als hun verschil kleiner is dan een
  gegeven epsilon.
  - Gelijke waarden → waar.
  - Een verschil kleiner dan epsilon → waar.
  - Een verschil groter dan epsilon → onwaar.
  - Het werkt ook bij negatieve getallen, en de volgorde van de argumenten maakt niet uit.
- **`lerp`** (lineaire interpolatie) tussen a en b met factor t:
  - t = 0 geeft a, t = 1 geeft b, en t = 0,5 geeft het midden.
  - Ontwerpvraag: wat doet t buiten [0, 1]? Extrapoleren of clampen? De student kiest
    en test die keuze.
  - Gebruik `approx_eq` in de tests van `lerp`.

**Klaar als**: minstens 3 kata's groen, en `approx_eq` en `lerp` zijn getest en gecommit.

**Aandachtspunten voor Claude**
- Loops zijn een zwak punt. Vraag bij elke kata: "Hoe vaak draait je loop? Wat zijn de
  waarden na iteratie 1 en 2?"
- Leg het verschil tussen `0..n` en `0..=n` niet uit. Laat de student het ontdekken met
  een test die faalt.

---

## Sessie 3: structs en methods, `Vec2`

**Doel**: een eigen type met data en gedrag, en een eerste kennismaking met ownership.

**Lezen** (± 30 min): Book §5.1 *Defining and Instantiating Structs*, §5.2 *An Example
Program Using Structs*, §5.3 *Methods*. Skim Appendix C *Derivable Traits*.

**Begripsvragen**
- Wat is het verschil tussen een associated function en een method? Hoe roep je ze aan?
- Wat betekenen `self`, `&self` en `&mut self` als eerste parameter? Wat gebeurt er met
  de aanroeper in elk geval?
- Waarom eist `assert_eq!` dat je type `PartialEq` en `Debug` implementeert?
- Een Rust-struct vs een C#-`class` en een C#-`struct`: wat lijkt erop en wat niet?

**Bouwen: `Vec2`** (twee f32-componenten, x en y)
- Een constructor die x en y opslaat.
- Een constante voor de nulvector (en eventueel één voor (1, 1)).
- **lengte²**: (3, 4) geeft 25.
- **lengte**: (3, 4) geeft 5, en de nulvector geeft 0.
- **dot product**: loodrechte vectoren geven 0, en voor (1, 2) · (3, 4) kan de student
  het verwachte getal met de hand uitrekenen.
- **afstand** tussen twee punten: (0, 0) en (3, 4) liggen 5 uit elkaar, en de afstand is
  in beide richtingen gelijk.

**Ownership-voorproefje** (± 15 min): laat de student een `Vec2` aan een functie meegeven
**by value** en hem daarna nog gebruiken. Wat zegt de compiler? Volg het
compiler-error-protocol. Daarna de vragen: "Wat doet `derive(Clone, Copy)`? Waarom is dat
prima voor `Vec2`? Zou je het ook doen voor een struct met een `Vec` erin?" De volledige
uitleg volgt in week 2.

**Klaar als**: `Vec2` met de bovenstaande methods, alles getest (met `approx_eq` waar
nodig) en gecommit.

**Aandachtspunten voor Claude**
- Lengte gebruikt een wortel. Laat de student zelf in de docs van `f32` zoeken hoe dat
  moet.
- Vraag waarom lengte² nuttig is als lengte al bestaat. Laat de student zelf op
  performance komen (een wortel trekken is duurder; vergelijken kan ook zonder wortel).

---

## Sessie 4: traits en operators

**Doel**: `Vec2` laten aanvoelen als een ingebouwd type, met `a + b` in plaats van
`a.add(b)`.

**Lezen** (± 30 min):
- Book §10.2 *Defining Shared Behavior with Traits*, tot en met "Traits as Parameters".
- Book §20.2 *Advanced Traits*, het stuk over operator overloading.
- De std-docs van `std::ops::Add`, `std::ops::Mul` en `std::ops::Neg`. Kijk naar de
  voorbeelden daar en vraag: wat is `Output`?

**Begripsvragen**
- Wat is het verschil tussen een Rust-trait en een C#/Java-interface?
- Wat is het associated type `Output`, en waarom is het geen generic parameter?
- Kun je zowel "vector maal getal" als "getal maal vector" laten werken? Wat moet je
  daarvoor implementeren, en voor welk type? (Voorproefje van de orphan rule.)

**Bouwen**
- Twee vectoren optellen en aftrekken, per component.
- Een vector negeren met de unaire min.
- Vector maal scalair en scalair maal vector, met hetzelfde resultaat.
- Optioneel: optellen-en-toewijzen (`+=`).
- **normaliseren**: het resultaat heeft lengte 1 en dezelfde richting.
  - Ontwerpvraag: wat doe je met de nulvector? Nulvector teruggeven, `Option`
    teruggeven, of panic? Bespreek de trade-offs. `Option` is een voorproefje van week 2.
    De student kiest en legt de keuze vast in een test.
- **lerp tussen vectoren**: hergebruik de scalaire `lerp`. Wat is het gevolg voor
  duplicatie?

**Klaar als**: alle operators en normaliseren zijn getest en gecommit, en clippy is schoon.

**Aandachtspunten voor Claude**
- Hier helpen syntax-voorbeelden in een ongerelateerd domein. Bijvoorbeeld een trait uit
  std implementeren voor een `Recept`-type. Let op de toets uit `methode.md` §2: het
  voorbeeld mag geen `Add` voor een type met twee getallen zijn.
- Vraag na afloop: "Welke operator vond je het lastigst, en waarom?"

---

## Sessie 5: modules, opruimen, quiz en reflectie

**Doel**: de code netjes organiseren, en de week afsluiten.

**Lezen** (± 20 min): Book §7.1 *Packages and Crates*, §7.2 *Control Scope and Privacy
with Modules*, §7.5 *Separating Modules into Different Files*.

**Begripsvragen**
- Wat is het verschil tussen een package, een crate en een module?
- Waarom kunnen tests in hetzelfde bestand bij private functies, en tests in `tests/` niet?
- Wat bepaalt `pub`? Wat gebeurt er als je het vergeet?

**Bouwen** (± 45 min)
- Verplaats de wiskunde naar een eigen `math`-module, met `Vec2` in een eigen bestand. De
  student bepaalt de indeling en legt die uit. Alle tests blijven groen. Dit is een
  refactor, dus er komt geen nieuw gedrag bij.
- `cargo fmt` en `cargo clippy` schoon. Een naamgeving-review via vragen (`methode.md` §7).
- Als er tijd over is: een vector die loodrecht op een gegeven vector staat, en een vector
  roteren over een hoek (voorspel met de hand wat (1, 0) gedraaid over 90° geeft).

**Weekquiz** (± 20 min, 5–8 vragen). Voorbeeldonderwerpen: expression vs statement, `mut`
vs shadowing, `Copy` vs move, `&self` vs `self`, wat `Output` in `Add` betekent, waarom
`approx_eq`, `pub` en modules, en de TDD-cyclus.

**Weekreflectie** in `progress.md` (± 10 min).

**Plannen** (Claude, na de sessie): pas `week-02-framebuffer/plan.md` aan op basis van
deze week, en schrijf `week-03-*/plan.md` en `progress.md` (`methode.md` §10).
