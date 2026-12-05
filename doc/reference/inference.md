# Inference

[← Home](../Home.md)

> Describes v0.2.0-beta.3. The types found here are then checked by the
> [type checking](./type-checking.md).

The types left out are found before the checking, in the order of the
dependency graph, in two ways: forward, `Γ ⊢ e ⇒ τ` (the type `e` gives
itself), and backward, `Γ ⊢ e ⇐ τ` (the type `τ` `e` is written for). Only the
numbers take a type from where they are written; the other nodes give their
own. Each rule has its section.

## INT

```
  n fits in i32
-------------------- INT
  Γ ⊢ n ⇒ i32
```

An integer written without a suffix, where no type is expected, is an `i32`.
If it does not fit (above `2147483647`), it has no type: [`INF-002`](./errors/INF-002.md), and the
definition whose body it is has none either.

## DECIMAL

```
  d finite in f32
-------------------- DECIMAL
  Γ ⊢ d ⇒ f32
```

A number with a point, without a suffix nor a type expected, is an `f32`. One
beyond the largest `f32` has no type: [`INF-003`](./errors/INF-003.md).

## SUFFIX

```
------------------ SUFFIX
  Γ ⊢ nτ ⇒ τ
```

A number with a suffix (`42u8`, `1.5f32`) has the type of its suffix. The
lowering already checked that it fits ([`LOW-002`](./errors/LOW-002.md), [`LOW-003`](./errors/LOW-003.md)): nothing is left
to find.

## BOOL-TRUE and BOOL-FALSE

```
----------------------- BOOL-TRUE    ------------------------ BOOL-FALSE
  Γ ⊢ true ⇒ bool                      Γ ⊢ false ⇒ bool
```

`true` and `false` are the two values of `bool`. They are keywords, not
names: nothing in `Γ` can hide them. They have no suffix and no other type:
wherever they are written they give themselves the type `bool`, even where
another type is expected. `def a := true` has the type `bool`;
`def a : u8 := true` keeps `bool` (rule `AS-OTHER`) and the type checking
reports [`TYP-002`](./errors/TYP-002.md), as for `false`. A `bool` is never an integer, nor the other
way: `def a : bool := 1` is [`TYP-002`](./errors/TYP-002.md) too.

## CHAR

```
--------------------- CHAR
  Γ ⊢ 'c' ⇒ char
```

A character literal is a Unicode scalar value between quotes, and has the
type `char`: `'a'`, `'τ'`, or an escape (`'\n'`, `'\x7E'`, `'\126'`,
`'\o176'`, `'\u{3C4}'`). The lexer checks the literal (an escape out of range,
or an empty `''`, is a lexing error), so the inference has nothing to find:
no size, no range, no suffix. As for `bool`, a `char` is not a number:
`def a : u8 := 'a'` keeps `char` and is [`TYP-002`](./errors/TYP-002.md); there is no conversion
between a `char` and an integer.

## VAR

```
------------------ VAR
  Γ, x : τ ⊢ x ⇒ τ
```

A use of `x` has the type of its definition, written or inferred
(`INFERRED` below): this is why a definition is inferred after the ones it
uses.

## RESTRICT

```
  Γ ⊢ e ⇐ τ
---------------------- RESTRICT
  Γ ⊢ (e : τ) ⇒ τ
```

`(e : τ)` gives `e` the type `τ` it is written for (a number of `e` takes it
if it can), and has this type itself.

## INT-AS and DECIMAL-AS

```
  τ integer    n fits in τ         τ float    d finite in τ
------------------------ INT-AS   --------------------------- DECIMAL-AS
  Γ ⊢ n ⇐ τ                        Γ ⊢ d ⇐ τ
```

A number takes the type expected where it is written if it is of its kind: an
integer for an integer type, a number with a point for a float type
(`def a : u16 := 42`, `def b : f64 := 1.5`). If it does not fit, it has no
type ([`INF-002`](./errors/INF-002.md), [`INF-003`](./errors/INF-003.md), with the bounds of `τ`).

## AS-OTHER

```
  e is not a number of the kind of τ     Γ ⊢ e ⇒ τ'
------------------------------------------------------- AS-OTHER
  Γ ⊢ e ⇐ τ
```

`AS-OTHER` keeps the type `e` gives itself: a number for a type that is not of
its kind (`def a : bool := 1`), or any other expression (`true`, `'a'`, a
use), is typed forward and the mismatch is for the type checking ([`TYP-002`](./errors/TYP-002.md)).
A written type that is an alias is unfolded first (`type N := u8`,
`def a : N := 1`).

## WRITTEN and INFERRED

```
  Γ ⊢ e ⇐ τ    Γ, x : τ ⊢ ⋯           Γ ⊢ e ⇒ τ    Γ, x : τ ⊢ ⋯
------------------------------ WRITTEN  ----------------------------- INFERRED
  Γ ⊢ def x : τ := e ⋯                  Γ ⊢ def x := e ⋯
```

A definition with a written type keeps it and infers its body for it
(`WRITTEN`); one without gets the type of its body (`INFERRED`), which a use of
`x` then has (`VAR`). The inference stops at no error: it reports every
number out of range, and the checking comes after it only if there is none.
