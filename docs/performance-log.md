# Performance log

> **For Claude**: add an entry for every measurement or optimization (`method.md` §11),
> including ones that gained nothing. The student provides the numbers and conclusion;
> Claude writes them down and asks follow-up questions if the conclusion doesn't follow
> from the numbers. Newest entries at the bottom. Never compare numbers across machines.

## Machines

| Name | Hardware | OS | Rust version |
|---|---|---|---|
| desktop | _(fill in: CPU, RAM)_ | CachyOS | _(rustc --version)_ |
| laptop | _(fill in: model, chip)_ | macOS | _(rustc --version)_ |

## Frame budget

60 FPS → **16.6 ms per frame**. Reference resolution: **640×360 = 230,400 pixels**
(± 72 ns per pixel if every pixel is touched once).

> From week 3, Claude keeps a table here of what each engine part costs per frame, on
> which machine.

| Part | Time per frame | Machine | Week |
|---|---|---|---|
| _(empty)_ | | | |

---

## Entries

<!--
### <date>: <short title>
- **Week / part**:
- **Machine**:
- **Question**: what did we want to know?
- **Prediction** (before measuring):
- **Measurement before**:
- **Change**: (one change, in words)
- **Measurement after**:
- **Speed-up**: (factor or %; within noise?)
- **Explanation**: (allocations / complexity / memory layout / frame budget & builds)
- **Kept the change?**: yes / no, and why
- **Commit**:
-->

_(no entries yet)_
