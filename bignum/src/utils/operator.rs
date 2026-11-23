/// the operator `$trait` (`$op`) between `&BInt` or `BInt` and each of
/// the primitive integer types `$t`, and its assignment
macro_rules! primitive_operator {
    ($ty:ty; $trait:ident $method:ident $op:tt, $assign:ident $assign_method:ident; $($t:ident)*) => {$(
        impl ::std::ops::$trait<$t> for &$ty {
            type Output = $ty;

            fn $method(self, other: $t) -> $ty {
                self $op <$ty>::from(other)
            }
        }

        impl ::std::ops::$trait<$t> for $ty {
            type Output = $ty;

            fn $method(self, other: $t) -> $ty {
                &self $op <$ty>::from(other)
            }
        }

        impl ::std::ops::$assign<$t> for $ty {
            fn $assign_method(&mut self, other: $t) {
                *self = &*self $op <$ty>::from(other);
            }
        }
    )*};
}

/// the operator `$trait` (`$op`) on `&BInt` and `&BInt` with `$apply`
/// (a function of two `&BInt`), then on the other combinations of
/// `BInt` and anything that borrows one, and its assignment `$assign`
macro_rules! binary_operator {
    ($ty:ty, [$($prim:ident)*]; $trait:ident $method:ident $op:tt, $assign:ident $assign_method:ident, $apply:expr) => {
        impl<T> ::std::ops::$trait<T> for &$ty
        where
            T: ::std::borrow::Borrow<$ty>,
        {
            type Output = $ty;

            fn $method(self, other: T) -> $ty {
                ($apply)(self, other.borrow())
            }
        }

        impl<T> ::std::ops::$trait<T> for $ty
        where
            T: ::std::borrow::Borrow<$ty>,
        {
            type Output = $ty;

            fn $method(self, other: T) -> $ty {
                &self $op other
            }
        }

        impl<T> ::std::ops::$assign<T> for $ty
        where
            T: ::std::borrow::Borrow<$ty>,
        {
            fn $assign_method(&mut self, other: T) {
                *self = &*self $op other;
            }
        }

        primitive_operator!($ty; $trait $method $op, $assign $assign_method; $($prim)*);
    };
}

/// the shift `$trait` (`$op`) of `&BInt` or `BInt` by a number of bits
/// of each of the primitive integer types `$t`, and its assignment
macro_rules! shift_by_primitive {
    ($ty:ty; $trait:ident $method:ident $op:tt, $assign:ident $assign_method:ident, $apply:expr; $($t:ident)*) => {$(
        impl ::std::ops::$trait<$t> for &$ty {
            type Output = $ty;

            fn $method(self, bits: $t) -> $ty {
                ($apply)(self, $crate::utils::limbs::amount(bits))
            }
        }

        impl ::std::ops::$trait<$t> for $ty {
            type Output = $ty;

            fn $method(self, bits: $t) -> $ty {
                &self $op bits
            }
        }

        impl ::std::ops::$assign<$t> for $ty {
            fn $assign_method(&mut self, bits: $t) {
                *self = &*self $op bits;
            }
        }
    )*};
}

/// the shift `$trait` (`$op`) by a number of bits, a primitive integer or
/// anything that borrows a `BInt`, with `$apply` (a function of an
/// `&BInt` and the number of bits), and its assignment `$assign`
macro_rules! shift_operator {
    ($ty:ty, [$($prim:ident)*]; $trait:ident $method:ident $op:tt, $assign:ident $assign_method:ident, $apply:expr) => {
        impl<T> ::std::ops::$trait<T> for &$ty
        where
            T: ::std::borrow::Borrow<$ty>,
        {
            type Output = $ty;

            fn $method(self, bits: T) -> $ty {
                ($apply)(self, $crate::utils::limbs::amount(bits.borrow()))
            }
        }

        impl<T> ::std::ops::$trait<T> for $ty
        where
            T: ::std::borrow::Borrow<$ty>,
        {
            type Output = $ty;

            fn $method(self, bits: T) -> $ty {
                &self $op bits
            }
        }

        impl<T> ::std::ops::$assign<T> for $ty
        where
            T: ::std::borrow::Borrow<$ty>,
        {
            fn $assign_method(&mut self, bits: T) {
                *self = &*self $op bits;
            }
        }

        shift_by_primitive!($ty; $trait $method $op, $assign $assign_method, $apply; $($prim)*);
    };
}
