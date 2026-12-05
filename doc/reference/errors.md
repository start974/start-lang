# Errors

[← Home](../Home.md)

An error is named by a **tag** of three letters, the pass that reports it, and a
**number**: [`LEX-002`](./errors/LEX-002.md), [`PAR-002`](./errors/PAR-002.md), [`RES-004`](./errors/RES-004.md). The number is also the **exit code** of
the process: from 2 to 255, counted again in each pass, the first error of a pass being
`-002`. `0` is a success; `1` is never the number of an error, it is the exit code when there
are several errors (each one is printed with its own name). So [`LEX-002`](./errors/LEX-002.md) and [`PAR-002`](./errors/PAR-002.md) both
exit with `2`: the number says which error inside its pass, the tag says which pass. A pass
with errors stops the next ones: only the errors of the first pass that fails are printed.

Each page gives an example, as `startlang run` prints it, and how to fix it.

| Tag | Pass |
|-----|------|
| `COM` | Common: what every tool can fail on, a file read |
| `LEX` | Lexing |
| `PAR` | Parsing |
| `LOW` | Lowering |
| `RES` | Resolution |
| `INF` | Inference |
| `TYP` | Type checking |
| `GEN` | Codegen |
| `EXE` | Execution |
| `RUN` `FMT` `TUI` `LSP` | The tools `run`, `format`, `tui`, `lsp` |

## COM — Common

Not a pass (`pass::common`): a file read, before the passes, for every tool that reads one
(`run`, `format`).

| Tag | Error | Why |
|-----|-------|-----|
| [COM-002](./errors/COM-002.md) | Cannot read file | The file given to `run` or `format` does not exist, or it cannot be read (permissions). |
| [COM-003](./errors/COM-003.md) | Unknown file extension | The file is neither a file of code (`.scod`) nor a sandbox (`.snbx`). |

## LEX — Lexing

The text cut into tokens.

| Tag | Error | Why |
|-----|-------|-----|
| [LEX-002](./errors/LEX-002.md) | Unexpected character | A character that starts no token: neither a name, a number, a character literal, a symbol, a query nor a comment. |
| [LEX-003](./errors/LEX-003.md) | Unknown query | A `#` followed by a name that is no query (`#eval`, `#check`, `#help`), or by no name at all. |
| [LEX-004](./errors/LEX-004.md) | Comment not closed | A `(*` without its `*)`: the comment runs to the end of the file. |
| [LEX-005](./errors/LEX-005.md) | Number without digit | A base prefix (`0x`, `0o`, `0b`) with no digit after it. |
| [LEX-006](./errors/LEX-006.md) | Invalid digit | A character in a number that is not a digit of its base, or a `_` that is not between two digits. |
| [LEX-007](./errors/LEX-007.md) | Invalid escape | A `\` in a character literal followed by no escape: an unknown letter, a number above 255, or a unicode value that is no character. |
| [LEX-008](./errors/LEX-008.md) | Unescaped character | A quote, a line break or a tab written as is in a character literal: they are written as an escape. |
| [LEX-009](./errors/LEX-009.md) | Empty character | A character literal with nothing between its quotes. |
| [LEX-010](./errors/LEX-010.md) | Exponent too large | The exponent of a number with a point (`1.5e3`) does not fit in 64 bits: the number is read as 0. |

## PAR — Parsing

The tokens read as commands, by the grammar.

| Tag | Error | Why |
|-----|-------|-----|
| [PAR-002](./errors/PAR-002.md) | Parsing error | A token where the grammar expects another one: the note gives the tokens expected and the one found (a command in a file of code, a `main` in a sandbox). |

## LOW — Lowering

The commands checked against the kind of the file, and what the lowering does not read yet.

| Tag | Error | Why |
|-----|-------|-----|
| [LOW-002](./errors/LOW-002.md) | Number out of range | A number with a suffix that does not fit its type (`256u8`, `-5u8`): the number is kept. |
| [LOW-003](./errors/LOW-003.md) | Decimal number out of range | A number with a point and a suffix that is infinite in its type (`1.5e39f32`): the number is kept. |
| [LOW-004](./errors/LOW-004.md) | Main more than once | A `main` after the first one in a file of code: it has one entry point, the extra ones are left out. |

## RES — Resolution

Each name used, bound to its definition.

| Tag | Error | Why |
|-----|-------|-----|
| [RES-002](./errors/RES-002.md) | Name not found | A name used, but defined nowhere visible: neither in the file (before the use, in a sandbox) nor in a previous module. |
| [RES-003](./errors/RES-003.md) | Wrong kind of name | A name of the other kind: an expression used as a type, or a type used as an expression (they share one namespace). |
| [RES-004](./errors/RES-004.md) | Name defined twice | A second definition of a name in a file of code, whatever its kind. |
| [RES-005](./errors/RES-005.md) | Cycle of definitions | Definitions of a file of code that use each other, directly or through others: none can be computed first. |

## INF — Inference

The types left out, filled.

| Tag | Error | Why |
|-----|-------|-----|
| [INF-002](./errors/INF-002.md) | Number out of range | A number that no type holds: above `i32` with no type written, or out of the integer type written (`def a : u8 := 256`). |
| [INF-003](./errors/INF-003.md) | Decimal number out of range | A number with a point beyond the largest value of its floating-point type: `f32` with no type written, or the type written (`def a : f32 := 1.5e39`). |

## TYP — Type checking

The types of the expressions, checked.

| Tag | Error | Why |
|-----|-------|-----|
| [TYP-002](./errors/TYP-002.md) | Type mismatch | An expression whose type is not the one expected: by an annotation (`: T`), or by the type written on a definition. |

## GEN — Codegen

The checked module turned into code for the vm.

None yet.

## EXE — Execution

The code run by the vm.

None yet.

## Tools — `RUN`, `FMT`, `TUI`, `LSP`

The errors of one tool, none of the passes: its own numbers, from 2.

### `RUN`

The command `startlang run`.

| Tag | Error | Why |
|-----|-------|-----|
| [RUN-002](./errors/RUN-002.md) | No `main` | `run` is given a file of code (`.scod`) without a `main`: nothing says what to run. |

### `FMT`

The command `startlang format`.

| Tag | Error | Why |
|-----|-------|-----|
| [FMT-002](./errors/FMT-002.md) | Cannot write file | `format` (`--overwrite`, the default) cannot rewrite the file: it is read-only, or its directory is missing. |

### `TUI`

The interactive session.

| Tag | Error | Why |
|-----|-------|-----|
| [TUI-002](./errors/TUI-002.md) | The TUI needs a terminal | `startlang tui` was started with its input or output redirected: the interactive session draws in a terminal. |

### `LSP`

None yet.
