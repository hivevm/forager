# Specification — Forager

> The **specification** of this project: the problem it solves, where it is going, and what has to
> be true for it to have succeeded, written in the vocabulary of [`GLOSSARY.md`](GLOSSARY.md). It is
> the **constitution**: every Architecture Decision Record in [`adr/`](adr/) derives from it and
> must not contradict it
> ([NUC-decisions-are-proposed-then-accepted §7](adr/NUC-decisions-are-proposed-then-accepted.md)).

## Problem

Teams that maintain their cartography as UMN MapServer mapfiles can render it only on a server:
MapServer is a C program bound to CGI/FastCGI and to C libraries (GDAL, PROJ, AGG, FreeType), and
it does not run in a browser. To show the same maps client-side they render raster tiles on the
server, which costs server capacity and round-trips and leaves the client unable to restyle or
label per viewport, or they rewrite the styling by hand for a web renderer such as MapLibre or
OpenLayers, which loses MapServer semantics (classes, expressions, symbol scaling, the label
cache) and doubles maintenance. Nothing renders a mapfile with MapServer's semantics in
WebAssembly, and nothing embeds that semantics as a pure-Rust library in a server.

The evidence that this is worth solving now is not yet recorded; see *Assumptions*.

## Mission

Forager brings existing MapServer cartography to the browser without a map server, and keeps the
server path on the same code.

## Vision

Forager replaces MapServer's rendering path wherever pixels are produced: in the browser, in a
Rust server, and in a wasmtime sandbox. MapServer remains only as the semantic reference and the
test oracle.

## Strategy

Translate mapfiles at load time into a MapServer-free style IR whose expressions are CQL2. Keep
the core synchronous, free of I/O, and deterministic, with all data behind async ports and
adapters. Grow it in phases, each ending with a running WASM build, green conformance tests
against msautotest at the pinned MapServer release, and the native and wasm32 renders alike
(G-9).

## Goals / Success Criteria

Acceptance criteria a test can decide, where it helps in the form *When <trigger>, the system
shall <response>*. Each starts with a bold `G-n`, which a test cites with `Verifies: G-n`. Until
that test exists the criterion is pending work, and the traceability check lists it
([NUC-decisions-cite-tests §5](adr/NUC-decisions-cite-tests.md)). Identifiers are never reused.
Only a normalization renumbers them
([NUC-decisions-cite-tests §1](adr/NUC-decisions-cite-tests.md)).

1. **G-1** — When a mapfile of the msautotest suite is loaded with a resource loader for its
   `INCLUDE`, `SYMBOLSET`, and `FONTSET` files and the init files it names by a path, and with a
   projection resolver for the codes it names by an authority, the system shall produce a style
   IR and no diagnostic of severity error; warnings are allowed. Files of the suite that are not
   mapfiles — include fragments, malformed and binary test data — are named by the test with a
   reason each.
2. **G-2** — When the CLI is given the path of a mapfile, it shall print the style IR as YAML or
   JSON and every diagnostic with severity, code, message, and source span, and exit non-zero if
   loading failed.
3. **G-3** — When a mapfile is converted mapfile → style IR → YAML → JSON → style IR, the system
   shall yield a style IR equal to the first.
4. **G-4** — When a style document of a newer minor format version is loaded, the system shall
   ignore its unknown fields with a diagnostic naming the field and its location; a newer major
   version shall be a load error, and an older major version shall be migrated to the current one.
5. **G-5** — When the WASM bindings receive a mapfile, GeoJSON features per layer, the files the
   mapfile names, and a viewport, they shall return the rendered RGBA image and the diagnostics.
6. **G-6** — When a msautotest case of the category geometry and symbols is rendered, its RGBA
   buffer shall match the reference image: a pixel differs when one of its channels differs by more
   than 16, and the case passes when at most 0.1 % of its pixels differ.
8. **G-8** — When a layer's source has no bound adapter or its adapter fails, the system shall
   skip the layer and emit a diagnostic naming the layer, the source kind, and the source span.
9. **G-9** — When the same input is rendered natively and on `wasm32-unknown-unknown`, the system
   shall produce bit-identical RGBA buffers.
10. **G-10** — When labels are placed for a msautotest case, the system shall place and discard
    the same labels as the reference, each within 1 px of its reference position.
11. **G-11** — When a point, a rectangle, or a shape of G-11's reference lists is reprojected
    between their projections, drawn from the test cases and the projection resolver's built-in
    codes, the core's reprojection shall agree with MapServer at the pin, which reprojects through
    PROJ: it shall fail where MapServer fails, leave a shape with the lines and the number of points
    MapServer leaves it, and place each coordinate within 1 mm of MapServer's.
12. **G-12** — When an RGBA buffer is encoded as PNG and decoded again, the system shall yield the
    identical buffer.
13. **G-13** — When a msautotest case of the categories raster nearest neighbour, raster bilinear
    or average, or text is rendered, its RGBA buffer shall match the reference image within the
    tolerance of its category. The category text takes the metric of G-6: a pixel differs when one
    of its channels differs by more than 16, and a case passes when at most 0.1 % of its pixels
    differ.
14. **G-14** — When the HTML example is opened in a browser with the bundle served, it shall
    display the image the bindings return for its sample mapfile and GeoJSON, and list their
    diagnostics.

## Quality Goals

The few properties that drive decisions, in priority order. Every ADR weighs its *Consequences*
against them. Each has a measure concrete enough to settle a disagreement and starts with a bold
`Q-n`, cited like a goal. Security goals, what the system must never do, belong here, derived
from the threats below.

- **Q-1** — Portability: the core runs in the browser, so every core crate builds for
  `wasm32-unknown-unknown` and links no C code. Measured by CI building the core for that target,
  and by `cargo tree` of the core naming no `-sys` crate.
- **Q-2** — Determinism: a map must look the same wherever it is rendered, and reference images
  are only comparable if output is reproducible. The same input yields bit-identical RGBA buffers
  on every target (G-9); no output path depends on hash-map iteration order, a clock, or a random
  source.
- **Q-3** — Robustness: mapfiles and data come from users, and a panic in the browser loses the
  whole map. Invalid geometries, broken files, and errors of third-party crates become
  diagnostics; an input a guard leaves undrawn to keep a third-party crate from failing is a
  diagnostic too. Each failure a fuzz run finds is held by a test of its input. Measured by the
  weekly scheduled fuzz run in CI, 5 minutes per target on the runner its workflow names — the
  mapfile parser, the YAML/JSON loader, the reader of each data format a source adapter reads,
  the expression evaluator, the reprojection, the reader of fonts, the decoder of symbol images,
  and the renderer — that ends without a panic, a crash, a hang past 10 s on that runner, or more
  than 2 GiB of memory. A run elsewhere finds inputs, and a panic or a crash it finds counts as
  the weekly run's would. A time it takes decides no hang.
- **Q-4** — Fidelity: the point of Forager is MapServer's semantics. The share of in-scope
  msautotest cases that pass G-6 and G-13 does not fall from one release to the next.
- **Q-5** — Bundle size: the core is downloaded by every browser that shows a map. The gzipped
  `.wasm` of the browser bindings stays under 3 MB; CI fails above it.
- **Q-6** — Licence hygiene: Forager is released as `MIT OR Apache-2.0` and must stay
  redistributable. Every dependency carries a permissive licence, measured by
  `cargo deny check licenses` being green.
- **Q-7** — Confidentiality: no credential reaches a client. The host rewrites source references
  before they leave the server, and the browser bindings reject a source reference with a
  credential property; a test feeds one and expects the rejection.
- **Q-8** — Containment: `INCLUDE`, `SYMBOLSET`, `FONTSET`, `SHAPEPATH`, pixmap paths, and the init
  files a projection names by a path resolve only inside the base context the host gives. A path
  with a `..` escape or an absolute path is a diagnostic; a test feeds each and expects it.
- **Q-9** — Bounded resources: each limit below is a diagnostic when an input passes it, and a
  test per limit feeds an input past it and expects the diagnostic. The two bounds on memory at
  the end are measured by a test instead.

  *A load:* `INCLUDE` depth and cycles; the text of a mapfile with its `INCLUDE`s and the files
  it names (16 MiB); the text the defaults of `VALIDATION` add to its expressions (16 MiB,
  beyond the mapfile's); the diagnostics it reports (1000); the values a style document of a
  newer minor drops (100).

  *Files a host reads:* a data file (256 MiB); a font file, which a symbol image's file shares
  (32 MiB, apart from the load's text).

  *Images:* image size; the pixels of a symbol image, read from its header before it is decoded
  (4096 × 4096); the pixels of the tile a polygon is filled with or a line is brushed with,
  whatever its size or gap asks (4096 × 4096); the images one render holds decoded, its tiles and
  the copies a line's brush makes of them among them (256 MiB).

  *Drawing:* the features one layer draws (1,000,000); the points of the symbols one layer places
  at its features, along its lines, or where a style's geometry transformation puts them
  (1,000,000), the stand-in square of a style without a symbol, or of symbol 0, not counted;
  the points one layer's `GEOMTRANSFORM` and the `GEOMTRANSFORM` expressions of its styles add,
  together, to the shapes they compute (1,000,000), and the points they visit together beyond
  reading each once (100,000,000); the points the horizon search of one layer's reprojection adds
  to the shapes of its features (1,000,000); the labels one render's label cache holds (100,000).

  *Work a library does on the points it is given,* such as the cuts of geo's overlay, is not
  charged. The fuzz targets of Q-3 hold it: an input that runs past their limit of 10 s on the
  weekly run's runner is a defect.

  *Expressions:* nesting (24 levels); the length of a text an expression reads or computes
  (16 MiB); a regular expression's length (64 KiB) and size.

  *Memory, each bound measured by a test and no diagnostic:* a label the label cache holds keeps
  at most 400 bytes apart from its text, and at most 32 more for each style value a feature
  binds to it; what one render holds for its labels' texts comes to at most four times the size
  of the input that gives them and 12 bytes for each byte of text, whatever their size.

## Non-Goals

What this project explicitly does not try to do.

- Data queries: `TYPE QUERY`, `TEMPLATE`, `HEADER`, `FOOTER`, `QUERYMAP`, hilite, `TOLERANCE`,
  `TOLERANCEUNITS`, `IDENTIFY`, `JOIN`, GetFeatureInfo.
- CGI/FastCGI and what a `WEB` block sets for it, its `METADATA` and `VALIDATION` aside; MapServer's
  tile mode, MapScript, `mapserver.conf`, and OGC services: WMS, WFS, WCS, OGC API, and SLD, applied
  or generated.
- Runtime substitution of `%var%`, beyond the default from `VALIDATION` applied at load time.
- What configures MapServer's process rather than the map: `CONFIG`, `DEBUG`, `MAXSIZE`, the map's
  `STATUS` and `SCALEDENOM`, `TEMPLATEPATTERN`, `DATAPATTERN`, the `METADATA` keys of the services
  (`ows_`, `wms_`, `wfs_`), and encrypted connection strings.
- The sources a layer's `CONNECTIONTYPE` names as `OGR`, `POSTGIS`, `ORACLESPATIAL`, `PLUGIN`,
  `WMS`, `WFS`, `UNION`, `CONTOUR`, `KERNELDENSITY`, `IDW`, `UVRASTER`, `RASTERLABEL`, or
  `GRATICULE`; a layer's `GRID`, `ENCODING`, `CONNECTIONOPTIONS`, and `BINDVALS`; tile indexes
  (`TILEINDEX`, `TILEITEM`, `TILESRS`); and the handling of connections: pooling, and the
  `PROCESSING` keys `CLOSE_CONNECTION`, `NATIVE_SQL`, and `NATIVE_FILTER`.
- A layer's `TYPE` of `CHART` or `TILEINDEX`.
- Classification and visibility by a layer's `GROUP`, `CLASSGROUP`, `REQUIRES`, `LABELREQUIRES`,
  `SCALETOKEN`, `MINGEOWIDTH`, and `MAXGEOWIDTH`; by a class's `GROUP`, `STATUS`, and `FALLBACK`;
  by the `MINFEATURESIZE` of a layer or a class; a `STYLEITEM` of `AUTO` or of JavaScript; a
  class's `TITLE`.
- Colour ramps (`COLORRANGE`, `DATARANGE`, `RANGEITEM`, `RANGE_COLORSPACE`), and the `COMPOP` and
  `COMPFILTER` of a layer's `COMPOSITE`.
- Pixmap symbols in formats other than PNG, SVG symbols (`TYPE svg`, and a symbol named by a file
  name ending in `.svg`), a symbol of `TYPE simple`, a symbol fetched by its URL, and a pixmap
  tiled along a line without a `GAP`.
- Bitmap fonts, a label's shadow, `LEADER`, a label's `ENCODING`, and a label's line that holds a
  character of a script other than Latin or Common, right-to-left text among them.
- COG read by HTTP range requests or through its overviews, raster formats other than GeoTIFF, COG,
  and PNG or JPEG with a world file, and lookup tables (`LUT`).
- A mapfile's `PROJECTION` given as WKT, as PROJJSON, as a PROJ pipeline, or as `EPSG:` without
  `init=`; datum grids.
- Output other than an RGBA buffer, PNG, and JPEG: vector output (SVG, PDF), palette images,
  GIF, WebP, GeoTIFF, UTFGrid, KML, MVT, and the formats of OGR; the format option `GAMMA`.
- A legend drawn into the map, a scale bar, a reference map, and `CLUSTER`.
- An EPSG database in the core; `init=epsg:` is resolved only by a resolver the host injects.
- A strict mode that fails a map when one layer's source is unavailable.
- Pixel-identical output to MapServer: fidelity is a tolerance (Q-4), not equality.

## Constraints

What the solution has to live with regardless of the better choice: platforms, standards,
systems to interoperate with, limits of time, budget, and team. A constraint not written here is
rediscovered as a rejected alternative in an ADR.

- Core crates do no I/O — no file system, no network — link no C code, need no threads, and build
  for `wasm32-unknown-unknown`.
- Async exists only at the ports, and no async trait requires `Send`: the browser is
  single-threaded.
- Only the mapfile frontend knows MapServer syntax; the core sees the style IR alone.
- The core accepts projections only as proj4 strings.
- The licence is `MIT OR Apache-2.0`, and dependencies carry permissive licences only. Where logic
  is ported from MapServer's C code, the affected file keeps MapServer's copyright notice.
- `cargo fmt`, `cargo clippy -D warnings`, and all tests are green; identifiers and comments are
  in English.
- The reference is the MapServer source and its msautotest suite at the latest 8.x release,
  pinned by tag; moving the pin is a deliberate change with a full conformance run. Older mapfile
  syntax is read as far as that release accepts it.
- The team is one maintainer working with coding agents, without a fixed deadline or budget.

## Threats & Forbidden Actions

The assets, the actors who threaten them, and the trust boundaries between the parts. Then what
the system must never do, regardless of what a task asks. A prohibition not written here does not
exist for an agent. One a test can decide is restated as a `Q-n`, so that it is verified.

- **Assets:** credentials in connection strings (`CONNECTION`); the host's files behind the
  resource loader; the availability of the server and of the user's browser tab.
- **Actors and trust boundaries:** the authors of mapfiles and style documents and the providers
  of data files are untrusted, since a server may render maps its users upload. The boundary
  between host and core runs through the ports; the boundary between server and client runs
  through the source references the host hands out.
- The system shall never pass a connection string, or a source reference property that carries
  credentials, to a client (Q-7).
- The system shall never resolve a resource path outside the base context the host gives it
  (Q-8).
- The system shall never let one input exhaust memory or time without bound (Q-9, Q-3).

## Assumptions

What is believed true today and would invalidate the decisions above if it turned out false:
expected scale, the shape of the data, who operates the result, which dependency stays
maintained.

- There is demand for rendering existing mapfiles in the browser; no evidence for it is recorded
  yet (see *Problem*).
- The pure-Rust crates the work leans on — agg-rust, skrifa, i_overlay, png, tiff, flatgeobuf —
  build for `wasm32-unknown-unknown` without C code and stay maintained. The ADR that picks each
  one verifies it.
- The msautotest reference images are reproducible enough that the tolerances of G-6 and G-13 lie
  above their platform noise; the noise is measured before the first rendering criterion of a
  category is held. For geometry and symbols, and for text, MapServer at the pin, built on CI,
  reproduces the references of the cases in scope bit for bit.
- proj4 strings cover the projections that client-side maps need.
- The core's port of PROJ's formulas for those projections stays small, and PROJ seldom changes
  them, so that keeping the port in step with PROJ costs less than taking a crate that ports it.
- Browser hosts can serve HTTP range requests for FlatGeobuf.
- The expected scale — features per viewport, image size, layer count — is not known yet; the
  limits of Q-9 are set from a first measurement.
