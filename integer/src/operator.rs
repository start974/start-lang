/// the operator `$trait` (`$op`) between `&Integer` or `Integer` and each of
/// the primitive integer types `$t`, and its assignment
macro_rules! primitive_operator {
    ($trait:ident $method:ident $op:tt, $assign:ident $assign_method:ident; $($t:ident)*) => {$(
        impl ::std::ops::$trait<$t> for &$crate::Integer {
            type Output = $crate::Integer;

            fn $method(self, other: $t) -> $crate::Integer {
                self $op $crate::Integer::from(other)
            }
        }

        impl ::std::ops::$trait<$t> for $crate::Integer {
            type Output = $crate::Integer;

            fn $method(self, other: $t) -> $crate::Integer {
                &self $op $crate::Integer::from(other)
            }
        }

        impl ::std::ops::$assign<$t> for $crate::Integer {
            fn $assign_method(&mut self, other: $t) {
                *self = &*self $op $crate::Integer::from(other);
            }
        }
    )*};
}

/// the operator `$trait` (`$op`) on `&Integer` and `&Integer` with `$apply`
/// (a function of two `&Integer`), then on the other combinations of
/// `Integer` and anything that borrows one, and its assignment `$assign`
macro_rules! binary_operator {
    ($trait:ident $method:ident $op:tt, $assign:ident $assign_method:ident, $apply:expr) => {
        impl<T> ::std::ops::$trait<T> for &$crate::Integer
        where
            T: ::std::borrow::Borrow<$crate::Integer>,
        {
            type Output = $crate::Integer;

            fn $method(self, other: T) -> $crate::Integer {
                ($apply)(self, other.borrow())
            }
        }

        impl<T> ::std::ops::$trait<T> for $crate::Integer
        where
            T: ::std::borrow::Borrow<$crate::Integer>,
        {
            type Output = $crate::Integer;

            fn $method(self, other: T) -> $crate::Integer {
                &self $op other
            }
        }

        impl<T> ::std::ops::$assign<T> for $crate::Integer
        where
            T: ::std::borrow::Borrow<$crate::Integer>,
        {
            fn $assign_method(&mut self, other: T) {
                *self = &*self $op other;
            }
        }

        primitive_operator!(
            $trait $method $op, $assign $assign_method;
            u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize
        );
    };
}

/// the shift `$trait` (`$op`) of `&Integer` or `Integer` by a number of bits
/// of each of the primitive integer types `$t`, and its assignment
macro_rules! shift_by_primitive {
    ($trait:ident $method:ident $op:tt, $assign:ident $assign_method:ident, $apply:expr; $($t:ident)*) => {$(
        impl ::std::ops::$trait<$t> for &$crate::Integer {
            type Output = $crate::Integer;

            fn $method(self, bits: $t) -> $crate::Integer {
                ($apply)(self, $crate::shift::amount(bits))
            }
        }

        impl ::std::ops::$trait<$t> for $crate::Integer {
            type Output = $crate::Integer;

            fn $method(self, bits: $t) -> $crate::Integer {
                &self $op bits
            }
        }

        impl ::std::ops::$assign<$t> for $crate::Integer {
            fn $assign_method(&mut self, bits: $t) {
                *self = &*self $op bits;
            }
        }
    )*};
}

/// the shift `$trait` (`$op`) by a number of bits, a primitive integer or
/// anything that borrows an `Integer`, with `$apply` (a function of an
/// `&Integer` and the number of bits), and its assignment `$assign`
macro_rules! shift_operator {
    ($trait:ident $method:ident $op:tt, $assign:ident $assign_method:ident, $apply:expr) => {
        impl<T> ::std::ops::$trait<T> for &$crate::Integer
        where
            T: ::std::borrow::Borrow<$crate::Integer>,
        {
            type Output = $crate::Integer;

            fn $method(self, bits: T) -> $crate::Integer {
                ($apply)(self, $crate::shift::amount(bits.borrow()))
            }
        }

        impl<T> ::std::ops::$trait<T> for $crate::Integer
        where
            T: ::std::borrow::Borrow<$crate::Integer>,
        {
            type Output = $crate::Integer;

            fn $method(self, bits: T) -> $crate::Integer {
                &self $op bits
            }
        }

        impl<T> ::std::ops::$assign<T> for $crate::Integer
        where
            T: ::std::borrow::Borrow<$crate::Integer>,
        {
            fn $assign_method(&mut self, bits: T) {
                *self = &*self $op bits;
            }
        }

        shift_by_primitive!(
            $trait $method $op, $assign $assign_method, $apply;
            u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize
        );
    };
}
