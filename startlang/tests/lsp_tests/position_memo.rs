use startlang::lsp::position_memo::PositionMemo;
use tower_lsp::lsp_types::Position;

#[test]
fn position_memo() {
    // line at offset: 7, 12, 13, 24
    let mut memo = PositionMemo::new("123456\n12345\n\n123456789\n123".to_string());
    assert_eq!(
        memo.position(0),
        Position {
            line: 0,
            character: 0
        }
    );
    assert_eq!(
        memo.position(1),
        Position {
            line: 0,
            character: 1
        }
    );
    assert_eq!(
        memo.position(2),
        Position {
            line: 0,
            character: 2
        }
    );
    assert_eq!(
        memo.position(7),
        Position {
            line: 1,
            character: 0
        }
    );
    assert_eq!(
        memo.position(9),
        Position {
            line: 1,
            character: 2
        }
    );
    assert_eq!(
        memo.position(22),
        Position {
            line: 3,
            character: 8
        }
    );
    assert_eq!(
        memo.position(12),
        Position {
            line: 1,
            character: 5
        }
    );
    assert_eq!(
        memo.position(13),
        Position {
            line: 2,
            character: 0
        }
    );
    assert_eq!(
        memo.position(26),
        Position {
            line: 4,
            character: 2
        }
    );
}
