# Grammar

[← Home](../Home.md)

Special characters:

- _<ANY>_ is any character
- _<END>_ is the end of the source
- _<IDENT>_ is an identifier as defined by
  [Unicode Standard Annex #31](https://www.unicode.org/reports/tr31/)
- _<LF>_, _<CR>_, _<TAB>_ are the line feed, the carriage return and the tab

Text in quotes is written as is, nothing is escaped in it: `"\"` is one
backslash, `"""` one double quote.

Names: a rule in lowercase (`expression`), a token in uppercase
(`IDENTIFIER`), a fixed token as its text in quotes (`":="`). An error uses
the same names in `Expected` and `Found`. Each rule is described just before
its definition.

`display as …` after a rule is the role it is shown with by the formatter
and the printer (its color); it is not part of the grammar.

## Lexer

- `tokens`: the whole source, as tokens
- `TOKEN`: a name, a keyword, a command, a number, a character or an
  operator
- `EOI`: the end of the source

```ebnf
tokens := trivia(TOKEN)* trivia(EOI)
TOKEN := IDENTIFIER | KEYWORD | COMMAND | NUMBER | CHAR | OPERATOR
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
INLINE_WS := " " | <TAB>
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

### Keyword

- `KEYWORD`: a reserved word

```ebnf
KEYWORD := "def" | "type" | "nat" | "bool" | "char" | "true" | "false"
```

### Command

- `COMMAND`: a command of a sandbox, `#` and its name in one token; another
  name is an error (`LEX-003`)

```ebnf
COMMAND := "#eval" | "#check" | "#help"
```

### Number

- `NUMBER`: a number
- `NUMBER_DEC`, `NUMBER_HEX`, `NUMBER_OCT`, `NUMBER_BIT`: a number in base
  10, 16, 8 or 2
- `NUMBER_F(D)`: digits `D`, separated by `_`
- `DIGIT`, `DIGIT_HEX`, `DIGIT_OCT`, `DIGIT_BIT`: a digit of base 10, 16, 8
  or 2

```ebnf
NUMBER := NUMBER_DEC | NUMBER_HEX | NUMBER_OCT | NUMBER_BIT

NUMBER_DEC := NUMBER_F(DIGIT)
NUMBER_HEX := "0" ("x" | "X") NUMBER_F(DIGIT_HEX)
NUMBER_OCT := "0" ("o" | "O") NUMBER_F(DIGIT_OCT)
NUMBER_BIT := "0" ("b" | "B") NUMBER_F(DIGIT_BIT)

NUMBER_F(D) := D ("_"* D)*

DIGIT := [0..9]
DIGIT_HEX := DIGIT | [A..F] | [a..f]
DIGIT_OCT := [0..7]
DIGIT_BIT := [0..1]
```

### Character

- `CHAR`: a character in quotes, `'a'`
- `CHAR_LIT`: a character or an escape, `a`, `\n`
- `ESCAPE_CHAR`: an escape; `\DDD` (decimal) and `\oOOO` (octal) are at
  most 255, `\u{…}` is a Unicode scalar value

```ebnf
CHAR := "'" CHAR_LIT "'"

CHAR_LIT := ESCAPE_CHAR | <ANY but "'", "\", <LF>, <CR> or <TAB>>

ESCAPE_CHAR := "\"
    ( "\" | """ | "'" | "n" | "r" | "t"
    | DIGIT{3} | "x" DIGIT_HEX{2} | "o" DIGIT_OCT{3}
    | "u{" DIGIT_HEX+ "}" )
```

### Operator

- `OPERATOR`: an operator

```ebnf
OPERATOR := ":=" | ":" | "(" | ")"
```

## Parser

A word in quotes is a keyword; a word in quotes starting with `#` is a
command (`#eval`, `#check`, `#help`); other text in quotes is an `OPERATOR`.

### Constant

- `constant`: `true`, `false`, a number or a character

```ebnf
constant :=
| "true" | "false"                  display as constant
| NUMBER                            display as number
| CHAR                              display as character
```

### Pattern

- `pattern`: the name defined

```ebnf
pattern := IDENTIFIER               display as def_var
```

### Type

- `type`: a type
- `type_var`: a type name
- `type_builtin`: a built-in type, `nat`, `bool` or `char`

```ebnf
type :=
| type_builtin
| type_var

type_var := IDENTIFIER              display as ty_var
type_builtin := "nat" | "bool" | "char"   display as builtin
```

### Type definition

- `type_def`: a type name and the type it stands for

```ebnf
type_def := type_var ":=" type
```

### Expression

- `expression`: an expression
- `expression@1`: an expression, with its type after `:` or not
- `expression@0`: an expression in parentheses, a name or a constant
- `expr_var`: the name of an expression

```ebnf
expression := expression@1

expression@1 :=
| expression@0 ":" type
| expression@0

expression@0 :=
| "(" expression ")"
| expr_var
| constant

expr_var := IDENTIFIER              display as expr_var
```

### Expression definition

- `expr_def`: a name, its type or not, and its value

```ebnf
expr_def := pattern (":" type)? ":=" expression
```

### Command

- `command`: a command, a definition (`def`, `type`) or `#eval`, `#check`,
  `#help`; it has no end mark: it ends where the next command starts, or at
  the end of the source
- `help_var`: the name to explain

```ebnf
command :=
| "def" expr_def
| "type" type_def
| "#eval" expression
| "#check" expression
| "#help" help_var

help_var := IDENTIFIER              display as expr_var
```

### File

- `file`: the commands of a source, up to its end

```ebnf
file := command* EOI
```

A command in error is skipped, from its first token up to the next keyword
of a command (`def`, `type`, `#eval`, `#check`, `#help`) or the end of the
source, and the parsing goes on there. A `.` is no token: it is an unexpected
character.
