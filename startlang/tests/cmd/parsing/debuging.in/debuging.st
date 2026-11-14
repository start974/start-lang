
Type N1 := nat.

Type LongType_NNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNN :=
  N1.

Def long_number
    : N1 :=
  333_333_333_333_333_333_333_333_333_333_333_333_333_333_333_333_333_333_331.

Def n := (3 : nat).
Def n := 3 : nat.
Def n := ((3 : nat)).

Def c
  : LongType_NNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNN :=
  long_number.

Eval long_number.

TypeOf n.

Def b := true.

Def c := '\\'.

