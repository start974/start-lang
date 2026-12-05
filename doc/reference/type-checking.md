# Type checking

[← Home](../Home.md)

> Describes v0.2.0-beta.3. The types left out are found before, by the
> [inference](./inference.md); these rules check a program whose types are
> all known.

`Γ` is the environment: the definitions seen so far with their type, and the
type aliases. `τ ≡ τ'` says two types are the same once the aliases are
unfolded (`type N := u8`: `N ≡ u8`); two built-in types are the same only if
they are the same type. A type is never converted to another one: no
conversion between integers, between an integer and a float, nor to or from a
`bool` or a `char`.

A mismatch is [`TYP-002`](./errors/TYP-002.md), reported on the expression whose type is wrong, with
the type expected and the one found. Each rule has its section.

## BOOL-TRUE and BOOL-FALSE

```
----------------------- BOOL-TRUE    ------------------------ BOOL-FALSE
  Γ ⊢ true : bool                      Γ ⊢ false : bool
```

`true` and `false` are the two values of `bool`: they have the type `bool`,
whatever is expected where they are written. `bool` is only compatible with
`bool`: in `def a : u8 := true` or `def a : u8 := false`, the body has the
type `bool`, not `u8` ([`TYP-002`](./errors/TYP-002.md)).

## CHAR

```
------------------------ CHAR
  Γ ⊢ 'c' : char
```

A character literal has the type `char`, and `char` is only compatible with
`char`: `def a : u8 := 'a'` and `def b : bool := 'a'` are [`TYP-002`](./errors/TYP-002.md). A `char`
is not a number.

## NUMBER and DECIMAL

```
  τ integer    n fits in τ         τ float    d finite in τ
------------------------ NUMBER    -------------------------- DECIMAL
  Γ ⊢ n : τ                         Γ ⊢ d : τ
```

A number has the type the [inference](./inference.md) gave it: its suffix
(`42u8`), the type expected where it is written (`def a : u16 := 42`,
`(42 : u16)`), else `i32` for an integer and `f32` for a number with a point.
The type checking only reads it: a number with no type has an error already
reported ([`INF-002`](./errors/INF-002.md), [`INF-003`](./errors/INF-003.md), [`LOW-002`](./errors/LOW-002.md), [`LOW-003`](./errors/LOW-003.md)), and the checking does
not run. An integer where a float is expected, or the other way, keeps its
own type and is a mismatch ([`TYP-002`](./errors/TYP-002.md)): `def a : f32 := 1`.

## VAR

```
----------------------- VAR
  Γ, x : τ ⊢ x : τ
```

A use of `x` has the type of its definition. A definition is declared in `Γ`
with its type before its body is checked, so a definition whose body has an
error still has a type: its uses give no other error. A name the resolution
could not find ([`RES-002`](./errors/RES-002.md)) has no type, and no error is added here.

## RESTRICT

```
  Γ ⊢ e : τ'    τ' ≡ τ
------------------------ RESTRICT
  Γ ⊢ (e : τ) : τ
```

`(e : τ)` is `e` if its type is `τ` once the aliases are unfolded, and has the
type `τ`. Otherwise it is [`TYP-002`](./errors/TYP-002.md), on `e`: `(true : u8)`. A restriction
does not convert: it only says which type is expected.

## DEFINITION-EXPR

A definition is checked after the ones it uses (the order of the dependency
graph, forward references allowed in a file of code); a cycle is an error
([`RES-005`](./errors/RES-005.md)).

```
  Γ ⊢ e : τ'    τ' ≡ τ    Γ, x : τ ⊢ ⋯
------------------------------------------ DEFINITION-EXPR
  Γ ⊢ def x : τ := e ⋯
```

The type `τ` is always there: written, or found by the inference for the
body. The body must have a type `τ'` equivalent to it; if not, [`TYP-002`](./errors/TYP-002.md) on the body,
and the command of the definition is left out. The definition is declared
with `τ` anyway, so the definitions that use it are checked.

## TYPE-ALIAS

```
  Γ, τ1 ≡ τ2 ⊢ ⋯
--------------------------- TYPE-ALIAS
  Γ ⊢ type τ1 := τ2 ⋯
```

`type N := u8` declares `N` as another name of `u8`, unfolded once and for
all: `type N1 := N` is `u8` too. An alias has no type of its own and no error
of its own: its uses are checked where they are written (`def a : N := 1`
is `def a : u8 := 1`).

## MAIN

```
  Γ ⊢ e : u8    Γ, main : u8 ⊢ ⋯
----------------------------------- MAIN
  Γ ⊢ main : u8 := e ⋯
```

The body of `main` has the type `u8`, as any definition of that type. Its
type, as written, must be `u8`: another type is [`TYP-002`](./errors/TYP-002.md), reported on `main`
itself (today the parser only reads `u8`, so it cannot happen). A file of code
has at most one `main` ([`LOW-004`](./errors/LOW-004.md)), and `main` is not a name the file can use.
