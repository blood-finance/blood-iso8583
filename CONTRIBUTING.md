# Contributing to `blood-iso8583`

`blood-iso8583` is a zero-capability (`caps: []`) ISO 8583:1987 card-network codec with display masking by default under `Spec.iso_1987_default()`.

## Non-Negotiable Invariants

- **`caps: []` stays empty:** Pure wire codec with zero `.Net`, `.Fs`, `.Clock`, or `.Process` capabilities.
- **Sensitivity preservation:** Under `Spec.iso_1987_default()`, PAN, Track 1/2/3, PIN block, CVV2/DE48, EMV/DE55, DE102, and unlisted fields are masked by default, and once recorded on a `Message` field, `set_field` / `format_redacted_with_spec` preserve the strictest sensitivity (callers passing custom `Spec.with_override` specs are responsible for initial sensitivity classification on newly decoded fields).
- **Fail-closed decoding & atomic encoding:** Never trap on arbitrary/truncated wire bytes, odd BCD nibbles, or malformed bitmaps; never leave partial frames in caller output buffers on `encode_into` errors.

## Local Verification

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --seeds 0:50 --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 85
```

Contributions are dual-licensed under **`MIT OR Apache-2.0`**.
