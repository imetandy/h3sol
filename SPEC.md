# H3-SOL Library Spec

## Scope

`h3-sol` is a tiny Rust library for validating H3 Cell indexes inside another
program. It is intended for Solana programs that want the H3 check inline,
without paying CPI overhead.

It proves only:

> The submitted `u64` is a valid H3 Cell index.

It does not prove:

- a server is physically located inside the cell
- RTT evidence is valid
- any oracle, network, or external service produced the claim
- a target identity is bound to the cell
- the submitted cell is geographically correct for a target

## Design Goals

1. Plain Rust library crate.
2. No Solana entrypoint and no CPI requirement.
3. No Anchor, Borsh, Serde, or H3 crate dependency.
4. No floating point, heap allocation, geography, or lat/lon conversion.
5. Deterministic validation from H3 bit layout only.
6. Small enough to inline into downstream Solana programs cheaply.

The main validation path uses packed digit masks for the used/unused H3 digit
checks. Hexagon cells do not require a per-digit loop; pentagon cells only scan
the ordered prefix needed for the deleted-subsequence rule.

## Public API

```rust
use h3_sol::{is_valid_cell, validate_cell, validate_cell_at_resolution};

let cell = 0x85283473fffffff;
assert!(is_valid_cell(cell));
assert!(validate_cell(cell).is_ok());
assert!(validate_cell_at_resolution(cell, 5).is_ok());
```

The crate also exposes helpers for reading H3 bit fields:

```rust
resolution(h)
mode(h)
base_cell(h)
digit(h, pos)
is_base_cell_pentagon(base)
is_valid_cell_at_resolution(h, expected_resolution)
```

## H3 Cell Validity Rules

The library validates only H3 Cell indexes, not directed edges, vertices, or
generic H3 indexes.

A valid H3 Cell must satisfy:

1. `h != 0`.
2. High reserved bit is `0`.
3. Mode bits are `0001`, meaning H3 Cell.
4. Cell-mode reserved bits are `000`.
5. Resolution is `0..15`.
6. Base cell is `0..121`.
7. Digits from position `1..resolution` are each `0..6`.
8. Digits after `resolution` are each `7`.
9. If the base cell is one of the 12 pentagon base cells, the first non-center
   digit in the pentagon branch must not be `1`.

Pentagon base cells:

```text
4, 14, 24, 38, 49, 58, 63, 72, 83, 97, 107, 117
```

## Non-Goals

- No deployed attestor program.
- No persistent receipts.
- No Merkle roots.
- No geolocation evidence verification.
- No lat/lon conversion.
- No H3 parent/child/neighbor operations.
- No compacted H3 sets.
- No signature verification.
