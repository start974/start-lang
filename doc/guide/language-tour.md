# Language tour

[← Home](../Home.md)

> Describes v0.2.0-beta.3. The formal definition is in the
> [grammar](../reference/grammar.md), [typing](../reference/typing.md) and
> [semantics](../reference/semantics.md) pages.

A file is a sequence of **commands**. A command has no end mark: it ends where
the next one starts, or at the end of the file. Newlines and indentation have no
meaning.

## Definitions

```
def a := 3
def b : nat := a             (* with a type annotation *)
```

## Type aliases

```
type N := nat
type N1 := N
def c : N1 := 4
```

Aliases are unfolded when types are compared.

## Builtin types

| Type | Literals |
|------|----------|
| `nat` | `42`, `1_000`, `0x2A`, `0o52`, `0b101010` |
| `bool` | `true`, `false` |
| `char` | `'a'`, `'τ'`, `'\n'`, `'\x7E'`, `'\126'`, `'\o176'`, `'\u{3C4}'` |

## Expressions

- a variable: `a`
- a literal: `42`, `'a'`
- parentheses: `(a)`
- a type restriction: `(a : nat)`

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
