# `blood-iso8583` — Agent & Contributor Guide

ISO 8583:1987 128-bit bitmap ASCII/BCD card-payment codec with default display masking (`caps: []`). (Verified on Blood `0.0.28`.)

## 1. Fast Orientation
```sh
blood map .                  # Package modules & public symbols
blood show blood_iso8583.Error  # Inspect typed error / core definitions
```

## 2. File Map
- `spec.blood / types.blood` — MTI, 128-field specification table (FIXED/LLVAR/LLLVAR), and typed frames
- `codec.blood` — Strict ASCII/BCD bitmap encoder and decoder
- `redact.blood` — Default PAN/Track/PIN display masking
- `codec_tests.blood / iso8583_tests.blood / bench_tests.blood` — Roundtrip, hostile-frame, fuzz, and benchmarks

## 3. Hard Invariants
- Strict `caps: []` and zero floats.
- Fail closed on truncated bitmaps, out-of-range LLVAR/LLLVAR lengths, or invalid BCD nibbles; never log raw PANs.
- Keep `bench_*` functions strictly in `bench_tests.blood` and `blood lint` at `0` findings.

## 4. Mandatory Verification Gate
```sh
blood check --all-errors && blood lint
blood test && blood test --release --engine native
blood test --release --guard=underflow && blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 90
```
