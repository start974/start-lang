# Command line

[← Home](../Home.md)

> Describes v0.2.0-beta.3. The target CLI is in [design/tooling](../design/tooling.md).

```
startlang <COMMAND>
```

| Command | Description |
|---------|-------------|
| `run [--debug <phases>] <path>` | Interprets a file. A sandbox (`.snbx`): exit code `0` on success, non-zero on error. A file of code (`.scod`): the value of its `main`; one without a `main` is an error ([RUN-002](../reference/errors/RUN-002.md)) |
| `tui` | Starts the interactive session in a terminal UI (see [TUI](./tui.md)); needs a terminal (error [TUI-002](../reference/errors/TUI-002.md) otherwise) |
| `format <path>` | Formats a file (see below) |
| `lsp` | Starts the language server on stdio |
| `--help`, `--version` | |

## `format`

| Option | Effect |
|--------|--------|
| `--overwrite` | Rewrites the file in place (default) |
| `--print` | Prints the formatted file |
| `--diff` | Prints a diff with the formatted file; non-zero exit code if it differs |

One option at most: `--print --diff` is refused by the command line (exit code 2).

The formatter keeps the comments and changes only the layout and a few
details: the parentheses that change nothing are removed, a number is
grouped again in its base (`0XFF_FF` → `0xffff`, `1000000` → `1_000_000`),
a comment is trimmed, and a documentation `(** … *)` is written back as
markdown, its blocks of startlang (no tag, or `startlang`) formatted and
written without their tag (as written if they have an error).

## Errors

Errors print a code, the source excerpt and labels; each code is explained,
with how to fix it, in [Errors](../reference/errors.md):

```
[RES-002] Error: Name not found.
   ╭─[ error.snbx:1:7 ]
   │
 1 │ #help Not_exists
   │       ─────┬────
   │            ╰────── Name Not_exists not found.
```

## Debugging

`--debug` takes a comma-separated list of phases; each one prints the
representation it built, before the outputs of the file, between the lines
`================== START <name> ===================` and
`=================== END <name> ====================`, `<name>` being the IR (`token`, `pir`, `sir`, `kir`, `dependencies`, `tir`, `lir`):

| Phase | Prints |
|-------|--------|
| `lexing` | the tokens, one per line: `IDENTIFIER(a)`, `NUMBER(0x2A)` as written, `CHAR('c')`, the comments |
| `parsing` | `pir`: the file as written (keywords, parentheses, comments, numbers) |
| `lowering` | `sir`: the commands in source order, no name resolved (`def a : N := 42`, `eval a`) |
| `resolution` | `kir`: the module, every use shown `name@id` |
| `dependencies` | the dependency graph of the module, in `dot` |
| `inference` | `kir` with the types filled |
| `type-checking` | `tir`: each definition with its type as given |
| `codegen` | `lir`: the globals (`global #0.0 (* a *) := 42`), then `evals` of a sandbox (`eval #0.1 := #0.0`), or the `main` of a file of code |

The representations after `lowering` have a format of their own, not the
syntax of the source: a command without its `#` (`eval a`), a documentation
on the line before its definition. A module (`kir`, `tir`)
is printed as its header (`module name@id`, its documentation), then its
sections: its type definitions, its expression definitions (the fresh ones,
of an `#eval` or a `#check`, named `_`), its commands.

The phases print in pipeline order, whatever the order given. A phase with
errors prints nothing, and the phases after it do not run; `dependencies`
prints the graph even with errors:

```
$ startlang run --debug resolution,inference file.snbx
================== START kir ===================
module file@0

(* --- types --- *)

(* --- expressions --- *)
(** the answer *)
def a@0.0 : u8 := 42
def _@0.1 := a@0.0

(* --- commands --- *)
define a@0.0
eval _@0.1
=================== END kir ====================
================== START kir ===================
module file@0

(* --- types --- *)

(* --- expressions --- *)
(** the answer *)
def a@0.0 : u8 := 42u8
def _@0.1 : u8 := a@0.0

(* --- commands --- *)
define a@0.0
eval _@0.1
=================== END kir ====================
42
```

with `file.snbx`:

```
(** the answer *)
def a : u8 := 42
#eval a
```
