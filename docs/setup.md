# Setup: toolchain, editor, project, benchmarks and profilers

> **For Claude**: guide the student step by step. Have them **type every command
> themselves** and share the output. Briefly explain **why** at each step. Claude runs
> nothing here (Rule 1). Version numbers and package names may have changed; when in doubt,
> have the student check the official docs.

---

## A. Rust toolchain (week 1, session 1)

1. **What's installed?**
   - `rustc --version`, `cargo --version`, `rustup --version`
   - If `rustup` doesn't work, Rust was probably installed via `pacman` (package `rust`).
2. **Advice: use `rustup`.** It manages components (clippy, rustfmt, rust-src) and
   updates the way the Rust docs expect. On CachyOS/Arch: install the `rustup` package via
   `pacman` (it replaces the `rust` package), then `rustup default stable`.
   - Ask the student: "What's the difference between a toolchain from your package manager
     and one from rustup? Pros and cons?"
3. **Check components**: `rustup component list --installed`. You need at least `clippy`,
   `rustfmt` and `rust-src` (used by rust-analyzer). Add missing ones with
   `rustup component add …`.
4. **Linker**: `cargo` needs a C linker. On CachyOS, `base-devel` (with `gcc`) is usually
   present. Check with `gcc --version`.
5. **Updating**: `rustup update`. Do this now and then, not in the middle of a week.
6. **PATH**: binaries installed with `cargo install` go to `~/.cargo/bin`. That directory
   must be in your `PATH` (`echo $PATH`).

### On the MacBook

- Install Rust via the official installer from https://rustup.rs (not Homebrew), so both
  machines use `rustup`.
- The Xcode Command Line Tools provide the linker: `xcode-select --install`.
- Keep both machines on the same toolchain version (`rustc --version`). Remember: never
  compare benchmark numbers across the two machines.

## B. Editor

### B1. Turn AI features off

- **VS Code**: search Settings for **`chat.disableAIFeatures`** and check it. This disables
  the built-in AI features (chat, inline suggestions) and the Copilot extensions. Also
  disable or uninstall any other AI extensions. Can also be set per project in the
  workspace settings.
- **RustRover** (if used later): disable the AI Assistant plugin and full-line code
  completion in Settings.
- Claude asks at the start of every session whether this is still off.

### B2. VS Code extensions

| Extension | ID | Why |
|---|---|---|
| **rust-analyzer** | `rust-lang.rust-analyzer` | Language support: types, errors, go-to-definition. Essential. |
| **CodeLLDB** | `vadimcn.vscode-lldb` | Debugger. Step through code and inspect variables, useful for loops. |
| **Even Better TOML** | `tamasfe.even-better-toml` | Syntax and validation for `Cargo.toml`. |
| **Dependi** | `fill-labs.dependi` | Shows in `Cargo.toml` whether crates are up to date (successor of "crates"). |
| *Error Lens* (optional) | `usernamehw.errorlens` | Shows errors inline. **Note**: still read the full error in the terminal (`cargo build`); it's much richer. |

> On the open-source build of VS Code (`code` from the repos), extensions come from Open
> VSX instead of the Microsoft Marketplace. rust-analyzer and CodeLLDB are there too; check
> the rest.

### B3. Recommended settings (workspace)

Let the student find and enable these in the Settings UI, or put them in
`.vscode/settings.json` (which is committed, so they sync to the MacBook):
- **rust-analyzer: Check Command** set to `clippy` (`rust-analyzer.check.command`), so
  clippy warnings show up in the editor immediately.
- **Format on Save** for Rust with rust-analyzer as formatter. Optional: `cargo fmt` stays
  a fixed step in the refactor phase anyway.
- Keep **inlay hints** on. They show inferred types, which is very educational. Ask
  regularly: "What type do you think this is?" and let the student check.

## C. The project

1. Create a project folder, e.g. `~/projects/<engine-name>`. Let the student pick the name.
2. Put `CLAUDE.md` and the `docs/` folder in its root.
3. In that folder: `cargo init --lib`. Ask:
   - "What's the difference between a lib crate and a bin crate?"
   - "Which files did cargo create, and what does each do?"
   - "Did cargo also create a git repo? How do you check?"
4. Replace the generated `.gitignore` with the project's minimal one (`/target/`, `/out/`,
   `.claude/settings.local.json`, `.idea/`, `.DS_Store`). Ask why `/target/` must be
   ignored and why `Cargo.lock` is committed.
5. Run `cargo test` and explore the generated example test (see week 1, session 1).
6. First commit: `chore: initial project setup`.

**Expected structure (grows per week)**

```
<project>/
├── CLAUDE.md
├── docs/                 ← only Claude writes here
├── Cargo.toml
├── src/
│   ├── lib.rs
│   └── math/             ← week 1 (the student chooses the exact layout)
├── benches/              ← from week 2: criterion benchmarks
├── examples/             ← from week 3: demos
├── tests/                ← from week 3: integration tests
└── out/                  ← rendered output, ignored by git
```

## D. Kata crate (week 1, session 2)

A **separate** project next to the engine for loop and algorithm exercises, so the engine
stays clean.
- Next to the engine folder: `cargo new --lib katas`. Tests first here too.
- Claude gives kata assignments in words; the student writes tests and implementation.
- The ownership puzzles from week 2 and the week 1 timing experiment also go here.

## E. Optional: Rustlings

Small exercises to drill syntax. Good as a 10–15 minute warm-up or for extra reps.
- Install: `cargo install rustlings`. Initialize **outside** the engine project:
  `rustlings init`, then `cd rustlings` and `rustlings`.
- If `rustlings` isn't found, check that `~/.cargo/bin` is in your `PATH`.
- Don't use the built-in hints or solutions before trying yourself.

## F. Week 3: window dependencies

`minifb` needs X11 and/or Wayland libraries on Linux (such as `libxkbcommon` and
`wayland`). On a CachyOS desktop these are usually present already.
- Let the student read the *Build instructions* in the `minifb` README
  (github.com/emoon/rust_minifb) and find the right Arch package names themselves.
- Add it with `cargo add minifb`. Ask: "What changed in `Cargo.toml` and `Cargo.lock`, and
  why do both exist?"

## G. Debugging (from week 2)

- CodeLLDB can generate a launch configuration from `Cargo.toml`. Tests can be debugged
  too, via the "Debug" button rust-analyzer shows above each test.
- Use the debugger especially for loops: set a breakpoint inside the loop and watch the
  variables per iteration. Compare with your hand trace.

## H. Benchmarks with criterion (week 2)

- Let the student read the *Getting Started* chapter of the criterion book
  (`resources.md`) and set it up themselves: criterion as a **dev-dependency**, a file in
  `benches/`, and a `[[bench]]` entry with the default harness turned off. Ask: "Why
  does criterion need its own harness? What's a dev-dependency, and why not a normal one?"
- Run with `cargo bench`. Ask: "Which profile does this build with? Why does that matter?"
- criterion keeps results in `target/criterion` and compares each run with the previous
  one. Ask: "What does 'change within noise threshold' mean?"
- HTML reports with plots are optional (a crate feature). Useful from week 8 for big-O
  charts.
- Record the machine (CachyOS desktop or MacBook) with every result in the log.

## I. Profilers (from week 3, in depth in week 11)

- **samply**: a sampling CPU profiler that works on both Linux and macOS and shows
  results in the Firefox Profiler UI. Usage: `samply record` followed by the command to
  profile, e.g. a release build of an example.
- **perf** (Linux only): available on CachyOS via `pacman`. Can also feed samply.
- **Instruments** (macOS): comes with Xcode, an alternative on the MacBook.
- For readable profiles, the release build needs debug info. Let the student find out in
  the Cargo Book how to enable it (`[profile.release]`), and ask what it costs.
- Profiler output files (such as `perf.data`) don't belong in git. When they appear, the
  student adds them to `.gitignore`.
