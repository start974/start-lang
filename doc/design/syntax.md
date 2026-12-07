# Syntax

> **Status:** the commands, the keywords, the definitions without `rec` and
> the forward references of a file of code are implemented (v0.2.0-beta.3).
> The sections marked *Not implemented yet* are planned.

## Commands

- A command has no end mark: it ends where the next command keyword, or the
  next `#`, starts. Newlines and indentation have no meaning; the
  formatter handles the layout.

  ```
  type N := u8
  def two : N := 2
  #eval two
  ```
- The commands of a sandbox start with `#` (`#eval`, `#check`, `#help`),
  in a `.snbx` as in the REPL: one token, read by the lexer, that code
  cannot be mistaken for. They are only allowed in `.snbx` files and in
  the REPL; the other kinds only contain declarations. Another `#name` is
  a lexing error listing the commands.
- `eval`, `check` and `help` are not keywords: they stay free as names.
- A command has no operator shortcut: the symbols stay free for `.synt`
  notations.

## Keywords

All keywords are lowercase with short names, no long aliases.

| Keyword | Command or declaration |
|---------|------------------------|
| `def`   | a definition           |
| `type`  | a type definition      |
| `use`   | an import              |
| `#eval`  | prints a value         |
| `#check` | prints a type          |
| `#help`  | prints a definition and its documentation |

| Role         | Keywords                                                                                       | Kind       |
|--------------|------------------------------------------------------------------------------------------------|------------|
| Declarations | `def`, `rec`, `type`, `main`, `test`, `lemma`, `proof`, `notation`                             | reserved   |
| Imports      | `use`                                                                                          | reserved   |
| Visibility   | `pub`                                                                                          | reserved   |
| Expressions  | `let`, `in`, `if`, `then`, `else`, `match`, `with`, `where`, `assert`, `copy`, `free`, `panic` | reserved   |
| Commands     | `#eval`, `#check`, `#help` (tokens of their own, not names)                                    | reserved   |
| Built-ins    | `bool`, `char`, `i8` … `i128`, `isize`, `u8` … `u128`, `usize`, `f32`, `f64`, `true`, `false` (no stdlib in v0.2: names come with `std`) | reserved   |
| File kinds   | `synt`, `code`, `prop` (`proof` is already reserved)                                           | contextual |
| Path roots   | `lib`, `super`, `self`                                                                         | contextual |
| Renaming     | `as`                                                                                           | contextual |
| Types        | `const`                                                                                        | contextual |

A contextual keyword is only special in its position (`const` in a type) and can be used as an
identifier elsewhere.

```
def code := 1          (* ok: code is contextual *)
use code std.nat       (* code is a file kind here *)
def let := 3           (* error: let is reserved *)
```

## Delimiters

> **Not implemented yet.** Only the parentheses around an expression exist; groups of paths and preconditions come with the modules (v0.3) and the proofs (v0.11).

- `( … )` for tuples of paths (`use` groups, `pub(…)`), and to open a
  module locally in an expression: `std.nat.(add 1 (mul 2 3))`.
- `{ … }` for preconditions (see [proofs](./proofs.md)).
- No block form.

## Definitions

> **Implemented:** `def name (: ty)? := e`. **Not implemented yet:** visibility, `rec`, `where`, case analysis and pattern matching (functions v0.6, ADT v0.7).

```
visibility def (rec)? name (: ty)? := e
```

- The type in the header is optional, but mandatory for anything `pub`
  (see [visibility](./visibility.md)).
- Definitions work by case analysis; pattern matching follows the usual
  rules: exhaustiveness check and **no overlap** between cases (no "first
  case wins"). A last `_` case means "all the other cases" and is not an
  overlap.
- No `inline` keyword and no `where` for code: a helper local to one
  expression is written with `let` (`where` only names hypotheses, see
  [proofs](./proofs.md)).

## Monadic `let*`

> **Not implemented yet.** Comes with `let` and the monads (v0.5.0-beta.1, v0.8.0-beta.3).

Code in a monad (`IO`, `State σ`, `Option`, …) is written with `let*`, the
monadic form of `let`:

```
let* p := e in body      ≡      bind e (p => body)
```

- `bind` comes from the `Monad` instance of the type of `e` (v0.8.0-beta.3), so
  `let*` works for every monad.
- `let*` is one token (no space between `let` and `*`); a step whose result
  is not used is bound to `_`.
- It is a notation defined in the stdlib `.synt` (v0.9), not a built-in.

```
def next : State i32 i32 :=
  let* n := get in
  let* _ := put (add n 1) in
  pure n
```

## Free declaration order and recursion

> **Implemented:** a definition of a file of code can be used before it is defined; a cycle of definitions is an error ([`RES-005`](../reference/errors/RES-005.md)). **Not implemented yet:** `rec`, recursive types, forward references across files (v0.3).

- A declaration can be used before it is defined (in the file, and across
  files since cyclic imports are allowed). Names are resolved in two
  passes; a dependency graph computes the checking order.
- Recursion is explicit: every definition of a cycle must be `def rec`
  (`rec` after `def`), otherwise the cycle is an error. `rec` is only
  allowed on functions.
- Recursive types are explicit too: `type rec`, only on sum types; a cycle
  of type aliases is always an error.

```
pub def rec even : u32 -> bool := | 0 => true  | n + 1 => odd n
pub def rec odd  : u32 -> bool := | 0 => false | n + 1 => even n

def a : ℕ := b              (* error: cycle without rec *)
def b : ℕ := a
def rec c : ℕ := c          (* error: only functions can be rec *)

type rec list α := | nil | cons α (list α)
type list2 α := | nil | cons α (list2 α)  (* error: recursive without rec *)
type rec t := u                           (* error: alias, not a sum type *)
```

## Equality

> **Not implemented yet.** Comes with the functions and the propositions.

- `==` is the computed equality of the code (a boolean); `=` is the
  logical equality of propositions (to confirm).
