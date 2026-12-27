# Ticket: Q-9 says what bounds the work of a third-party overlay its points do not charge

## What to build

A drafted change of the specification, for the maintainer to land or reject
([NUC-documents-are-fixed §2](../../adr/NUC-documents-are-fixed.md)).

Q-9 bounds the points a `GEOMTRANSFORM` adds and visits. The fuzz run 52043374061 of 2026-12-27
found an input that stayed within those bounds and still ran 194 s in the target `render`: geo's
buffer, through i_overlay, cut the offset curves of a ring of 241 points for seconds a call, and
the budget charges points, not those cuts (#242). The guard `vanishes` of #243 removed that input's
class, and measurements after it found the other shrinks of a ring fast. But the constraint "the
system shall never let one input exhaust memory or time without bound (Q-9)" rests, for the work
inside a third-party crate, on the 10 s limit of each fuzz input that Q-3's fuzzing sets, not on a
limit of Q-9 that a test feeds an input past.

The draft, for the maintainer to choose from or reword:

- **A. Name the gap.** After the *Drawing* paragraph of Q-9, add: "*Work a library does on the
  points it is given,* such as the cuts of geo's overlay, is not charged; the fuzz targets of Q-3
  hold it, an input that runs past their limit of 10 s on the weekly run's runner a defect." The
  constraint at the end of the specification then cites Q-3 beside Q-9.
- **B. Leave Q-9 as it reads.** The gap stays named in the hand-offs of #242 and #243 and in this
  ticket's deletion.

A charge of the overlay's own work is no option: i_overlay exposes no count of its cuts, and a
clock is banned on the output's path (Q-2).

## Acceptance criteria

- [ ] Given the maintainer's choice, when it is A, then `docs/SPECIFICATION.md` carries the
      sentence in the maintainer's wording, landed by the maintainer, and `nuc gate` passes.
- [ ] Given the maintainer's choice, when it is B, then this ticket is deleted with the choice
      named in the commit's message.

## Read first

- Touches: `docs/SPECIFICATION.md` (Q-9, and the constraints at its end), only by the maintainer
- The hand-offs of #242 and #243 (`gh pr view 242`, `gh pr view 243`), *Doubts*.
- [GEO-own-circle-for-buffer](../../adr/GEO-own-circle-for-buffer.md) and
  [ARCH-third-party-failures-guarded](../../adr/ARCH-third-party-failures-guarded.md).

## Blocked by

- None (can start immediately)

## Mode

with the human. The specification is the maintainer's; a session drafts and never lands it.
