# Contributing to `blood-iso8583`

`blood-iso8583` is a zero-capability (`caps: []`) ISO 8583:1987 card-network codec with monotonic PCI-safe display masking.

## Non-Negotiable Invariants

- **`caps: []` stays empty:** Pure wire codec with zero `.Net`, `.Fs`, `.Clock`, or `.Process` authority.
- **Monotonic PCI sensitivity:** Custom specs and field updates may tighten `Sensitivity` but must never downgrade a sensitive field (PAN, Track 1/2/3, PIN, CVV, EMV/DE55, unlisted fields) to `Public`.
- **Fail-closed decoding & atomic encoding:** Never trap on arbitrary/truncated wire bytes, odd BCD nibbles, or malformed bitmaps; never leave partial frames in caller output buffers on `encode_into` errors.

## Local Verification

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --seeds 0:50 --release --engine native
blood test --release --guard=underflow
blood test --release --ubsan
blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 85
```

Contributions are dual-licensed under **`MIT OR Apache-2.0`**.
