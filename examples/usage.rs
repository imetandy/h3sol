use h3_sol::{is_valid_cell, validate_cell_at_resolution};

fn main() {
    let cell = 0x85283473fffffff;

    assert!(is_valid_cell(cell));
    assert!(validate_cell_at_resolution(cell, 5).is_ok());
    assert!(!is_valid_cell(0));
}
