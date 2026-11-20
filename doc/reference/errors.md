# Errors

[← Home](../Home.md)

Every error has a code; its thousands and hundreds tell what reports it:
`1xx` the errors common to every tool, then one hundred per pass, in the
order of the pipeline (`2xx` to `9xx`), and `1xxx` the errors of one tool,
one hundred per tool. A pass with errors stops the next ones: only the errors
of the first pass that fails are printed. The exit code of `startlang run` is
the code of the error if there is only one (modulo 256: 504 gives 248, 1301
gives 21), `1` if there are several.

Each page gives an example, as `startlang run` prints it, and how to fix it.

## 1xx — Common

Not a pass (`pass::common`): what every tool can fail on, a file read or
written, before and after the passes.

| Code | Error | Why |
|------|-------|-----|
| [101](./errors/101.md) | Cannot read file | The file given to `run`, `format` or the LSP does not exist, or it cannot be read (permissions). |
| [102](./errors/102.md) | Unknown file extension | The file is neither a file of code (`.scod`) nor a sandbox (`.snbx`); the old `.st` included. |
| [103](./errors/103.md) | Cannot write file | `format` (`--overwrite`, the default) cannot rewrite the file: it is read-only, or its directory is missing. |

## 2xx — Lexing

The text cut into tokens.

| Code | Error | Why |
|------|-------|-----|
| [201](./errors/201.md) | Unexpected character | A character that starts no token: neither a name, a number, a character literal, a command, an operator nor a comment. |
| [202](./errors/202.md) | Unknown command | A `#` followed by a name that is no command, or by no name at all. |
| [203](./errors/203.md) | Comment not closed | A `(*` without its `*)`: the comment runs to the end of the file. |
| [204](./errors/204.md) | Number without digit | A base prefix (`0x`, `0o`, `0b`) with no digit after it. |
| [205](./errors/205.md) | Invalid digit | A character in a number that is not a digit of its base, or a `_` that is not between two digits. |
| [206](./errors/206.md) | Invalid escape | A `\` in a character literal followed by no escape: an unknown letter, a number above 255, or a unicode value that is no character. |
| [207](./errors/207.md) | Unescaped character | A quote, a line break or a tab written as is in a character literal: they are written as an escape. |
| [208](./errors/208.md) | Empty character | A character literal with nothing between its quotes. |

## 3xx — Parsing

The tokens read as commands, by the grammar.

| Code | Error | Why |
|------|-------|-----|
| [301](./errors/301.md) | Parsing error | A token where the grammar expects another one: the note gives the tokens expected and the one found. |

## 4xx — Lowering

The commands checked against the kind of the file.

| Code | Error | Why |
|------|-------|-----|
| [401](./errors/401.md) | Command outside a sandbox | A command (`#eval`, `#check`, `#help`) in a file of code: a `.scod` holds definitions only. |

## 5xx — Resolution

Each name used, bound to its definition.

| Code | Error | Why |
|------|-------|-----|
| [501](./errors/501.md) | Name not found | A name used, but defined nowhere visible: neither in the file (before the use, in a sandbox) nor in a previous module. |
| [503](./errors/503.md) | Wrong kind of name | A name of the other kind: an expression used as a type, or a type used as an expression (they share one namespace). |
| [504](./errors/504.md) | Name defined twice | A second definition of a name in a file of code, whatever its kind. |
| [505](./errors/505.md) | Cycle of definitions | Definitions of a file of code that use each other, directly or through others: none can be computed first. |

## 6xx — Inference

The types left out, filled.

None yet.

## 7xx — Type checking

The types of the expressions, checked.

| Code | Error | Why |
|------|-------|-----|
| [701](./errors/701.md) | Type mismatch | An expression whose type is not the one expected: by an annotation (`: T`), or by the type written on a definition. |

## 8xx — Codegen

The checked module turned into code for the vm.

None yet.

## 9xx — Execution

The code run by the vm.

None yet.

## 1xxx — Tools

The errors of one tool, one hundred codes per tool: `11xx` `run`, `12xx`
`format`, `13xx` `tui`, `14xx` `lsp`.

### 11xx — `run`

None yet.

### 12xx — `format`

None yet.

### 13xx — `tui`

The interactive session.

| Code | Error | Why |
|------|-------|-----|
| [1301](./errors/1301.md) | The TUI needs a terminal | `startlang tui` was started with its input or output redirected: the interactive session draws in a terminal. |

### 14xx — `lsp`

None yet.
