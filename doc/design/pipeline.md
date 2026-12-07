# Compilation phases

> **Status:** implemented (v0.2.0-beta.3), except the elaboration (v0.9) and
> the Cranelift backend (v0.2.0-beta.4).

[← Design](./README.md)

How a source goes from text to execution. The long-term pipeline (projects,
notations, proofs, Cranelift) is in the [roadmap](../roadmap/roadmap.md#compilation-pipeline-target);
this page fixes the phases of v0.2, which everything after builds on.

## Phases

Each phase runs on the **whole source** and returns its result **and** all
its errors; a kernel IR `kir` sits between `sir` and `tir`, and the types are
inferred, then checked, in two passes:

```
pir ─lowering─► sir ─resolution─► kir ─inference─► kir ─type_checking─► tir ─codegen─► lir ─vm─► values
```

### Representations

Every representation is named `<letter>ir`, the letter saying the stage, and
is a module of the single crate **`ir`**: `ir::token`, `ir::pir`, `ir::sir`,
`ir::kir`, `ir::tir`, `ir::lir`; what several of them share is in
`ir::builtin` (`BuiltinType`) and `ir::printer` (`Annotation`, the pieces
every IR annotates when it prints, `Pretty`, `Printer`); `Node` is in `ir::sir`, re-exported by
`kir`. `ir` also holds `ir::location`, the crate `location` (sources, spans)
re-exported; diagnostics (`diagnostic`) are a separate crate: the passes build their diagnostics themselves
(`pass::type_checking::error`, …), so `ir` does not depend on `diagnostic`. A client imports the modules it needs
(`use ir::{pir, tir};`) and writes `pir::Expression`, `tir::Type`. The trees
`pir` and `sir` have the **same module layout** (`definition`, `expression`,
`file`, `query`, `ty`) and `pir`, `sir` and `tir` the **same type names** where
the node is the same: `pir::Expression`, `sir::Expression`, `tir::Expression`
are the same node at three stages, found at the same path in each module
(`expression`).

| Name | Stands for | Is | Built by | Contains | Used by |
|------|------------|----|----------|----------|---------|
| `token` | tokens | tokens | `lexing` | tokens, comments attached to them | parsing |
| `pir` | *parse IR* | CST, concrete syntax tree | `parsing` | everything written: keywords as spelled, parentheses, comments, documentation, symbols | formatter, LSP (positions, comments) |
| `sir` | *surface IR* | AST, untyped | `lowering` | `pir` without its artefacts (keyword variants, parentheses, comments, trivia): the surface, sugar included, commands in source order, documentation as text; no name resolved (a use is its name and its span); construction API for code with sugar, names as text | resolution |
| `kir` | *kernel IR* | kernel, untyped | `resolution` (the first pass between `sir` and `kir`) | names resolved, in one namespace for types and expressions (shadowing of a `.snbx` / the TUI, forward references of a `.scod`); ids are a path from the root (package, tree of modules, definition), separate for types (`TypeId`) and expressions (`ExprId`); few kinds of nodes, rich in information: no sugar nor notation node (the `elaboration`, v0.9, `kir` →* `kir`, replaces the notations by kernel nodes annotated with their origin); a graph of definitions without order plus the ordered commands; environments (name, span, documentation, optional type), module documentation; robust construction API (only valid `kir` can be built); each node keeps its span (its origin, written or desugared from a construct, with the first sugar in v0.2.0-beta.4) | inference, checking, proofs (v0.10), obligations (v0.11) |
| `tir` | *typed IR* | typed AST | `type_checking` | the information of `kir`, checked; every expression has its type on its node; its own environments | codegen, LSP hover |
| `lir` | *low IR* | backend IR | `codegen` | an executable part ([backend](./backend.md)): a global per definition (`#0.0`), loaded as is by the vm / the JIT, in the order of the ids; then an entry, either the `eval`s of a sandbox (`Entry::Evals`) or the `main` of a file of code (`Entry::Main`, not a global); no type, no span | VM, Cranelift (v0.2.0-beta.4), TUI, `run`, LSP |

Naming rule: a representation is a module `ir::<letter>ir`; a pass going
from one to the next is a module of the crate **`pass`**, named after the
action (`pass::lexing`, `pass::parsing`, `pass::lowering`, `pass::expand`,
`pass::resolution`, `pass::type_checking`, `pass::codegen`, and `pass::execution` until
Cranelift). Each pass is a trait on the representation it reads, taking a
whole file and returning the next representation or all its errors
(`text.lex(source, kind)`, `tokens.parse()`, `pir.lower()`,
`sir.resolve(&env)`, `kir.infer(&env)`, `kir.type_check(&env)`,
`tir.generate()`, `lir.execute(&mut vm)`); a tool chains them (`and_then`), so a pass
only runs if the one before had no error. The envs of the passes, the codegen and the vm
keep their state between files (the inputs of the TUI), the resolver is
given the program of the previous ones; the tool prints the representation
of each phase `--debug` asks for.

`sir` keeps the sugar and the notations as the user wrote them, for the LSP
(hover, go to the notation) and for messages; `kir` is the kernel, so
inference, typing and proofs never depend on the sugar or the notations in
scope, but each node keeps where it comes from so that the errors speak of
what the user wrote. There is no sugar nor notation yet, so no elaboration yet: it
comes in v0.9, on `kir`, after the resolution.

### Phases

| # | Phase | Input → output | Errors | Module of `pass` |
|---|-------|----------------|--------|-------|
| 0 | Load | path / REPL input → `Source` (id, content; its `FileKind`, from the id) | unreadable file, unknown extension | `ir::location` |
| 1 | Lex | `Source` → all tokens, up to `EndOfInput` | bad characters, unclosed comments / literals; lexing continues after an error | `lexing` |
| 2 | Parse | tokens → `pir::File` (every command) | syntax errors, one per broken command; resynchronizes on the next command start | `parsing` |
| 3 | Lower | `pir::File` → `sir::File` | a number out of the range of its suffix ([`LOW-002`](../reference/errors/LOW-002.md), [`LOW-003`](../reference/errors/LOW-003.md)), a `main` after the first one ([`LOW-004`](../reference/errors/LOW-004.md), left out) | `lowering` |
| 4 | Resolve | `sir::File` → `kir::Module` | an unknown name, or a name of the wrong kind (expression / type), a name defined twice, a cycle of definitions; the command is left out | `resolution` |
| 5 | Infer | `kir::Module` → `kir::Module` | a number out of the range of its type ([`INF-002`](../reference/errors/INF-002.md), [`INF-003`](../reference/errors/INF-003.md)); the types left out are filled | `inference` |
| 6 | Type | `kir::Module` + env → `tir::Module` + env | all typing errors ([`TYP-002`](../reference/errors/TYP-002.md)), the type of `main` included (`u8`); a definition that fails is marked broken, and every definition or command that uses it is skipped silently: only the original error is shown | `type_checking` |
| 7 | Codegen | `tir::Module` → `lir::Module`: the globals, and the entry: the `#eval`s of a sandbox, or the `main` of a file of code (not a global) | none | `codegen` |
| 8 | Run | `lir::Module` + env → env (globals defined); the entry evaluated from them → the values; the exit code of a file of code is its `main` | none for now | `execution` (Cranelift in v0.2.0-beta.4) |

*Lower* drops the artefacts of `pir`, and *type* is split: `resolution` (`sir` → `kir`, names resolved, ids),
`inference` (`kir` → `kir`, fills the optional types, shown by the LSP even
if the checking fails), `type_checking` (`kir` → `tir`, checks, in the order of the
dependency graph; a cycle is an error); *run* fills the values of the
`eval` in `lir`. Modules (v0.3) extend the resolution (`use`, paths); the
notations (v0.9) bring the `elaboration` (`kir` →* `kir`, between
*resolution* and *inference*).

### Rules

- **A phase never stops at its first error**: it reports every error it can
  find, each with its recovery (how the phase went on) and a help (how to
  fix it).
- **Phases are independent**: a phase runs only if the phase before has no
  error (the tool chains them with `and_then`); a file with a lexing error reports only
  the lexing errors.
- **Nothing runs if any error was found** before phase 8: no `eval` output
  from a file that does not type-check.
- **Errors are sorted by position** before printing, whatever the phase.
- **No driver**: each tool builds its passes and calls them one after the
  other (`startlang/src/run/mod.rs`, the TUI session, which goes back to the
  state before an input with errors, and the LSP), each printing the outputs in command order:

| Client | Phases | Last step |
|--------|--------|-----------|
| `startlang run` | 0–8 | prints; exits with the code of the only error (`1` for several), or, for a file of code, the value of its `main` ([`RUN-002`](../reference/errors/RUN-002.md) without one) |
| REPL | 1–7 per input | env (type checker + VM) kept between inputs |
| LSP | 0–7 | errors → diagnostics, `tir` → hover; *info* diagnostics: `#check` / `#help` from type checking, `#eval` by running, only in a sandbox (`.snbx`) and only if there is no error |
| `startlang format` | 0–2 | prints the `pir::File` (the formatter never sees `sir`) |

- No stdlib: the built-in types and constants are
  keywords (`u8` … `i128`, `f32`, `f64`, `bool`, `char`, `true`, `false`); the `std` project comes
  in v0.3.0-beta.2.

### Debug output

Debug output is an option of the tools, and a command inside a file cannot
change how that same file is lexed:

- CLI: `startlang run --debug lexing,parsing,lowering,resolution,dependencies,inference,type-checking,codegen file`:
  each phase named prints the representation it built, once it has no error
  (tokens, `pir`, `sir`, `kir`, its dependency graph, `tir`, `lir`), before the
  outputs of the file.
- The REPL has no debug output for now.

## Open questions

- [x] Place of the `elaboration` (v0.9): on `kir`, after the resolution
      (`kir<NotationUse>` →* `kir<Infallible>`, looped until no notation is
      left). The body of a notation is resolved where it is defined
      (hygiene for free), one resolution finds the names and the notations,
      and inference and type checking only accept `kir<Infallible>`: no notation
      left, guaranteed by the Rust types. After the dynamic grammar, no sugar
      is defined in the compiler: every sugar is a notation.
- [x] Typing errors found on `kir`: mapped back to the sugar the user wrote
      (`a + b`, `let (a, b) := …`): each node of `kir` keeps its origin
      (written, or desugared from a construct); a notation can give its own
      error messages (v0.9).
- [x] REPL: end of input: the user decides. In the terminal UI, Enter runs
      the whole input and a separate key inserts a new line.
