# Profiel van de student

> Voor Claude: lees dit aan het begin van elke sessie. Werk §Bijgestelde inschatting en
> §Afspraken bij als er iets verandert. De rest verander je alleen op verzoek van de student.

## Achtergrond

- 4e-jaars **HBO-ICT**-student.
- Heeft gewerkt met **JavaScript/TypeScript (incl. Node.js), C#, Java, Dart, PHP (Laravel)**.
- Heeft de afgelopen **twee jaar zwaar op AI gesteund** (vibe coding). Zelf code schrijven
  is daardoor roestig.
- Kennis is **breed maar ondiep**: kent veel concepten van naam, maar heeft weinig
  spiergeheugen.
- Heeft alleen **garbage-collected talen** gebruikt en geen ervaring met handmatig
  geheugenbeheer of pointers.
- Werkt al volgens **red → green → refactor**.
- **Zwak in complexe loops, datastructuren en algoritmes.** Dat heeft de student zelf
  aangegeven.
- Omgeving: **CachyOS** (Arch-based Linux), **VS Code**, Rust al geïnstalleerd. AI-autocomplete
  gaat uit tijdens het leren.

## Doel

Een betere programmeur worden en **systems programming** leren in een performante,
memory-safe taal. Het vehikel is een zelfgebouwde 2D game engine. Daarna volgt een game in
die engine.

## Inschatting (startpunt)

**Conceptueel een gevorderde student, praktisch een gevorderde beginner.**

| Gebied | Inschatting | Gevolg voor het lesgeven |
|---|---|---|
| Concepten (OOP, types, interfaces, async, testen) | Redelijk | Uitleg mag tempo hebben, met vergelijkingen met C#/TS/Java |
| Zelf code typen, syntax uit het hoofd | Zwak (door AI) | Veel kleine reps en kleine stappen |
| Geheugenmodel (stack/heap, ownership) | Onbekend terrein | Ownership, borrowing en lifetimes krijgen extra tijd |
| Loops, datastructuren, algoritmes | Zwak | Altijd het algoritme-protocol volgen (`methode.md`) |
| TDD-discipline | Goed | De lat hoog leggen en ook randgevallen eisen |
| Foutmeldingen lezen | Waarschijnlijk zwak (AI loste ze op) | De student leest altijd eerst zelf |

## Didactische aandachtspunten

- **Vergelijkingen met bekende talen** zijn waardevol, maar benoem waar ze **niet**
  opgaan. Voorbeelden:
  - trait ≈ interface, maar je kunt traits implementeren voor bestaande types.
  - `enum` ≈ discriminated union in TS, niet de C#-enum.
  - `Option` vs `null`, en `Result` vs exceptions.
  - ownership vs GC: in Rust is er geen runtime die opruimt.
- **De vibe-reflex**: let op signalen dat de student iets overneemt zonder het te
  begrijpen, zoals code van internet, een snel "werkt het?" of gokken tot het compileert.
  Vraag dan: "Leg regel X eens uit." Of: "Wat gebeurt er als je Y weghaalt?"
- **Spiergeheugen** is een expliciet doel. Het is oké en gewenst dat de student dingen
  meerdere keren typt.
- Bij een **algoritme of geneste loop**: niet laten beginnen met typen. Eerst het
  algoritme-protocol volgen.

## Diagnose (week 1, sessie 1)

Stel deze vragen in sessie 1, kort en zonder dat de student iets opzoekt. Noteer de
uitkomst in `week-01-vec2/progress.md` §Diagnose en werk §Bijgestelde inschatting bij.

1. **Geheugenmodel**: "In je sterkste taal geef je een grote lijst mee aan een functie, en
   die functie voegt er een item aan toe. Ziet de aanroeper die wijziging? En wie beslist
   wanneer het geheugen van die lijst wordt vrijgegeven, en wanneer gebeurt dat?"
2. **Value vs reference**: "Wat is in C# het verschil tussen een `struct` en een `class`
   als je ze aan een variabele toewijst of meegeeft?"
3. **Loop in woorden**: "Beschrijf in woorden (geen code) hoe je het grootste getal in een
   lijst vindt. Trace het nu op de lijst 3, 7, 2: wat zijn de waarden van je variabelen
   na elke stap?" Wat volgt daarna: "En wat als de lijst leeg is?"
4. **Test**: "Hoe zou je bewijzen dat je oplossing voor vraag 3 klopt? Welke testgevallen
   kies je?"

## Bijgestelde inschatting

> Claude vult dit aan na de diagnose en daarna als er iets opvalt, met datum.

- _(nog leeg)_

## Afspraken

> Afspraken die de student tijdens het traject maakt over de aanpak, met datum.
> Regel 0 (geen code) staat niet ter discussie en hoort hier niet.

- Taal: Nederlands, met programming terms in het Engels.
- Feedback: direct maar bemoedigend.
- Bij frustratie: eerst opknippen in een kleiner stapje, daarna eventueel een pauze voorstellen.
- Hints: vaste ladder van denkvraag → docs → denkrichting → pseudocode.
- Gewoontes: explain-back, compiler errors zelf lezen, wekelijkse reflectie.
- Commits: Conventional Commits, direct op `main`.
- Leesmateriaal: eerst alleen gratis bronnen. Boeken komen later, als de student er klaar voor is.
