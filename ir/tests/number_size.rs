use ir::number::UInt;

#[test]
fn a_number_takes_16_bytes() {
    assert_eq!(std::mem::size_of::<UInt>(), 16);
}
