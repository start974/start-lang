# Theme

[← Home](../Home.md)

> Describes v0.2.0-beta.3.

The outputs of `--debug`, the errors and the TUI are colored with a theme
built into `startlang` (`startlang/src/printer/theme`): the default theme, a
dark one in the style of Monokai (colors in 24 bits). It is the only one:
there is no flag nor file to change it yet.

## Code

The same colors for `pir`, `sir`, `kir`, `tir` and `lir` (`--debug parsing`,
`lowering`, `resolution`, `inference`, `type-checking`, `codegen`):

| Piece | Color | Style |
|-------|-------|-------|
| keyword (`def`, `type`, `main`, `#eval`) | `#f92672` pink | |
| symbol (`:=`, `:`) | `#f92672` pink | |
| name in a definition | `#a6e22e` green | |
| name in an expression | `#f8f8f2` white | |
| name in a type | `#66d9ef` cyan | italic |
| built-in type (`u8`, `bool`, …) | `#66d9ef` cyan | |
| integer, `true`, `false` | `#ae81ff` purple | |
| number with a point | `#d4b8ff` light purple | |
| character | `#e6db74` yellow | |
| documentation `(** … *)` | `#fd971f` orange | italic |
| comment `(* … *)` | `#75715e` gray | italic |
| error node of `kir` | `#f92672` pink | bold |

## Tokens

`--debug lexing`: the same colors for what the tokens share with the code,
and two of their own (the kind of the token, its identifier):

| Piece | Color | Style |
|-------|-------|-------|
| kind of the token | `#66d9ef` cyan | |
| identifier | `#a6e22e` green | |
| number | `#ae81ff` purple | |
| character | `#e6db74` yellow | |
| symbol | `#f92672` pink | |
| comment | `#75715e` gray | italic |
| documentation | `#fd971f` orange | italic |

## Errors

| Piece | Color | Style |
|-------|-------|-------|
| header | red | important part bold |
| text | default | important part red, bold |
| note | yellow | important part bold |
| frame, label under the code | red | |

## Width and numbers

The printer breaks a line at 80 columns, groups the digits of a number by 3
(`1_000_000`) and writes an exponent past 16 digits (`1.0e16`, `9.0e-5`).
