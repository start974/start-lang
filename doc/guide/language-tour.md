# Language tour

[← Home](../Home.md)

> Describes v0.2.0-beta.3. The formal definition is in the
> [grammar](../reference/grammar.md), [inference](../reference/inference.md), [type checking](../reference/type-checking.md) and
> [semantics](../reference/semantics.md) pages.

A file is a sequence of **commands**. A command has no end mark: it ends where
the next one starts, or at the end of the file. Newlines and indentation have no
meaning.

## Definitions

```
def a : u8 := 3
def b : u8 := a              (* with a type annotation *)
```

## `main`

A file of code (`.scod`) has one `main`, its entry point, of type `u8`: its
value is the exit code of `startlang run`. A sandbox (`.snbx`) has none.

```
(* a.scod *)
def a : u8 := 3
main : u8 := a
```

```sh
startlang run a.scod; echo $?    # 3
```

A file of code without `main` does not run ([RUN-002](../reference/errors/RUN-002.md)),
and a second `main` is left out ([LOW-004](../reference/errors/LOW-004.md)).

## Type aliases

```
type N := u8
type N1 := N
def c : N1 := 4
```

Aliases are unfolded when types are compared.

A literal takes the type expected (`def a : u16 := 42`); with none, it is an
`i32` (a decimal number, an `f32`). A number that does not fit its type is an
error, and a type is never converted to another one.

## Builtin types

| Type | Literals |
|------|----------|
| `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | `42`, `1_000`, `0x2A`, `0o52`, `0b101010`, `42u8` |
| `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | the same, `42i16` |
| `f32`, `f64` | `1.5`, `1_000.25`, `1.5e-3`, `1.5f32` |
| `bool` | `true`, `false` |
| `char` | `'a'`, `'τ'`, `'\n'`, `'\x7E'`, `'\126'`, `'\o176'`, `'\u{3C4}'` |

## Expressions

- a variable: `a`
- a literal: `42`, `'a'`
- parentheses: `(a)`
- a type restriction: `(a : u8)`

## Commands that print

| Command | Prints |
|---------|--------|
| `#eval e` | the value of `e` |
| `#check e` | the type of `e` |
| `#help x` | the type or definition of `x`, and its documentation |

## Comments and documentation

```
(* a comment *)
(* comments nest: (* this one *) is inside *)

(** a documentation comment,
    shown by #help *)
def d := 0
```
