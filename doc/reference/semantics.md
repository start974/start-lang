# Semantics

[← Home](../Home.md)

> Describes v0.2.0-beta.3.

`Δ` is the environment of values: each definition evaluated so far with its
value. A program is only evaluated if it has no error.

## Values

A constant is its own value `V(c)`, of the type it was given: a machine
integer (`u8` … `u128`, `usize`, `i8` … `i128`, `isize`), a floating-point
number rounded once to its type (`f32`, `f64`), a boolean, a character. There
is no operation on them yet, so no overflow nor conversion.

```
---------------- CONSTANT
  Δ ⊢ c ⟶ V(c)


-------------------- VAR
  Δ, x = v ⊢ x ⟶ v


  Δ ⊢ e ⟶ v
----------------------- RESTRICT
  Δ ⊢ (e : τ) ⟶ v
```

A type restriction changes nothing at run time: the types are erased after
the type checking.

## Definitions

```
  Δ ⊢ e ⟶ v    Δ, x = v ⊢ ⋯
----------------------------- DEFINITION-EXPR
  Δ ⊢ def x := e ⋯
```

Each definition is evaluated once, after the definitions it uses (the order
of the dependency graph, so a definition can be written before the ones it
uses in a file of code); a type definition has no value.

## Files

A **sandbox** (`.snbx`) defines its definitions, then gives back the value of
each `#eval`, in the order of the commands (`#check` and `#help` give a type
and a documentation, not a value). In the TUI, the definitions of an input
stay for the next ones.

```
  Δ ⊢ e ⟶ v
------------------- EVAL
  Δ ⊢ #eval e  ⇒  v
```

A **file of code** (`.scod`) defines its definitions, then evaluates its
`main`: its value is the exit code of `startlang run`.

```
  Δ ⊢ e ⟶ n
------------------------------ MAIN
  Δ ⊢ main : u8 := e  ⇒  exit n
```

A file with an error is not evaluated: the exit code is the one of its error.
