#![cfg_attr(not(test), no_std)]
//! H3-SOL
//!
//! A tiny dependency-free Rust library for checking whether a `u64` is a valid
//! H3 Cell index.

pub mod h3;

pub use h3::{
    base_cell, digit, is_base_cell_pentagon, is_valid_cell, mode, resolution, H3_CELL_MODE,
    MAX_BASE_CELL, MAX_H3_RESOLUTION,
};

/// Errors returned by the convenience validation helpers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum H3ValidationError {
    InvalidCell,
    ResolutionOutOfRange,
    ResolutionMismatch,
}

pub type Result<T> = core::result::Result<T, H3ValidationError>;

/// Returns `Ok(())` if `cell` is a valid H3 Cell index.
#[inline(always)]
pub fn validate_cell(cell: u64) -> Result<()> {
    if is_valid_cell(cell) {
        Ok(())
    } else {
        Err(H3ValidationError::InvalidCell)
    }
}

/// Returns `Ok(())` if `cell` is valid and has `expected_resolution`.
#[inline(always)]
pub fn validate_cell_at_resolution(cell: u64, expected_resolution: u8) -> Result<()> {
    if expected_resolution > MAX_H3_RESOLUTION {
        return Err(H3ValidationError::ResolutionOutOfRange);
    }
    let actual_resolution = resolution(cell);
    if !is_valid_cell(cell) {
        return Err(H3ValidationError::InvalidCell);
    }
    if actual_resolution != expected_resolution {
        return Err(H3ValidationError::ResolutionMismatch);
    }

    Ok(())
}

/// Returns true if `cell` is valid and has `expected_resolution`.
#[inline(always)]
pub fn is_valid_cell_at_resolution(cell: u64, expected_resolution: u8) -> bool {
    expected_resolution <= MAX_H3_RESOLUTION
        && resolution(cell) == expected_resolution
        && is_valid_cell(cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_cell_accepts_valid_cell() {
        let cell = h3::test_only_construct_cell(5, 20, &[0, 1, 2, 3, 4]);
        assert_eq!(validate_cell(cell), Ok(()));
    }

    #[test]
    fn validate_cell_rejects_invalid_cell() {
        assert_eq!(validate_cell(0), Err(H3ValidationError::InvalidCell));
    }

    #[test]
    fn validate_cell_at_resolution_accepts_matching_resolution() {
        let cell = h3::test_only_construct_cell(6, 20, &[0, 1, 2, 3, 4, 5]);
        assert_eq!(validate_cell_at_resolution(cell, 6), Ok(()));
        assert!(is_valid_cell_at_resolution(cell, 6));
    }

    #[test]
    fn validate_cell_at_resolution_rejects_mismatch() {
        let cell = h3::test_only_construct_cell(6, 20, &[0, 1, 2, 3, 4, 5]);
        assert_eq!(
            validate_cell_at_resolution(cell, 5),
            Err(H3ValidationError::ResolutionMismatch)
        );
        assert!(!is_valid_cell_at_resolution(cell, 5));
    }

    #[test]
    fn validate_cell_at_resolution_rejects_out_of_range_resolution() {
        let cell = h3::test_only_construct_cell(6, 20, &[0, 1, 2, 3, 4, 5]);
        assert_eq!(
            validate_cell_at_resolution(cell, 16),
            Err(H3ValidationError::ResolutionOutOfRange)
        );
        assert!(!is_valid_cell_at_resolution(cell, 16));
    }
}
