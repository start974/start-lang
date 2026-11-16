# Errors

[← Home](../Home.md)

Every error has a code: its hundreds give the phase that reports it. The
exit code of `startlang run` is the code of the error if there is only one
(modulo 256: 304 gives 48), `1` if there are several.

| Range | Phase |
|-------|-------|
| 1xx | the tool: files, terminal |
| 2xx | lexing, parsing, lowering: the text and its structure |
| 3xx | resolution and typing: the names and the types |

A phase with errors stops the next ones: only the errors of the first
phase that fails are printed.

## Table

| Code | Error | Why | Example |
|------|-------|-----|---------|
| 101 | Cannot read file | The file does not exist, or it cannot be read. | `startlang run missing.snbx` |
| 102 | Cannot write file | `format` cannot rewrite the file: read-only, or its directory is missing. | `chmod a-w a.snbx; startlang format a.snbx` |
| 103 | The TUI needs a terminal | `startlang tui` with its input or output redirected. | `startlang tui < /dev/null` |
| 104 | Unknown file extension | A file neither `.scod` nor `.snbx` (`.st` included). | `startlang run old.st` |
| 201 | Lexing error | A character that starts no token, a comment not closed, a bad character literal… | `def c := 'ab'.` |
| 202 | Parsing error | A token where the grammar expects another one. | `def a 1.` (no `:=`) |
| 203 | Command outside a sandbox | A command (`Eval`, `TypeOf`, `Help`) in a file of code: a `.scod` only holds definitions. | `Eval a.` in a `.scod` |
| 301 | Name not found | A name used but defined nowhere visible. | `Eval x.` |
| 302 | Type mismatch | An expression whose type is not the one expected. | `def a : bool := 1.` |
| 303 | Wrong kind of name | An expression used as a type, or a type as an expression. | `def a := 1.` then `Eval 1 : a.` |
| 304 | Name defined twice | A second definition of a name in a `.scod` (a sandbox shadows it instead). | `def a := 1.` then `def a := 2.` in a `.scod` |
| 305 | Cycle of definitions | Definitions that use each other, directly or not. | `def a := b.` then `def b := a.` in a `.scod` |

## Examples

Each one as `startlang run` prints it.

```
$ startlang run command.scod          (* def a := 1.  Eval a. *)
[203] Error: Command outside a sandbox.
   ╭─[ command.scod:2:1 ]
   │
 2 │ Eval a.
   │ ───┬───
   │    ╰───── A file of code (`.scod`) has no command.
   │
   │ Help: write the commands (`eval`, `typeof`, `help`) in a `.snbx`, or in the TUI
```

```
$ startlang run twice.scod            (* def a := 1.  def a := 2. *)
[304] Error: Name defined twice.
   ╭─[ twice.scod:2:5 ]
   │
 2 │ def a := 2.
   │     ┬
   │     ╰── a is already defined in this file.
   │
   │ Help: rename one of the two definitions
```

```
$ startlang run cycle.scod            (* def a := b.  def b := a. *)
[305] Error: Cycle of definitions.
   ╭─[ cycle.scod:1:5 ]
   │
 1 │ def a := b.
   │     ┬
   │     ╰── a → b → a: each one uses the next.
   │
   │ Help: a definition cannot use itself, even through others
```
