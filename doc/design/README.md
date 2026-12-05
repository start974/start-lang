# Design

[← Home](../Home.md)

Decisions taken for startlang, by topic. The [roadmap](../roadmap/roadmap.md)
says *when* each part is delivered; these pages say *what* it is.

## Implemented

What the compiler does today (v0.2.0-beta.3). A page that is not whole
says which of its sections are not implemented yet.

| Page | Topic |
|------|-------|
| [Compilation phases](./pipeline.md) | The phases and the IRs, on the whole source; one pass after the other |
| [File kinds](./file-kinds.md) | Extensions, `FileKind`, sandbox, import table between kinds |
| [Syntax](./syntax.md) | Commands, keywords, delimiters, definitions, recursion |
| [Tooling](./tooling.md) | CLI, `main`, tests, documentation, REPL, LSP, plugins |
| [Memory and base types](./memory.md) | Value types, affine types and `const` (no GC) |

## Not implemented yet

Decisions taken for what comes next, version by version in the
[roadmap](../roadmap/roadmap.md).

| Page | Topic |
|------|-------|
| [Backend](./backend.md) | Cranelift JIT / AOT, Rust FFI |
| [Modules and imports](./modules.md) | Module layout, `use`, `projet.toml`, prelude, std |
| [Visibility](./visibility.md) | `pub(…)` markers, re-exports, explicit types |
| [Notations (`.synt`)](./notations.md) | `.synt`, three-phase parsing |
| [Input / output](./io.md) | Input / output: world token hidden in an `IO` monad |
| [State](./state.md) | No mutable references: state monad, in-place update, `StateT` |
| [Logic, proofs and preconditions](./proofs.md) | Logic, proofs, preconditions and obligations |
