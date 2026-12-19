# Conventions — Forager

> How this project writes code and tests **where no check decides it**: the judgement calls. What
> a module may know, what a test asserts and never does, the shape of an error, how a thing is
> named when the glossary has no word for it. Whoever settles a convention updates this file
> inline, an agent included, in the same change as the review or code that settled it. The
> reviewer always has it ([NUC-documents-are-fixed §6](adr/NUC-documents-are-fixed.md)).

An entry says in a sentence or two what is done and why; the why tells a convention from a habit.
A convention a check can decide is the check, not an entry. One that constrains future choices is
an ADR. What the golden path already shows needs none. Few entries that hold beat many that are
skimmed. The design revision drops what prevented nothing
([`AGENTS.md` §5](../AGENTS.md#5-quality-bar--definition-of-done)).

- **A check's cases are a table** — a new or changed check writes its cases into a table under
  `scripts/fixtures/` before its code, and its self-test reads the table, so a port of the
  checks is held to the same cases. A case expects a key, a rule identifier and a reason word that
  the message ends in, such as `[docs/adr-index:twice]`, and the data of the finding, never its
  wording, so that rewording a message breaks no port.
- **Diagnostic codes are kebab-case and stable** — tests and tools match on `code`, never on the
  message, so messages can be reworded freely and a code once used keeps its meaning.
- **A test that expects a refusal asserts its reason** — the diagnostic's code in a Rust test,
  the refusal's text in a script, because any other failure, a missing tool or a broken fixture,
  would otherwise pass for the refusal.
- **A `Verifies:` marker claims every *shall* of its criterion** — a test cites a goal, a quality
  goal, or an ADR only when it decides all the criterion asks for, or a clause of the ADR's
  *Decision*, never because a test beside it does; a test that decides a part cites nothing and
  the criterion stays pending, unless the criterion asks for a test per item itself, as Q-3,
  Q-8, and Q-9 do, and, by the maintainer's ruling of 2026-11-08, G-13 per category and G-10 per
  case: a marker such as `Verifies: G-13, for the category text` decides only the item it names.
  The traceability check counts a marker as met and cannot tell how much its test decides.
- **Behaviour ported from MapServer or PROJ is read in their source, and its branches are
  tested** — a rule that follows their code names the function it follows, read at the pinned
  release, never as a ticket or memory describes it, and each branch of that function the port
  takes over has a test of its own: the msautotest corpus passing says nothing of a branch no
  file of it takes, which is where such a port goes silently wrong. A spec or ticket that says
  what MapServer does names the function and lines it read at the pin, or asks instead of
  stating; and a port in the engine first reads the parameter's page under `docs/semantics/`,
  which says what part of the C the frontend has already carried into the IR, so that no part is
  ported twice. A comment, a doc, or a rule drawn from a measurement does the same: it names the
  function it read, and claims no more than the cases measured, as ff9641de, e0ed507f, and
  9a2b860c did not.
- **A reader of untrusted bytes allocates nothing from a count or a size the bytes state before
  checking it against the bytes present** — a header's record count, a part count, a length field:
  each is compared with what the input holds, in checked arithmetic, before anything is reserved for
  it, so that memory follows the input's size and Q-9's limit on it means something. Its test states
  counts past the bytes present and bounds the peak allocation under a counting allocator, as the
  shapefile adapter's tests do; the same test, run against a crate's reader, shows whether that
  reader keeps to it
  ([API-shapefile-reader-from-mapserver](adr/API-shapefile-reader-from-mapserver.md)).
- **A change that gives a target of Q-3 a new reader or a new path brings the fuzz seed that
  reaches it** — a decoder, a parser, or a path of the renderer is fuzzed from the change that
  adds it, not from a ticket after it, because a fuzz target reaches only what its harness builds
  and its seeds lead to: the pixmap decoder of 1eec7a6 panicked in the png crate on a ragged
  `PLTE` until its target came in a later ticket, and the render target drew no pixmap through
  two changes that added resampling and tiled fills, until c39b845. For the nodes of the transform
  tree, the kinds of symbol, and the transforms of a class's and a label's style,
  [`scripts/check-fuzz-variants.sh`](../scripts/check-fuzz-variants.sh) decides that the render
  target names each variant, or that the check's allow-list names it with its reason. That each
  seed of the render target still builds the path it was made for, after a change to how the
  target decodes its bytes, [`fuzz/tests/render_seeds.rs`](../fuzz/tests/render_seeds.rs) decides,
  and a new seed names its path there. That test covers the render target only: a change to how
  another target decodes structured bytes, as the expression target reads its trees, runs each of
  that target's seeds again against the path it was made for, and re-derives a seed that lost it,
  as three seeds of the render target lost theirs unnoticed until ticket 01 of revision-2026-11-16
  probed them.
- **A fix of a fuzz finding is cut from the cause its decoded input shows** — the ticket names the
  cause, read from what the input decodes to and from the code that fails. Its first criterion
  fails on the code before the fix. Its tests hold an ordinary input beside the failing one,
  which draws as before the fix. In revision-2026-11-16, review caught four first attempts:
  - ticket 17's first draft had a first criterion that passed on the code before it (5f943956);
  - ticket 18's first draft framed the panic by the distance, so a tiny shape buffered by its own
    size still panicked (aa34dc9f);
  - ticket 19's first floor, of the shape's size alone, missed lines far from the origin;
  - ticket 21's first fix, 8feb9c16, left ordinary lines on large images undrawn.
- **A reader that skips what it cannot read fails closed** — a condition it cannot read becomes
  one that never matches, never one that is absent, a value it cannot carry over leaves what it
  belongs to undrawn, never at the default an absent value takes, and what it skips is still held
  to the limits of Q-9; a lenient path is a second way in, and what it leaves out must not widen
  what a map draws or what an input may cost.
- **What a render comes to hold per label or per feature is measured where it starts to** — the
  change that makes a cached label or a feature hold something more, a style, a marker, a bound,
  adds the case that holds it to the memory test of Q-9, such as
  `crates/engine/tests/label_memory.rs`, because that test measures only the maps it builds and
  says nothing of a field none of them sets.
- **A count held to a bound of Q-9 stops at the bound** — a load or a render charges nothing more
  to a count once it has passed its bound, because a sum of `usize` wraps on `wasm32` and lets
  through what it bounds: the defaults of `VALIDATION` did so until 94610e9.
- **A bound of Q-9 reports once** — the first excess is the one diagnostic, because a check made
  per item repeats its error for each: the defaults of `VALIDATION` did so until 94610e9.
- **A script that points git at a repository runs git without git's repository variables** — a
  test, a self-test, or a script under `scripts/` that drives git on a repository it names, a
  fixture or a checkout, removes what `git rev-parse --local-env-vars` names from git's
  environment, because a caller that set `GIT_DIR`, such as a hook in a linked worktree, otherwise
  turns every such command on the real repository. `scripts/test-fixture-git-env.sh` checks the
  scripts under `scripts/`; a Rust test that drives git, such as `git_in` of
  `crates/style-ir/tests/schema.rs`, is held by this entry alone.
- **A ticket's pull request carries what its criteria ask for and nothing else** — a change of
  another behaviour met on the way, such as a renderer's blending found under a ticket for
  opacity, leaves for a ticket or a proposed ADR of its own and its own pull request, because
  folded into the ticket it is reviewed as the ticket's means and not as the decision it is.
- **A reference image of Forager's own is re-blessed only in the change that moved it, which says
  how far** — the commit that rewrites images with `FORAGER_BLESS` names the behaviour that moved
  them, the largest move per channel, and the conformance outcome of the same change, because an
  image blessed from the renderer under test holds nothing of that change and only the
  conformance suite still judges it.
- **A test holds a value it states, never one the code under test computes** — the expected value
  is a literal, read from MapServer's source or a reference, not the engine's own constant or
  function, and a relation between two outputs of the same code, one doubled at twice the
  resolution, one ordered before another, comes beside a pinned value and never in place of it,
  because a wrong implementation that both sides share passes the relation and the self-derived
  value alike. A test against a reference runs the code that ships. A copy of its composition in
  the test stays green when the shipped path breaks, as G-11's test of shapes did until e0ed507f.
- **A commit typed `refactor` changes nothing a test can see** — a behaviour it moves on the way
  is a `fix` of its own, because the type tells the reviewer and the history which change to read
  as a decision. `scripts/sensor-refactor-tests.sh` lists a `refactor` commit that changes the
  line of an assertion or a `#[test]`. An expected value it changes elsewhere is the reviewer's to
  find: on a continuation line of a wrapped assertion, in a `let expected`, a fixture, or an image.
- **A comparison fails when there is nothing to compare** — a test that holds two results equal,
  two renders, a rendering and its reference, a record and a reader, first asserts that each side
  holds what it is meant to compare, a layer's features, an image, a label, because two empty
  results agree: a text case marked `labels-hold` that rendered nothing held its mark until
  b1f2c29, and a shapefile that did not read left both sides of G-9 empty until f3a9c8f.
- **A port cuts a value where C's declared type cuts it** — a value MapServer keeps in an `int`, a
  label's `SIZE`, its `MAXLENGTH`, a line's pen, is cut, narrowed, or bounded at the step C does, an
  implicit assignment to an `int` field included, and an overflow that IR-c-ports-in-style-ir and
  IR-expressions-evaluated-as-mapserver do not decide is decided and named beside the code. No check
  sees such a step in a port that writes no cast: `msComputeTextPath` assigns `glyph_size`, an `int`
  (`mapserver.h:2385`), three times (`maplabel.c:71-75`), and the work of ef639d7 first rounded it
  once, so `SIZE 23` at a scale factor of 0.5 drew at 12 where MapServer draws at 11, until its
  review found it. [IR-c-ports-in-style-ir](adr/IR-c-ports-in-style-ir.md) decides how a port
  carries out a C cast, a C assignment of a `double` to an `int`, and C's rounding, with the
  `INT_MIN` of the `(int)` cast and the low 32 bits of `MS_NINT`;
  [IR-expressions-evaluated-as-mapserver](adr/IR-expressions-evaluated-as-mapserver.md) decides the
  undefined behaviour of `expr`. Neither places the step where a value is cut, narrowed, or bounded.
- **A minimum or maximum over values that may be NaN decides the NaN first** — `ms_min` and
  `ms_max` hand on their second operand where one is no number, so the operand that may be NaN
  goes first and is dropped, as the maintainer kept it on 2026-11-14, unless the port keeps
  MapServer's order; `f64::min` and `f64::max`, refused only in `engine`, `label`, and
  `symbolize`, drop it silently elsewhere.
- **Code that a user's input reaches recurses no deeper than a constant, a dependency's included**
  — a depth the input sets is a loop over a stack of its own, and a dependency is read for it
  before it is chosen, because geo's `Simplify`, chosen for `simplify`, overflowed the stack on a
  crafted zigzag at about 1,000 points in wasmi, found only by the build's review (#192, at
  62bd3f17).
- **An ADR that decides how code is written is tried against the workspace's lints before it is
  proposed** — an attribute, an export, or a pattern it names is compiled once under
  `[workspace.lints]` and the ADRs that bind the crate, because TST-wasm-renders-in-wasmi first
  decided exports of the C ABI, which need the `unsafe` that REN-agg-rust-rasterizer denies outside
  `render-agg`, and was found unworkable only by its implementation.
- **A rule changes everywhere it is stated** — a change to a rule, a step, or a name searches
  the tree for its old wording and for every citation of its anchor, and corrects them in the
  same change. A link check sees the anchor, never a sentence that restates it.
- **A measurement a later change is to repeat is kept in the tree** — a probe, a sampler, or a
  timing whose numbers a ticket, a backlog entry, or a criterion cites, to be run again on a later
  version of the code, is committed as a script or an example beside the code it measures,
  never left in `.scratch/` or `/tmp`. Otherwise the next change rebuilds it from prose, and its
  numbers can no longer be compared. Ticket 21 of revision-2026-11-16's adversarial road probe
  was lost that way, and ticket 04 of backlog-deviations had to rebuild it and restate its
  criterion in relative terms.
- **A self-test asserts what it builds** — it takes its fixtures from the tree it copies or writes
  them itself, never from the template's own ADRs, scripts, or numbers, so it holds in a derived
  project and after a normalization.
- **A check's cases are a table** — a new or changed case goes into the table before the code
  that meets it. A case expects a key, a rule identifier and a reason word that the message ends
  in, such as `[docs/adr-index:twice]`, and the data of the finding, never its wording, so that
  rewording a message breaks no port. That a check has a table and its self-test reads it is the
  rule `docs/check-tables` of `scripts/check-docs.sh`.
- **A self-test decides by what it sees, never by the clock** — a case asserts an output, a file,
  or a process, since a case timed in seconds breaks on a loaded runner, as one of the runner's did
  (#78). A time bound only fails a run that hangs.
- **A skill points at the runner's sensor line** — a skill reads a sensor from its line in
  `scripts/check-all.sh --verbose`, and names its script only to pass another option, to run it on
  instruction, to read its report apart from the runner's, as the plain-rules sensor is (#104), or
  to read it in a loop where a run of the runner costs many times the sensor's, as the dispatcher
  reads the frontier once per wave.
