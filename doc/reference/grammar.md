# Grammar

[← Home](../Home.md)

Special characters:

- _<ANY>_ is any character
- _<END>_ is the end of the source
- _<IDENT>_ is an identifier as defined by
  [Unicode Standard Annex #31](https://www.unicode.org/reports/tr31/)
- _<HT>_, _<LF>_, _<CR>_ are the control characters of the ASCII table 9, 10
  and 13: horizontal tab, new line, carriage return

Text in quotes is written as is, nothing is escaped in it: `"\"` is one
backslash, `"""` one double quote.

Names: a rule in lowercase (`expression`), a token in uppercase
(`IDENTIFIER`), a fixed token as its text in quotes (`":="`). An error uses
the same names in `Expected` and `Found`. Each rule is described just before
its definition.

A `~` before the name of a rule marks a silent rule: when an error expects it
alone, it shows what is inside the rule instead of its name, one item of the
list per alternative (`DIGIT_HEX` is shown as `[0..9]`, `[A..F]`, `[a..f]`);
in a longer item (`"\x" DIGIT_HEX{2}`) the name stays. The `~` is written
only where the rule is defined, not where it is used.

A rule named as a role (`expression_variable`, `type_variable`, `type_builtin`,
`boolean`, `number`, `character`) is shown with that role by the formatter
and the printer (its color, a style of the theme of the same name); this is
not part of the grammar.

## Lexer

- `tokens`: the whole source, as tokens
- `TOKEN`: a name, a keyword, a symbol, a number, a decimal number or a
  character
- `EOI`: the end of the source

```ebnf
tokens := trivia(TOKEN)* trivia(EOI)
TOKEN :=
  IDENTIFIER
| KEYWORD
| SYMBOL
| QUERY
| DECIMAL
| NUMBER
| CHAR
EOI := <END>
```

### Trivia

Tokens are separated by spaces, blank lines and comments. The comments and
the blank lines are kept for the formatter; the spaces and a single line
feed are dropped.

- `trivia(rule)`: `rule`, with the spaces, blank lines and comments before it
- `BLANK_LINES`: two line feeds or more, with only spaces or tabs between
- `WS`: a space, a tab or a line feed
- `INLINE_WS`: a space or a tab
- `NEWLINE`: a line feed

```ebnf
trivia(rule) := (BLANK_LINES | WS* COMMENT | WS* DOC)* WS* rule
BLANK_LINES := (INLINE_WS* NEWLINE){2,}
WS := INLINE_WS | NEWLINE
INLINE_WS := " " | <HT>
NEWLINE := <LF> | <CR> <LF>
```

### Comment

Comments nest: a `(*` inside a comment needs its own `*)`. `(**)` is an
empty comment.

- `COMMENT`: a comment, `(* … *)`
- `DOC`: a documentation comment, `(** … *)`
- `COMMENT_BODY`: the text of a comment, nested comments included

```ebnf
COMMENT := "(*" COMMENT_BODY "*)"
DOC := "(**" COMMENT_BODY "*)"
COMMENT_BODY := (COMMENT | <ANY but "(*" or "*)">)*
```

### Identifier

- `IDENTIFIER`: a name

```ebnf
IDENTIFIER := <IDENT> "'"*
```

A keyword is never a name: it is read as a `KEYWORD`, not as an `IDENTIFIER`.

### Keyword, symbol and query

- `KEYWORD`: a reserved word, one that could be a name, matched whole (never
  the start of a name: `types`, `def'`)
- `SYMBOL`: what is written in quotes and could not be a name: `:=`, `:`,
  `(`, `)`
- `QUERY`: `#` and its name, in one token, in a sandbox; another name is an
  error ([`LEX-003`](./errors/LEX-003.md))

The parser never uses `KEYWORD`, `SYMBOL` or `QUERY`: it writes the text itself
in quotes (`"def"`, `":="`, `"#eval"`). An error shows a symbol or a query
found as its text (`"#eval"`) and a keyword with its name (`KEYWORD "u8"`, as it cannot be
told from a name by its text).

### Number

- `NUMBER`: a number, with the type of its suffix if it has one
- `NUMBER_SUFFIX`: the type of a number, written right after its digits (`42u8`)
- `NUMBER_DEC`, `NUMBER_HEX`, `NUMBER_OCT`, `NUMBER_BIT`: a number in base
  10, 16, 8 or 2
- `NUMBER_F(D)`: digits `D`, separated by `_`
- `DIGIT`, `DIGIT_HEX`, `DIGIT_OCT`, `DIGIT_BIT`: a digit of base 10, 16, 8
  or 2, silent rules

```ebnf
NUMBER := (NUMBER_DEC | NUMBER_HEX | NUMBER_OCT | NUMBER_BIT) NUMBER_SUFFIX?

NUMBER_SUFFIX :=
  "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
| "u8" | "u16" | "u32" | "u64" | "u128" | "usize"

NUMBER_DEC := NUMBER_F(DIGIT)
NUMBER_HEX := "0" ("x" | "X") NUMBER_F(DIGIT_HEX)
NUMBER_OCT := "0" ("o" | "O") NUMBER_F(DIGIT_OCT)
NUMBER_BIT := "0" ("b" | "B") NUMBER_F(DIGIT_BIT)

NUMBER_F(D) := D ("_"* D)*

~DIGIT := [0..9]
~DIGIT_HEX := [0..9] | [A..F] | [a..f]
~DIGIT_OCT := [0..7]
~DIGIT_BIT := [0..1]
```

### Decimal number

- `DECIMAL`: a number with a point, digits before it, digits after it or
  none (`1.5`, `1.`, not `.5`), tried before `NUMBER`; only in base 10. Its text is kept as
  written, its value is read once its type is known
- `FLOAT_SUFFIX`: the type of a decimal number, written right after it (`1.5f32`)
- `EXPONENT`: a power of ten, its sign is part of the token (`1.5e-3`); an `e`
  without digit after it (`1.5e`) is no exponent: the `e` is the
  invalid character

```ebnf
DECIMAL := NUMBER_F(DIGIT) "." NUMBER_F(DIGIT)? EXPONENT? FLOAT_SUFFIX?

EXPONENT := ("e" | "E") "-"? NUMBER_F(DIGIT)

FLOAT_SUFFIX := "f32" | "f64"
```

A character that is no digit in a `DECIMAL`, or an `e` without digit after it,
is an error ([`LEX-006`](./errors/LEX-006.md)) on that character: the token is kept.

### Character

- `CHAR`: a character in quotes, `'a'`
- `CHAR_LIT`: a character or an escape, `a`, `\n`
- `ESCAPE_CHAR`: an escape; `\DDD` (decimal) and `\oOOO` (octal) are at
  most 255, `\u{…}` is a Unicode scalar value

```ebnf
CHAR := "'" CHAR_LIT "'"

CHAR_LIT :=
  ESCAPE_CHAR
| <ANY but "'", "\", <LF>, <CR> or <HT>>

ESCAPE_CHAR := "\"
    ( "\" | """ | "'" | "n" | "r" | "t"
    | DIGIT{3} | "x" DIGIT_HEX{2} | "o" DIGIT_OCT{3}
    | "u{" DIGIT_HEX+ "}" )
```

## Parser

Text in quotes is a `KEYWORD`, a `SYMBOL` or a `QUERY` of the lexer, written as is.

### Literal

- `literal`: `true`, `false`, a number, a decimal number or a character
- `boolean`: `true` or `false`
- `number`: a number
- `decimal`: a number with a point
- `character`: a character

```ebnf
literal :=
  boolean
| number
| decimal
| character

boolean := "true" | "false"
number := NUMBER
decimal := DECIMAL
character := CHAR
```

### Type

- `type`: a type
- `type_variable`: a type variable
- `type_builtin`: a built-in type, `i8` … `isize`, `u8` … `usize`, `f32`, `f64`, `bool` or `char`

```ebnf
type := type_builtin | type_variable

type_variable := IDENTIFIER
type_builtin :=
  "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
| "u8" | "u16" | "u32" | "u64" | "u128" | "usize"
| "f32" | "f64"
| "bool" | "char"
```

### Type definition

- `type_definition`: a type name and the type it stands for

```ebnf
type_definition := type_variable ":=" type
```

### Expression

- `expression`: an expression
- `expression@1`: an expression, with its type after `:` or not
- `expression@0`: an expression in parentheses, a negation, a name or a
  literal
- `expression_variable`: an expression variable

```ebnf
expression := expression@1

expression@1 :=
  expression@0 ":" type
| expression@0

expression@0 :=
  "(" expression ")"
| expression_variable
| literal

expression_variable := IDENTIFIER
```

### Expression definition

- `expression_definition`: a name, its type or not, and its value

```ebnf
expression_definition := expression_variable (":" type)? ":=" expression
```

### Code

A file of code (`.scod`) holds definitions and a `main`; no query.

- `definition`: the definition of an expression or of a type
- `main`: the entry point; its value is the exit code of the program
- `main_definition`: the type of `main`, `u8`, and its value
- `file_code`: the definitions and the `main`, in any order, up to its end; a
  `main` after the first one is an error of the lowering, left out

```ebnf
definition :=
  "def" expression_definition
| "type" type_definition

main := "main" main_definition
main_definition := ":" "u8" ":=" expression

file_code := (definition | main)* EOI
```

### Sandbox

A sandbox (`.snbx`, the TUI) holds definitions and queries; no `main`. A
command (a definition, a query) has no end mark: it ends where the next one
starts, or at the end of the source.

- `query`: `#eval`, `#check` or `#help`
- `file_sandbox`: the queries and the definitions (as in a file of code), in
  any order, up to its end; a `main` is an error

```ebnf
query :=
  "#eval" expression
| "#check" expression
| "#help" expression_variable

file_sandbox := (query | definition)* EOI
```

### Errors

A command in error is skipped, from its first token up to the
next keyword of a command (`def`, `main`, `type`, `#eval`, `#check`, `#help`)
or the end of the source, and the parsing goes on there. So a query in a
file of code, and a `main` in a sandbox, are unexpected tokens. A `.` is no
token: it is an unexpected character.
