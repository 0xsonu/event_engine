## Overview

This project implements a file-based event storage system in Rust, focusing on efficient binary encoding, sequential I/O, and indexing strategies. As part of the design exploration, two storage approaches were implemented and benchmarked:

* Uncompressed binary storage
* Gzip-compressed storage

The goal was to evaluate performance characteristics and tradeoffs across CPU usage, latency, and storage efficiency, with an eye toward scaling to tens of millions of events.

---

## Event Format

Each event is stored as a fixed-size binary record:

* `timestamp` (u64)
* `event_id` (u32)
* `payload` (128 bytes)

Total size: 140 bytes per event

Serialization and deserialization are implemented manually to ensure predictable layout and zero overhead.

---

## Benchmark Setup

* Total events: 10,000
* Execution mode: `--release`
* Metrics observed: total runtime, CPU usage

---

## Performance Results

### Compressed (Gzip)

```
cargo r --release  0.10s user 0.03s system 10% cpu 1.198 total
cargo r --release  0.09s user 0.02s system 28% cpu 0.421 total
cargo r --release  0.10s user 0.03s system 12% cpu 1.001 total
cargo r --release  0.10s user 0.03s system 8% cpu 1.575 total
cargo r --release  0.10s user 0.03s system 32% cpu 0.386 total
```

### Uncompressed

```
cargo r --release  0.05s user 0.06s system 17% cpu 0.636 total
cargo r --release  0.05s user 0.06s system 30% cpu 0.360 total
cargo r --release  0.05s user 0.05s system 28% cpu 0.369 total
cargo r --release  0.05s user 0.05s system 27% cpu 0.369 total
cargo r --release  0.05s user 0.06s system 30% cpu 0.371 total
```

---

## Key Observations

### Uncompressed Storage

* Lower and more stable latency
* Minimal CPU overhead
* Supports direct offset-based random access
* Higher disk usage

### Compressed Storage

* Reduced disk footprint
* Higher and more variable latency
* Additional CPU overhead due to compression/decompression
* No direct random access (requires full or partial scan)

---

## Tradeoff Summary

| Aspect        | Uncompressed    | Compressed (Gzip) |
| ------------- | --------------- | ----------------- |
| Latency       | Low, consistent | Higher, variable  |
| CPU Usage     | Lower           | Higher            |
| Storage       | Larger          | Smaller           |
| Random Access | Supported       | Not supported     |
| Scalability   | Query-efficient | Scan-heavy        |

---

## Scaling Considerations

At larger scale (e.g., 16M events):

* Uncompressed storage enables efficient indexing and fast queries using byte offsets.
* Fully compressed storage significantly reduces disk usage but introduces linear scan overhead for reads, making it unsuitable for low-latency query workloads.

---

## Conclusion

The evaluation highlights a fundamental tradeoff between storage efficiency and query performance. While compression reduces disk usage, it limits access patterns and increases CPU cost. For systems requiring fast lookups and predictable latency, uncompressed or partially compressed (block-based) designs are more suitable.

Future iterations will explore block-level compression to balance storage efficiency with query performance.
