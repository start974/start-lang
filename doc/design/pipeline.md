# Compilation phases

[← Design](./README.md)

How a source goes from text to execution. The long-term pipeline (projects,
notations, proofs, Cranelift) is in the [roadmap](../roadmap/roadmap.md#compilation-pipeline-target);
this page fixes the phases of v0.2, which everything after builds on.

## Before (v0.1)

`Interpreter::run` (`startlang/src/interpreter/interpret.rs`) loops **one
command at a time**:

```
rest of the file ─► lex until "." ─► parse one command ─► type ─► run ─► next
```

- The lexer stops at the final `.`: the dot is what separates commands, and
  the rest of the file is lexed again for every command.
- The loop stops at the first error (`continue_parsing`).
- `Set DebugLexer.` changes how the *next* commands are lexed, because
  phases are interleaved.
- The file runner, the REPL and the LSP each implement the `Interpreter`
  trait, with the stdlib loading copied three times.

This cannot survive v0.2.0-beta.3: without the final dot, the lexer cannot find the
end of a command alone.

## Since v0.2.0-beta.1

Each phase runs on the **whole source** and returns its result **and** all
its errors:

```
Source ─► 1. lex ─► tokens ─► 2. parse ─► pir ─► 3. lower ─► sir ─► 4. check ─► 5. type ─► tir ─► 6. codegen ─► lir ─► 7. run
```

From v0.2.0-beta.3, a kernel IR `kir` sits between `sir` and `tir`, and
the types are inferred, then checked, in two passes:

```
pir ─lowering─► sir ─resolution─► kir ─inference─► kir ─type_checking─► tir ─codegen─► lir ─vm─► lir (eval values filled)
```

### Representations

Every representation is named `<letter>ir`, the letter saying the stage, and
is a module of the single crate **`ir`**: `ir::token`, `ir::pir`, `ir::sir`,
`ir::kir` (v0.2.0-beta.3), `ir::tir`, `ir::lir`; what several of them share is in
`ir::builtin` (`BuiltinType`) and `ir::printer` (`Pretty`, `Printer`),
re-exported by each that uses them; `Node` is in `ir::sir`, re-exported by
`kir`. `ir` also holds `ir::location`, the crate `location` (sources, spans)
re-exported; diagnostics (`diagnostic`) are a separate crate: the passes build their diagnostics themselves
(`pass::type_checking::error`, …), so `ir` does not depend on `diagnostic`. A client imports the modules it needs
(`use ir::{pir, tir};`) and writes `pir::Expression`, `tir::Type`. The trees
`pir`, `sir` and `tir` have the **same module layout** (`command`,
`definition`, `expression`, `ty`, `pattern`, `constant`, …) and the **same type
names**: `pir::Expression`, `sir::Expression`, `tir::Expression` are the same
node at three stages, found at the same path in each module.

| Name | Stands for | Is | Built by | Contains | Used by |
|------|------------|----|----------|----------|---------|
| `token` | tokens | tokens | `lexing` | tokens, comments attached to them | parsing |
| `pir` | *parse IR* | CST, concrete syntax tree (renamed from `cst`) | `parsing` | everything written: keywords as spelled (`Def` / `Definition`), parentheses, comments, documentation, operators | formatter, LSP (positions, comments) |
| `sir` | *surface IR* | AST, untyped | `lowering` | `pir` without its artefacts (keyword variants, parentheses, comments, trivia): the surface, sugar included, commands in source order, documentation as text; no name resolved (a use is its name and its span); construction API for code with sugar, names as text | resolution |
| `kir` | *kernel IR* (v0.2.0-beta.3) | kernel, untyped | `resolution` (the first pass between `sir` and `kir`) | names resolved, in one namespace for types and expressions (shadowing of a `.snbx` / the TUI, forward references of a `.scod`); ids are a path from the root (package, tree of modules, definition), separate for types (`TypeId`) and expressions (`ExprId`); few kinds of nodes, rich in information: no sugar nor notation node (the `elaboration`, v0.5, `kir` →* `kir`, replaces the notations by kernel nodes annotated with their origin); a graph of definitions without order plus the ordered commands; environments (name, span, documentation, optional type), module documentation; robust construction API (only valid `kir` can be built); each node keeps its span (its origin, written or desugared from a construct, with the first sugar in v0.2.0-beta.4) | inference, checking, proofs (v0.6), obligations (v0.7) |
| `tir` | *typed IR* | typed AST | `type_checking` | the information of `kir`, checked; every expression has its type on its node; its own environments | codegen, LSP hover |
| `lir` | *low IR* | backend IR | `codegen` | an executable part ([backend](./backend.md)): a global per definition (`#0`) with its type, loaded as is by the vm / the JIT; the ordered commands, each with its span and answer (`eval`: expression, type and value, filled at compile time by the vm; `typeof`: type; `help`: the definition); the previous information kept on the side | VM, Cranelift (v0.2.0-beta.5), TUI, `run`, LSP |

Naming rule: a representation is a module `ir::<letter>ir`; a pass going
from one to the next is a module of the crate **`pass`**, named after the
action (`pass::lexing`, `pass::parsing`, `pass::lowering`, `pass::expand`,
`pass::resolution`, `pass::type_checking`, `pass::codegen`, and `pass::execution` until
Cranelift). Each pass is a trait on the representation it reads, taking a
whole file and returning the next representation or all its errors
(`text.lex(source, kind)`, `tokens.parse()`, `pir.lower()`,
`sir.resolve::<Ordered>(program)`, `kir.type_check(&env)`,
`tir.generate(&mut codegen)`, `lir.execute(&mut vm)`); a tool chains them (`and_then`), so a pass
only runs if the one before had no error. The envs of the passes, the codegen and the vm
keep their state between files (the inputs of the TUI), the resolver is
given the program of the previous ones; the tool prints the representation
of each phase `--debug` asks for.

`sir` keeps the sugar and the notations as the user wrote them, for the LSP
(hover, go to the notation) and for messages; `kir` is the kernel, so
inference, typing and proofs never depend on the sugar or the notations in
scope, but each node keeps where it comes from so that the errors speak of
what the user wrote. In v0.2.0-beta.3 there is no sugar nor notation yet,
so there is no elaboration yet: it comes in v0.5, on `kir`, after the
resolution.

### Phases

| # | Phase | Input → output | Errors | Module of `pass` |
|---|-------|----------------|--------|-------|
| 0 | Load | path / REPL input → `Source` (id, content; its `FileKind`, from the id, in v0.2.0-beta.3) | unreadable file, unknown extension | `ir::location` |
| 1 | Lex | `Source` → all tokens, up to `EndOfInput` | bad characters, unclosed comments / literals; lexing continues after an error | `lexing` |
| 2 | Parse | tokens → `pir::File` (every command) | syntax errors, one per broken command; resynchronizes on the next command start | `parsing` |
| 3 | Lower | `pir::File` → `sir::File` | none: structural only | `lowering` |
| 4 | Check | `sir::File` → `sir::File` | rules of the file kind (v0.2.0-beta.3): commands only in `.snbx`, one `main` in `.scod` | not written yet ([TODO](../../TODO.md) step 7) |
| 5 | Resolve | `sir::File` → `kir::Module` | an unknown name, or a name of the wrong kind (expression / type); the command is left out | `resolution` |
| 6 | Type | `kir::Module` + env → `tir::Module` + env | all typing errors; a definition that fails is marked broken, and every definition or command that uses it is skipped silently: only the original error is shown | `type_checking` |
| 7 | Codegen | `tir::Module` + globals → `lir::Module` (the globals) + globals; each `Eval` → an expression of `lir` | internal errors only | `codegen` |
| 8 | Run | `lir::Module` + env → env (globals defined); each `Eval` evaluated from them → output, exit code | runtime errors | `execution` (Cranelift in v0.2.0-beta.5) |

From v0.2.0-beta.3, *lower* only drops the artefacts of `pir`, and *type*
is split: `resolution` (`sir` → `kir`, names resolved, ids),
`inference` (`kir` → `kir`, fills the optional types, shown by the LSP even
if the checking fails), `type_checking` (`kir` → `tir`, checks, in the order of the
dependency graph; a cycle is an error); *run* fills the values of the
`eval` in `lir`. Modules (v0.3) extend the resolution (`use`, paths); the
notations (v0.5) bring the `elaboration` (`kir` →* `kir`, between
*resolution* and *inference*).

### Rules

- **A phase never stops at its first error**: it reports every error it can
  find, each with its recovery (how the phase went on) and a help (how to
  fix it).
- **Phases are independent**: a phase runs only if the phase before has no
  error (the tool chains them with `and_then`); a file with a lexing error reports only
  the lexing errors.
- **Nothing runs if any error was found** before phase 8: no `eval` output
  from a file that does not type-check (already the case today for the VM).
- **Errors are sorted by position** before printing, whatever the phase.
- **No driver**: each tool builds its passes and calls them one after the
  other (`startlang/src/run.rs`, the TUI session, which goes back to the
  state before an input with errors, and the LSP); `startlang/src/compile.rs`
  gives the outputs in command order:

| Client | Phases | Last step |
|--------|--------|-----------|
| `startlang run` | 0–7 | prints, exits with the error code (`main` in v0.2.0-beta.3) |
| REPL | 1–7 per input | env (type checker + VM) kept between inputs |
| LSP | 0–7 | errors → diagnostics, `tir` → hover; *info* diagnostics: `TypeOf` / `Help` from type checking, `Eval` by running, only in a sandbox (every `.st` in beta.1, `.snbx` from beta.3) and only if there is no error |
| `startlang format` | 0–2 | prints the `pir::File` (the formatter never sees `sir`) |

- No stdlib since v0.2.0-beta.3: the built-in types and constants are
  keywords (`nat`, `bool`, `char`, `true`, `false`); the `std` project comes
  in v0.3.0-beta.2.

### Debug output

Phases are no longer interleaved, so a command inside a file cannot change
how that same file is lexed. Debug output becomes an option of the tools:

- CLI: `startlang run --debug lexing,parsing,lowering,type-checking,codegen file`: each
  phase named prints the representation it built, once it has no error
  (tokens, `pir`, `sir`, `tir`, `lir`), before the outputs of the file.
- `Set` / `Unset` are removed from the language; the REPL has no debug
  output for now.

### Consequences

- Error output changes: a pass with several errors now reports all of them,
  so some `trycmd` snapshots change. These diffs are reviewed, as for v0.2.0-beta.3.
- The lexer drops the "until `.`" rule; the dot stays an ordinary token until
  v0.2.0-beta.3 removes it, so v0.2.0-beta.1 does not change the syntax.
- The REPL needs another way to know an input is complete once the dot is
  gone (v0.2.0-beta.3): the terminal UI of v0.2.0-beta.2 runs the input on
  Enter, and a separate key inserts a new line.

## Open questions

- [x] Place of the `elaboration` (v0.5): on `kir`, after the resolution
      (`kir<NotationUse>` →* `kir<Infallible>`, looped until no notation is
      left). The body of a notation is resolved where it is defined
      (hygiene for free), one resolution finds the names and the notations,
      and inference and type checking only accept `kir<Infallible>`: no notation
      left, guaranteed by the Rust types. After the dynamic grammar, no sugar
      is defined in the compiler: every sugar is a notation.
- [x] Typing errors found on `kir`: mapped back to the sugar the user wrote
      (`a + b`, `let (a, b) := …`): each node of `kir` keeps its origin
      (written, or desugared from a construct); a notation can give its own
      error messages (v0.5).
- [x] REPL: end of input without the final dot: the user decides. In the
      terminal UI (v0.2.0-beta.2), Enter runs the whole input and a separate
      key inserts a new line.
