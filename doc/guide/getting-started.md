# Getting started

[← Home](../Home.md)

> Describes v0.2.0-beta.3.

## Install

From the repository root:

```sh
cargo install --path startlang
```

This installs the `startlang` binary.

## First file

Create `hello.snbx`:

```
(** the answer *)
def answer : u8 := 42

#eval answer
#check answer
#help answer
```

Run it:

```sh
startlang run hello.snbx
```

```
42
u8
answer : u8
  the answer
```

## A program

A file of code (`.scod`) has a `main`, which gives the exit code. Create
`hello.scod`:

```
def answer : u8 := 42
main : u8 := answer
```

```sh
startlang run hello.scod; echo $?    # 42
```

## Interactive session

```sh
startlang tui
```

A full-screen session in the terminal: type commands (over
several lines if you want: Shift+Enter or Alt+Enter), run them with Enter, and
see under each command what it gave. ↑ brings back the previous input, F1 or
Alt+H shows the keys, Ctrl+D quits. See [TUI](./tui.md).

## Editor

`startlang lsp` starts the language server on stdio. For Neovim, see
[startlang.nvim](https://github.com/start974/startlang.nvim).

## Next

- [Language tour](./language-tour.md)
- [Interactive session (TUI)](./tui.md)
- [Command line](./cli.md)
