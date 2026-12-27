# Ticket: A buffer whose overlay costs past its points is stopped by the bound of Q-9

## What to build

The fuzz run of 2026-12-27 (run 52043374061 of `fuzz.yml`, started by hand) failed in the target
`render`. One input of 465 bytes ran past the limit of 10 s. Replayed with
`scripts/fuzz.sh --replay render`, it times out the same way. Without a limit it renders, in
194 s. So it is no endless loop, but one render past every bound.

The time goes into a class style's `GEOMTRANSFORM` `buffer`. The stack, symbolized with
`addr2line`, runs from `layer_transform::buffer` through `geometry::buffer_with_style` and geo's
`buffer_with_style` into i_overlay's `Overlay::build_graph_view`, and there into
`SplitSolver::tree_split` and `CrossSolver::cross`. These cut the segments of the offset curves
at their crossings.

`geometry::buffer` charges the budget of Q-9 before the buffer runs: the points of the round
joins and caps as added, and the ends of the offset segments as visited. That charge grows with
the points. The cuts of the overlay grow with the crossings of the segments, which may come to
their square, and the budget does not see them. Q-9 bounds the points a layer's
`GEOMTRANSFORM`s visit beyond reading each once (100,000,000), and says that no input exhausts
time without bound.

The session finds what makes this input cost so much, and bounds it. The buffer either stays
within the time the fuzz run allows, or is refused with the diagnostic of Q-9's bound before
i_overlay runs. The bound must not refuse a buffer of the msautotest suite that renders today.

## Acceptance criteria

- [ ] Given the input below, when `scripts/fuzz.sh --replay render <input>` replays it, then it
      passes within the limit of 10 s.
- [ ] Given a test at the seam of `crates/symbolize` with the shape and distance this input
      buffers, when the buffer runs, then it ends either with a result or with the diagnostic
      of Q-9's bound, within a time the test holds. The test fails before the change.
- [ ] Given the conformance harness, when it runs, then the share of passing cases stays as the
      fidelity check holds it (`scripts/check-fidelity.sh`).
- [ ] Given the bound found, when the hand-off is written, then it names what the bound counts
      and why that count follows the overlay's cost.

## The input

Base64 of the 465 bytes, SHA-256 below. Decode it with
`base64 -d > render-timeout.bin`.

```text
7562bc12f762715f655297ce249b9a66ba3cfedee062f9d411c060855fac66db
```

```text
eyJ0eXBlIjogIm4iLDpGZXsidHlwZSI6ICJGZWF0dXJlQ2/v7wEDAQEBAQF6AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEB
AQEBAQEBAQEBAQEBAQEAAXsidHlwZSI6ICJudHlwZSI6ICJGZWF0dXJlQ2/v7wEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEB
AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEB7b/v7+/v
7+9wQXgicGVvbZvUi42G3WJvbApICgoKCgpRCu/vIQ/vdHWRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGR
kZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGRkZGR
kXJlQ28/bGV7InR5cGUiOiAiRmVhdN31j1ltYm9sCptwm3BpeG1hcC3v7w/v7zxGRkZGRkZGRkZGIgEBAQEBAQEBAQEBAQEB
AQEBASw6RmV7InR5cGUiOgEBAQEBAQEBAQEBAQEBAQEB
```

## Read first

- Touches: `crates/symbolize/src/geometry.rs`, `crates/symbolize/src/layer_transform.rs`
- Q-9 of `docs/SPECIFICATION.md`, its *Drawing* bounds.
- `docs/adr/ARCH-third-party-failures-guarded.md` and `docs/adr/REN-i-overlay-shared-with-geo.md`;
  the guards `// Guard: i_overlay 4.5.2` in `geometry.rs`.
- The decoder of the target, `fuzz/fuzz_targets/render_input.rs`, to read the shape and the
  distance out of the input.

## Blocked by

- None (can start immediately)

## Mode

with the human. The bound may count something Q-9 does not name yet; where it does, its wording
is a change to the specification, which is the human's.
