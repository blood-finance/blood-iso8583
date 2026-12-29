#!/usr/bin/env python3
"""Idiomatic Python stdlib baseline matching blood_iso8583.bench_decode_0100_ascii."""

import statistics
import time

WIRE = b"01007220040008C080001641111122223311110000000000000049951230031500123456051636503123456TERM0001MERCHANT0000001036"
SPECS = {
    2: ("llvar", 19, True),
    3: ("fixed", 6, True),
    4: ("fixed", 12, True),
    7: ("fixed", 10, True),
    11: ("fixed", 6, True),
    22: ("fixed", 3, True),
    37: ("fixed", 12, False),
    41: ("fixed", 8, False),
    42: ("fixed", 15, False),
    49: ("fixed", 3, True),
}


def decode_0100_ascii(wire: bytes) -> dict:
    assert len(wire) >= 20 and wire[0:1] == b"0"
    bitmap = int(wire[4:20], 16)
    pos = 20
    fields = {}
    for de in range(2, 65):
        if (bitmap & (1 << (64 - de))) == 0:
            continue
        kind, lim, numeric = SPECS[de]
        if kind == "llvar":
            n = int(wire[pos : pos + 2])
            pos += 2
            assert n <= lim
        else:
            n = lim
        val = wire[pos : pos + n].decode("ascii")
        if numeric:
            assert val.isdigit()
        fields[de] = val
        pos += n
    assert pos == len(wire)
    return fields


if __name__ == "__main__":
    assert len(decode_0100_ascii(WIRE)) == 10
    for _ in range(1000):
        decode_0100_ascii(WIRE)
    vals = []
    iters = 10_000
    for _ in range(15):
        t0 = time.perf_counter_ns()
        for _ in range(iters):
            decode_0100_ascii(WIRE)
        vals.append((time.perf_counter_ns() - t0) / iters)
    print(f"python_decode_0100_ascii: median={statistics.median(vals):.1f} ns/iter")
