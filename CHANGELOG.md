# Changelog

## 0.2.4 — 2026-12-16

- RLT forward (levels 8/9) ported from current kanzi-go/cpp: 8-byte
  window main loop and `minRun` (5 for TPAQ, 4 for TPAQX). Encoding of
  the RLT stage ~4x faster on text (14.6 -> 3.5 ms per 4 MiB); decoder and
  stream format unchanged, output can differ slightly at level 8.
- LZX inverse: long overlapping short-period matches (distance < 16,
  length >= 32) are copied by doubling; up to ~10% faster on periodic
  data, neutral on text. Output is unchanged.
- Python 3.15 support: the PyO3 bindings move from 0.26 (CPython 3.14 at
  most) to 0.30, which builds against 3.15. Verified with a wheel built
  and round-tripped on CPython 3.15.0b4 and 3.13; classifiers, the CI
  matrix and the PyPI wheel interpreters now include 3.14 and 3.15.
- LZP inverse: overlapping matches (distance below match length) are
  copied by doubling the periodic run instead of byte by byte, as
  kanzi-cpp does for short distances. On highly repetitive data the LZP
  inverse alone ran 6-14x faster. Output is unchanged.
- TEXT decode (`text_codec.rs`): a dictionary word followed by a plain
  literal (space, punctuation) emits both in one pass. TEXT inverse on
  4 MiB of text, 12 interleaved A/B rounds: median of per-round minimums
  10.34 -> 10.14 ms (-1.9%), median of medians -5.7%, faster in 11 of 12
  rounds. Output is unchanged.
- CM predictor: `update()` reuses the table offsets computed by `get()`
  and adapts the counters without a branch on the bit. Level 7 decode of
  a 32 MiB noisy table: about 3.6 s to 3.3 s single-threaded. Compressed
  output is byte-identical.

## 0.2.3 — 2026-10-22

- Reuse the BWT inverse workspace per decode worker across blocks at
  levels 5–7. On Silesia with one worker, median decode time fell by
  7.7% / 2.6% / 2.3%; results with four workers were mixed.
- Reuse two transform buffers per encode worker at levels 3 and 4,
  avoiding full-block copies when a transform is skipped. Silesia median
  encode time fell by 5.4–5.6% at level 3 and 4.1–5.5% at level 4
  with one/four workers. Compressed output remains byte-identical.
- Add public-API round-trip tests across all levels, block boundaries,
  varied content and short streaming reads, plus opt-in Silesia benchmarks.
  See BENCHMARKS.md for the methodology and individual results.

## 0.2.2 — 2026-09-22

- PyPI packaging fix: LICENSE is now included in the sdist (it lives at
  the repo root while maturin builds the sdist from `crates/kanzi-py`;
  without it PyPI rejects the upload with "400 License-File ... does not
  exist"). License layout kept as in kanzi-go: single LICENSE file.

## 0.2.1 — 2026-09-22

- Huffman encoder: the `limit_code_lengths` slow path now renormalizes
  frequencies (scale 2048) and recomputes code lengths instead of falling
  back to flat 8-bit codes, matching kanzi-cpp; plus unit tests covering
  the fallback.
- Python distribution renamed to `kanzi` and published to PyPI
  (`pip install kanzi`); release wheels + sdist are built by
  `.github/workflows/publish.yml` via Trusted Publishing.

## 0.2.0 — 2026-09-16

Decode at levels 1–4, where kanzi-cpp used to be 1.7–3.4x faster, is now
within 2% of it either way; levels 5–8 moved from roughly even to a 3–29%
lead, and level 9 stayed 2% behind. Peak memory no longer scales with
input size.
Bitstream output is unchanged except at level 4, where a fixed opcode
constant makes it smaller. See [BENCHMARKS.md](BENCHMARKS.md) for the
full three-way table.

### Compression ratio

- **EXE transform: the CBNZ opcode constant was `0x03500000` instead of
  `0x35000000`**, so ARM64 branches were undercounted and the transform
  declined to apply where kanzi-cpp applies it. Level 4 on silesia.tar
  now compresses 0.74% better (61,162,513 → 60,710,689 bytes) and matches
  kanzi-cpp within four bytes at levels 4, 8 and 9.

### Memory

Peak commit used to grow with the file; it is now bounded by the block
size and the number of workers.

- Streaming decoder and encoder: blocks are read, processed and written
  one at a time through a shared ordered-emission engine, instead of
  loading the whole input and building the whole output in memory.
  Level 0 encode of silesia.tar: 791 → 89 MB, 433 → 173 ms.
- BWT inverse runs in place, dropping a second full-block buffer
  (−43 MB at level 5, −61 at 6, −85 at 7).
- A block's compressed bytes are freed after the entropy stage, and the
  entropy output after the first inverse transform.
- Decode recycles block buffers through a per-call pool with a byte
  budget rather than allocating each block fresh.

### Decode speed

- **ANS**: branchless renormalization and 16-bit symbol table entries,
  mirroring kanzi-cpp. Order-1 is now 24.0 ms against kanzi-cpp's 31.2 on
  a 9.7 MB payload, order-0 18.2 against 22.3.
- **ROLZ** and **TEXT**: literals, matches and dictionary words emitted
  in whole 16- and 8-byte pieces instead of exact-length copies.
- **LZX**: 16-byte wide literal copies.
- **Huffman**: the per-symbol shift guard is gone from the table lookup.
- **BWT**: BiPSIv2 inverse.
- `BitReader::read_array` moves 8 bytes at a time when unaligned.
- Block scheduling is work-stealing rather than a static split, worth
  35–40% on files whose blocks compress unevenly.
- The CLI writes output in 4 MiB chunks: a single large `WriteFile` is
  4–5x slower on Windows.

### Encode speed

- LZX `hash()`/`find_match()` use unchecked reads (3–6% at level 1).
- CM `get()`/`update()` bounds-check elimination (~17%).
- SRT forward loops (~4%).
- DivSufSort ported from kanzi-cpp and made the default suffix-array
  backend, so no C toolchain is needed.

### Packaging

- **Split into a Cargo workspace**: `kanzi` (pure Rust, no pyo3),
  `kanzi-cli`, `kanzi-py`. Plain `cargo build` and `cargo test` no longer
  need a Python interpreter; the extension module is built by maturin or
  explicitly with `cargo build -p kanzi-py`.
- New streaming API: `kanzi::compress_to` and `kanzi::decompress_to`
  take any `Read`/`Write`. `compress`/`decompress` are unchanged.
- Python binding takes input zero-copy and releases the GIL for the
  duration of the call: compress 2.3–2.8x faster, decompress −23 ms of
  fixed per-call cost.
- `KANZI_JOBS` sets the worker count for the CLI.

### Tests

- `ans.rs` had no tests; it now has a round-trip across both orders,
  sizes spanning the raw-copy cutoff and the odd tail, several chunk
  sizes and single-symbol chunks, plus a corruption sweep.
- New coverage for `bitio`'s array fast paths, the in-place BWT inverse,
  LZX round-trips with output slack, the EXE ARM64 detector, and
  wide-copy paths in TEXT and ROLZ.

### Compatibility

Bitstream v7, byte-compatible with kanzi-cpp 2.5.3 in both directions
(verified over edge inputs, 32- and 64-bit checksums, and silesia.tar at
every level). kanzi-go 2.5.1 writes v6 only and cannot exchange streams
with either; reading v6 is not supported yet.

## 0.1.0 — 2026-09-13

First release: full level 0–9 pipeline, bitstream v7, Python binding.
