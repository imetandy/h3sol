//! Implements only the H3 Cell validity checks needed
//! for cheap on-chain validation.

pub const H3_CELL_MODE: u8 = 1;
pub const MAX_H3_RESOLUTION: u8 = 15;
pub const MAX_BASE_CELL: u8 = 121;
const H3_CELL_TOP_BYTE: u64 = 0b0000_1000;
const DIGIT_MASK: u64 = (1u64 << 45) - 1;
const PENTAGON_BASE_CELLS_LOW: u64 = (1u64 << 4)
    | (1u64 << 14)
    | (1u64 << 24)
    | (1u64 << 38)
    | (1u64 << 49)
    | (1u64 << 58)
    | (1u64 << 63);
const PENTAGON_BASE_CELLS_HIGH: u64 = (1u64 << (72 - 64))
    | (1u64 << (83 - 64))
    | (1u64 << (97 - 64))
    | (1u64 << (107 - 64))
    | (1u64 << (117 - 64));
const UNUSED_DIGIT_MASKS: [u64; 16] = build_unused_digit_masks();
const GROUP_LOW_BIT_MASKS: [u64; 16] = build_group_low_bit_masks();

const fn low_mask(bits: u8) -> u64 {
    if bits == 0 {
        0
    } else {
        (1u64 << bits) - 1
    }
}

const fn group_low_bit_mask(groups: u8) -> u64 {
    let mut out = 0u64;
    let mut group = 0u8;
    while group < groups {
        out |= 1u64 << (3 * group);
        group += 1;
    }
    out
}

const fn build_unused_digit_masks() -> [u64; 16] {
    let mut out = [0u64; 16];
    let mut res = 0u8;
    while res <= MAX_H3_RESOLUTION {
        out[res as usize] = low_mask(3 * (MAX_H3_RESOLUTION - res));
        res += 1;
    }
    out
}

const fn build_group_low_bit_masks() -> [u64; 16] {
    let mut out = [0u64; 16];
    let mut res = 0u8;
    while res <= MAX_H3_RESOLUTION {
        out[res as usize] = group_low_bit_mask(res);
        res += 1;
    }
    out
}

/// H3 resolution encoded in bits 52..55.
#[inline(always)]
pub fn resolution(h: u64) -> u8 {
    ((h >> 52) & 0x0f) as u8
}

/// H3 mode encoded in bits 59..62.
#[inline(always)]
pub fn mode(h: u64) -> u8 {
    ((h >> 59) & 0x0f) as u8
}

/// H3 base cell encoded in bits 45..51.
#[inline(always)]
pub fn base_cell(h: u64) -> u8 {
    ((h >> 45) & 0x7f) as u8
}

/// H3 index digit at resolution position 1..=15.
#[inline(always)]
pub fn digit(h: u64, pos: u8) -> u8 {
    debug_assert!((1..=15).contains(&pos));
    let shift = 3u32 * (15u32 - pos as u32);
    ((h >> shift) & 0x07) as u8
}

/// Returns true if `h` is a valid H3 Cell index.
///
/// Validates:
/// - reserved high bit is 0
/// - mode is 1, meaning H3 Cell
/// - cell-mode reserved bits are 0
/// - resolution is 0..15
/// - base cell is 0..121
/// - used digits are 0..6
/// - unused digits are 7
/// - pentagon deleted subsequence is not used
#[inline(always)]
pub fn is_valid_cell(h: u64) -> bool {
    // Top 8 bits of a cell must be 0b0000_1000:
    // high reserved bit 0, mode 0001, mode-dependent reserved bits 000.
    if (h >> 56) != H3_CELL_TOP_BYTE {
        return false;
    }

    let res = resolution(h);
    let base = base_cell(h);
    if base > MAX_BASE_CELL {
        return false;
    }

    let digits = h & DIGIT_MASK;
    let unused_mask = UNUSED_DIGIT_MASKS[res as usize];
    if (digits & unused_mask) != unused_mask {
        return false;
    }

    let used_digits = digits >> (3 * (MAX_H3_RESOLUTION - res));
    if has_used_digit_seven(used_digits, res) {
        return false;
    }

    if is_base_cell_pentagon(base) {
        validate_pentagon_deleted_subsequence(h, res)
    } else {
        true
    }
}

#[inline(always)]
fn has_used_digit_seven(used_digits: u64, res: u8) -> bool {
    ((used_digits & (used_digits >> 1) & (used_digits >> 2)) & GROUP_LOW_BIT_MASKS[res as usize])
        != 0
}

#[inline(always)]
fn validate_pentagon_deleted_subsequence(h: u64, res: u8) -> bool {
    let mut pos = 1u8;
    while pos <= res {
        let d = digit(h, pos);
        if d == 0 {
            pos += 1;
            continue;
        }
        return d != 1;
    }
    true
}

/// H3 has 12 pentagon base cells.
#[inline(always)]
pub fn is_base_cell_pentagon(base: u8) -> bool {
    if base < 64 {
        ((PENTAGON_BASE_CELLS_LOW >> base) & 1) != 0
    } else if base <= MAX_BASE_CELL {
        ((PENTAGON_BASE_CELLS_HIGH >> (base - 64)) & 1) != 0
    } else {
        false
    }
}

#[cfg(test)]
pub(crate) fn test_only_construct_cell(res: u8, base: u8, digits: &[u8]) -> u64 {
    assert!(res <= MAX_H3_RESOLUTION);
    assert!(base <= MAX_BASE_CELL);
    assert_eq!(digits.len(), res as usize);

    let mut h = 0u64;
    h |= (H3_CELL_MODE as u64) << 59;
    h |= (res as u64) << 52;
    h |= (base as u64) << 45;

    for pos in 1..=MAX_H3_RESOLUTION {
        let d = if pos <= res {
            digits[(pos - 1) as usize]
        } else {
            7
        };
        let shift = 3u32 * (15u32 - pos as u32);
        h |= (d as u64) << shift;
    }

    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference_construct_cell(res: u8, base: u8, digits: &[u8]) -> u64 {
        let mut h = 0u64;
        h |= (H3_CELL_MODE as u64) << 59;
        h |= (res as u64) << 52;
        h |= (base as u64) << 45;

        for pos in 1..=MAX_H3_RESOLUTION {
            let d = if pos <= res {
                digits[(pos - 1) as usize]
            } else {
                7
            };
            let shift = 3u32 * (15u32 - pos as u32);
            h |= (d as u64) << shift;
        }

        h
    }

    fn reference_digit(h: u64, pos: u8) -> u8 {
        let shift = 3u32 * (15u32 - pos as u32);
        ((h >> shift) & 0x07) as u8
    }

    fn reference_is_pentagon_base_cell(base: u8) -> bool {
        matches!(
            base,
            4 | 14 | 24 | 38 | 49 | 58 | 63 | 72 | 83 | 97 | 107 | 117
        )
    }

    fn reference_is_valid_cell(h: u64) -> bool {
        if ((h >> 63) & 1) != 0 {
            return false;
        }
        if ((h >> 59) & 0x0f) != H3_CELL_MODE as u64 {
            return false;
        }
        if ((h >> 56) & 0x07) != 0 {
            return false;
        }

        let res = ((h >> 52) & 0x0f) as u8;
        let base = ((h >> 45) & 0x7f) as u8;
        if base > MAX_BASE_CELL {
            return false;
        }

        let mut still_in_pentagon_deleted_subsequence = reference_is_pentagon_base_cell(base);
        for pos in 1..=MAX_H3_RESOLUTION {
            let d = reference_digit(h, pos);
            if pos <= res {
                if d > 6 {
                    return false;
                }
                if still_in_pentagon_deleted_subsequence {
                    if d == 1 {
                        return false;
                    }
                    if d != 0 {
                        still_in_pentagon_deleted_subsequence = false;
                    }
                }
            } else if d != 7 {
                return false;
            }
        }

        true
    }

    #[test]
    fn accepts_known_h3_examples() {
        assert!(is_valid_cell(0x85283473fffffff));
        assert!(is_valid_cell(0x839253fffffffff));
    }

    #[test]
    fn accepts_constructed_cells() {
        let full_digits = [0, 1, 2, 3, 4, 5, 6, 0, 1, 2, 3, 4, 5, 6, 0];
        for res in 0..=MAX_H3_RESOLUTION {
            assert!(is_valid_cell(test_only_construct_cell(
                res,
                20,
                &full_digits[..res as usize]
            )));
        }
    }

    #[test]
    fn rejects_null_mode_and_reserved_bits() {
        let valid = test_only_construct_cell(1, 20, &[0]);
        assert!(!is_valid_cell(0));
        assert!(!is_valid_cell(valid | (1u64 << 63)));
        assert!(!is_valid_cell(valid | (1u64 << 56)));

        let directed_edge_mode = (valid & !(0x0fu64 << 59)) | (2u64 << 59);
        assert!(!is_valid_cell(directed_edge_mode));
    }

    #[test]
    fn rejects_invalid_base_cell() {
        let invalid_base = test_only_construct_cell(0, 121, &[]) + (1u64 << 45);
        assert_eq!(base_cell(invalid_base), 122);
        assert!(!is_valid_cell(invalid_base));
    }

    #[test]
    fn rejects_used_digit_seven() {
        let invalid = test_only_construct_cell(1, 20, &[7]);
        assert!(!is_valid_cell(invalid));
    }

    #[test]
    fn rejects_unused_digit_not_seven() {
        let mut invalid = test_only_construct_cell(1, 20, &[0]);
        let shift = 3u32 * (15u32 - 2u32);
        invalid &= !(0x07u64 << shift);
        assert_eq!(digit(invalid, 2), 0);
        assert!(!is_valid_cell(invalid));
    }

    #[test]
    fn rejects_pentagon_deleted_subsequence() {
        assert!(!is_valid_cell(test_only_construct_cell(1, 4, &[1])));
        assert!(!is_valid_cell(test_only_construct_cell(2, 4, &[0, 1])));
    }

    #[test]
    fn accepts_pentagon_center_child_chains() {
        let centers = [0; MAX_H3_RESOLUTION as usize];
        for res in 0..=MAX_H3_RESOLUTION {
            assert!(is_valid_cell(test_only_construct_cell(
                res,
                4,
                &centers[..res as usize]
            )));
        }

        assert!(is_valid_cell(test_only_construct_cell(2, 4, &[0, 2])));
    }

    #[test]
    fn pentagon_base_cell_helper_is_total_for_u8_inputs() {
        assert!(is_base_cell_pentagon(4));
        assert!(is_base_cell_pentagon(117));
        assert!(!is_base_cell_pentagon(20));
        assert!(!is_base_cell_pentagon(122));
        assert!(!is_base_cell_pentagon(u8::MAX));
    }

    #[test]
    fn optimized_validator_matches_reference_for_adversarial_samples() {
        let mut samples = [
            0,
            u64::MAX,
            0x85283473fffffff,
            0x839253fffffffff,
            test_only_construct_cell(0, 0, &[]),
            test_only_construct_cell(15, 121, &[6; 15]),
            test_only_construct_cell(15, 117, &[0; 15]),
            test_only_construct_cell(1, 4, &[1]),
            test_only_construct_cell(2, 4, &[0, 1]),
        ]
        .to_vec();

        let valid = test_only_construct_cell(5, 20, &[0, 1, 2, 3, 4]);
        samples.extend([
            valid | (1u64 << 63),
            valid | (1u64 << 56),
            (valid & !(0x0fu64 << 59)) | (2u64 << 59),
            (valid & !(0x7fu64 << 45)) | (122u64 << 45),
            test_only_construct_cell(1, 20, &[7]),
        ]);

        for sample in samples {
            assert_eq!(
                is_valid_cell(sample),
                reference_is_valid_cell(sample),
                "{sample:#x}"
            );
        }
    }

    #[test]
    fn optimized_validator_matches_reference_for_low_resolution_digit_space() {
        let mut digits = [0u8; 2];
        for base in 0..=127 {
            let cell = reference_construct_cell(0, base, &[]);
            assert_eq!(
                is_valid_cell(cell),
                reference_is_valid_cell(cell),
                "{cell:#x}"
            );

            for d1 in 0..=7 {
                digits[0] = d1;
                let cell = reference_construct_cell(1, base, &digits[..1]);
                assert_eq!(
                    is_valid_cell(cell),
                    reference_is_valid_cell(cell),
                    "{cell:#x}"
                );

                for d2 in 0..=7 {
                    digits[1] = d2;
                    let cell = reference_construct_cell(2, base, &digits);
                    assert_eq!(
                        is_valid_cell(cell),
                        reference_is_valid_cell(cell),
                        "{cell:#x}"
                    );
                }
            }
        }
    }

    #[test]
    fn optimized_validator_matches_reference_for_random_u64s() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        for _ in 0..50_000 {
            state ^= state << 7;
            state ^= state >> 9;
            state = state.wrapping_mul(0xbf58_476d_1ce4_e5b9);
            assert_eq!(
                is_valid_cell(state),
                reference_is_valid_cell(state),
                "{state:#x}"
            );
        }
    }
}
