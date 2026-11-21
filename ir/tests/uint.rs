use ir::builtin::{ParseUIntError, UInt, Unsigned};

#[test]
fn a_string_is_parsed_into_the_smallest_type() {
    assert_eq!("42".parse(), Ok(UInt::U8(42)));
    assert_eq!("300".parse(), Ok(UInt::U16(300)));
    assert_eq!(UInt::from_str_radix("ff", 16), Ok(UInt::U8(255)));
    assert_eq!(
        UInt::from_str_radix("100000000", 16),
        Ok(UInt::U64(1 << 32))
    );
    assert_eq!(
        "340282366920938463463374607431768211455".parse(),
        Ok(UInt::from(u128::MAX))
    );
}

#[test]
fn a_number_goes_to_the_next_type_when_a_digit_does_not_fit() {
    assert_eq!("255".parse(), Ok(UInt::U8(255)));
    assert_eq!("256".parse(), Ok(UInt::U16(256)));
    assert_eq!("65535".parse(), Ok(UInt::U16(65535)));
    assert_eq!("65536".parse(), Ok(UInt::U32(65536)));
    assert_eq!("4294967296".parse(), Ok(UInt::U64(4294967296)));
    assert_eq!("18446744073709551616".parse(), Ok(UInt::from(1u128 << 64)));
    // leading zeros do not change the type
    assert_eq!("0000042".parse(), Ok(UInt::U8(42)));
    // every base
    assert_eq!(UInt::from_str_radix("zz", 36), Ok(UInt::U16(1295)));
    assert_eq!(UInt::from_str_radix("101", 2), Ok(UInt::U8(5)));
}

#[test]
fn a_bad_string_is_an_error() {
    assert_eq!("".parse::<UInt>(), Err(ParseUIntError::Empty));
    assert_eq!("12a".parse::<UInt>(), Err(ParseUIntError::InvalidDigit));
    assert_eq!(
        "340282366920938463463374607431768211456".parse::<UInt>(),
        Err(ParseUIntError::TooLarge)
    );
}

#[test]
fn from_a_type_goes_to_the_smallest_one() {
    assert_eq!(UInt::from(7u128), UInt::U8(7));
    assert_eq!(UInt::from(300u64), UInt::U16(300));
    assert_eq!(UInt::from(70_000u32), UInt::U32(70_000));
    assert_eq!(UInt::from(1u64 << 40), UInt::U64(1 << 40));
    assert_eq!(UInt::from(1u128 << 100), UInt::from(1u128 << 100));
}

#[test]
fn a_number_has_the_type_it_is_stored_in() {
    use ir::builtin::Unsigned;
    assert_eq!(UInt::from(7u8).ty(), Unsigned::U8);
    assert_eq!(UInt::from(300u16).ty(), Unsigned::U16);
    assert_eq!(UInt::from(1u64 << 40).ty(), Unsigned::U64);
    assert_eq!(UInt::from(u128::MAX).ty(), Unsigned::U128);
}
#[test]
fn a_number_takes_16_bytes() {
    assert_eq!(std::mem::size_of::<UInt>(), 16);
}

#[test]
fn a_number_given_another_type_when_it_fits() {
    let forty_two = UInt::from(42u8);
    // larger, and smaller back
    assert_eq!(forty_two.upcast(Unsigned::U16), Some(UInt::U16(42)));
    assert_eq!(
        forty_two.upcast(Unsigned::U128),
        Some(UInt::U128(Box::new(42)))
    );
    assert_eq!(forty_two.upcast(Unsigned::Usize), Some(UInt::Usize(42)));
    assert_eq!(UInt::U16(42).upcast(Unsigned::U8), Some(UInt::U8(42)));
    // the type is part of the value
    assert_ne!(UInt::U8(42), UInt::U16(42));
    assert_eq!(UInt::U16(42).get(), 42);
    assert_eq!(UInt::Usize(42).ty(), Unsigned::Usize);
}

#[test]
fn a_number_that_does_not_fit_has_no_other_type() {
    assert_eq!(UInt::from(256u16).upcast(Unsigned::U8), None);
    assert_eq!(UInt::from(u128::MAX).upcast(Unsigned::U64), None);
    assert_eq!(
        UInt::from(u128::MAX).upcast(Unsigned::U128),
        Some(UInt::from(u128::MAX))
    );
}

#[test]
fn the_largest_value_of_each_type() {
    assert_eq!(Unsigned::U8.max(), 255);
    assert_eq!(Unsigned::U16.max(), 65_535);
    assert_eq!(Unsigned::U32.max(), 4_294_967_295);
    assert_eq!(Unsigned::U64.max(), u128::from(u64::MAX));
    assert_eq!(Unsigned::U128.max(), u128::MAX);
    assert_eq!(Unsigned::Usize.max(), usize::MAX as u128);
}
