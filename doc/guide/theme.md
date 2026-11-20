# Theme file

[← Home](../Home.md)

> **Outdated in v0.1.0**: the `--theme` flag and `assets/theme.yml` no longer
> exist; the themes are built into `startlang` (`startlang/src/printer/theme`). See
> [known issues](../changelog/v0.1.0.md#known-issues).

When **debug flags** or the **TUI** display program a theme is used.
By default is use the theme `assets/theme.yml`.
To change this theme use flag `--theme <theme.yml>`

## Default
```
width : 80

keyword:
  fg: "magenta"

operator:
  fg: "red"

definition_variable:
  fg: "blue"
  styles:
    - "bold"

expression_variable:
  fg: "blue"

type_variable:
  fg: "yellow"
  styles:
    - "italic"

number:
  fg: "green"
```

## Width
You can set with with key `width` and width need to be **positive**

## Colors
You can set color (`color`) using default color string:
```
color :=
  | "black"
  | "red"
  | "green"
  | "yellow"
  | "blue"
  | "magenta"
  | "purple"
  | "cyan"
  | "white"
  | "bright black"
  | "bright red"
  | "bright green"
  | "bright yellow"
  | "bright blue"
  | "bright magenta"
  | "bright cyan"
  | "bright white"
  | color_rgb
```

Or using a rgb color (`color_rgb`) with a list of **3 numbers between 0 and 255**.

## Styles
Style information (`style`) is in list of string:
```
style :=
  | "clear"
  | "bold"
  | "dimmed"
  | "italic"
  | "underline"
  | "blink"
  | "hidden"
  | "strikethrough"
```

## Style Information
Style information (`style_info`) is a combination of `color` and `style`.

```
style_info :=
    | "fg" : color
    | "bg" : color
    | "styles" : [ style* ]
```

## Theme
Theme can set somme expression or keyword of language:
- **keyword** keyword of languae
    - `def`
    - `type`
- **operator** operator of language
    - `:=`
    - `:`
- **definition_variable** variable in definition
- **expression_variable** variable in expression
- **type_variable** variable in type
- **number** numbers in expression

## Example
This is an example of correct file
```
width : 80

keyword:
  fg: "magenta"

operator:
  fg: [255, 0, 0]

definition_variable:
  fg: "blue"
  styles:
    - "bold"
    - "underline"

expression_variable:
  fg:
    - 0
    - 0
    - 255

type_variable:
  fg: "yellow"
  styles:
    - "italic"

number:
  fg: "green"
```
