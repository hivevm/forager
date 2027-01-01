# Architecture — Forager

> The system **as it stands today**: the parts it is built from, what each is responsible for, and
> how they fit together. It holds no rule and no decision. It names the ADR behind each structural
> choice; where it disagrees with an accepted ADR, the ADR is right and this document is stale. It
> is updated in the same change as the structure it describes
> ([NUC-documents-are-fixed](adr/NUC-documents-are-fixed.md)).
>
> **Last design revision:** 2026-12-27, due after 150 changes. The number is this project's to set
> ([NUC-design-is-revised §4](adr/NUC-design-is-revised.md)).

## Context

What sits outside the system and what crosses its boundary. A diagram earns its place here more
than anywhere else, and none beats one that has stopped being true.

A host embeds the core and owns all I/O: the CLI reads files, and the browser bindings take what a
page passes in. The host hands the mapfile frontend a resource loader rooted at the base context
and a projection resolver; the frontend returns a style document and diagnostics. To render, the
host binds a feature source to each layer by the layer's name, which a layer that holds its
features inline does not need, and hands the engine a renderer;
the engine returns an RGBA image, diagnostics, and the labels of its label cache, and the host
encodes the image or hands it to the page.

The repository's own tooling meets another host, the one that holds the repository. That host is
reached through its adapter alone: what it reads and the scripts that call it, on GitHub `.github/`
and its `.github/scripts/`, of which Forager has none. `nuc` runs the checks, by the rules and the
list it carries and the `[[check]]` tables of `nuc.toml`
([NUC-checks-run-by-nuc](adr/NUC-checks-run-by-nuc.md)), and the git hooks hand their work to it
where it is installed ([NUC-hooks-and-index-run-nuc](adr/NUC-hooks-and-index-run-nuc.md)).
Forager's own scripts under `scripts/`, and the library `scripts/lib/` they
share, need git and bash, and the project's own the Rust toolchain besides
([NUC-host-is-an-adapter](adr/NUC-host-is-an-adapter.md)).

## Building blocks

The parts the system is made of, each with one responsibility, named in the vocabulary of
[`GLOSSARY.md`](GLOSSARY.md). One level deep, deeper only where the size of a part earns it. The
golden path and the test pattern an agent copies from are named here.

- **`style-ir`** — the data model of a map, its expressions a CQL2 tree
  ([IR-expressions-as-cql2](adr/IR-expressions-as-cql2.md)), its `GEOMTRANSFORM` expressions, of a
  layer and of a class's style, a transform tree of their shape functions in the same JSON shape,
  which holds no text of the mapfile and is read to the same nesting bound (`transform.rs`,
  [IR-geomtransform-with-simplifypt](adr/IR-geomtransform-with-simplifypt.md)), the diagnostics with
  their source spans, and the style document that serializes it as YAML or JSON through serde
  ([IR-serde-json-and-yaml](adr/IR-serde-json-and-yaml.md)). A style is generic over its transform:
  a class's `Style` may leave it out, a label's `Style<LabelTransform>` always names `labelpoint`,
  `labelpoly`, or `labelcenter`, and `symbolize` and the engine draw both through functions generic
  over it. Its readers ([IR-schema-per-format-version](adr/IR-schema-per-format-version.md)) name
  each field they do not know by its JSON Pointer; a document of a newer minor that does not read is
  read again from its value tree with each unknown value dropped, each condition that does not read
  kept as `false`, and each transform tree's unknown `not_drawn` reason kept not drawn, at most a
  hundred times (Q-9); a document of an older major is migrated on its value tree by the chain of
  steps in `migration.rs`, one major at a time, each step stamping it with the `.0` of the major it
  migrates to, and then read by the current version's reader; a document read, of any version,
  carries the current version afterwards and is written as it. The current format version is 1.1,
  which adds a map's `projection_auto`, a map of `PROJECTION AUTO` held apart from a map without a
  projection; a layer's projection is a proj4 string or `from_source`. Its `schema` feature derives
  the JSON Schema of the current format version with schemars, checked in under `schema/`
  (`style-document-1.1.json`); `tests/schema.rs` compares a fresh derivation with that file on every
  push and, once a release tag `v<semver>` holds schema files, freezes them and asks for the bump
  the change since the last release needs. The browser bindings never enable the feature. Its module
  `c.rs` ports C's and MapServer's small functions once for the frontend, the core, and the
  adapters: glibc's `strtod`, `atof`, and `atoi`, MapServer's `MS_NINT` as `lrint` on x86-64
  narrowed to an `int`, C's `(int)` cast of a `double`, `int_cast`, `INT_MIN` past an `int`, a C
  string's end, `MS_MIN`, `MS_MAX`, `MS_DEG_TO_RAD`, `msRectOverlap`, `msPointInPolygon`, which the
  label cache and a layer's transform call, `msStringSplit`, `msComputeBounds`, `msGetSymbolIndex`'s
  match of a symbol's name with the key the frontend's map of names takes, and the alpha
  `MS_NINT(opacity * 2.55)` of a style's or a layer's opacity, kept in a byte as AGG keeps it
  ([IR-style-ir-holds-c-ports](adr/IR-style-ir-holds-c-ports.md)).
  `engine`, `symbolize`, and `label`
  deny clippy's `cast_possible_truncation`, so that such a cast is not written as `as`. `style-ir`
  holds the geometry of a feature (`geometry.rs`), which the ports deliver and `symbolize` draws,
  the one crate both may depend on. It holds the marker a label's `labelpoint` style gives, a
  symbol's default anchor point, and the anchor arithmetic (`marker.rs`): a computed value, not part
  of the style document, shared by `symbolize`, which sizes and places the marker, and `label`,
  which bounds it; it lives here because ARCH-crates-as-ports-and-adapters gives `symbolize` no edge
  to `label`. It holds a map's fonts, `Fonts`, which finds a name without case as MapServer's font
  set does and leaves a style document's name that matches one written before it out with a warning,
  and the one reader of a label's font list, `font_list`, which the frontend checks a label's fonts
  with and `label` takes its steps from (`font.rs`); it lives here because
  ARCH-crates-as-ports-and-adapters keeps `mapfile` from `label`. It depends on no other crate of
  the workspace.
- **`ports`** — the port traits — the resource loader, the feature source with the projection
  it declares (API-source-declares-projection), the projection resolver — with the features a
  source delivers, their geometries, re-exported from `style-ir`,
  and properties
  ([API-typed-feature-properties](adr/API-typed-feature-properties.md)), and the resource path that
  cannot leave the base context (Q-8). Async lives here and in hosts and adapters, never `Send`;
  `poll_once` runs a future whose ports never wait in one poll, as every host and test that runs
  the frontend or the engine synchronously does.
- **`mapfile`** — the mapfile frontend: a lexer that follows MapServer's, its keywords and their
  token values in one table (`keywords.rs`), a generic parser of blocks and directives driven by the
  statement keywords of each block kind, `INCLUDE` splicing against the main mapfile's directory,
  bounded in depth, cycles, and total size (Q-9), the symbol file and font set `SYMBOLSET` and
  `FONTSET` name and the init files an `init=` names by a path, read through the resource loader
  against the same directory within the same bounds (`init_file.rs`,
  [API-init-projections-through-resolver](adr/API-init-projections-through-resolver.md)), and the
  translation into the style IR (`translate/`, a module per block it reads: symbols, font set,
  labels, styles, projections, the output format's transparency, inline features, and the defaults
  of `VALIDATION`, which a load substitutes into its expressions within a 16 MiB bound of their own,
  apart from the total size (`translate/defaults.rs`, Q-9); `METADATA` and `VALIDATION` read by one
  reader, as `loadHashTable` reads them, which reports a pair it cannot read
  (`translate/hash_table.rs`); a load counts each of the two bounds on text by a budget of one type
  that stops at its bound and reports the charge that passes it once (`budget.rs`)), which appends
  to the map's symbols a pixmap or SVG symbol for each name a style's `SYMBOL` gives that no symbol
  carries, as `msAddImageSymbol` appends it, a name beginning `http` aside, its path inside the base
  context and its file not read (`translate/symbol.rs`), which reports every keyword it does not
  carry over, reads the WKT of an inline feature with a reader of its own, bounded in nesting
  (`wkt.rs`, [IR-inline-features-in-layer](adr/IR-inline-features-in-layer.md)), translates
  MapServer's expressions with their typing into the CQL2 tree and a plain `TEXT`'s bindings into a
  concatenation, both read by one scanner of the expression rules of MapServer's lexer
  (`expression.rs`), which also reads a `GEOMTRANSFORM` expression of a layer or a style into its
  transform tree, its operations without `[map_cellsize]` folded, and every node and operator
  counted against the nesting bound before it recurses deeper (`expression/transform.rs`,
  IR-geomtransform-with-simplifypt, Q-9), and resolves every other `init=` through the host's
  projection resolver. A load reports at most a thousand diagnostics (Q-9). It is the only crate
  that knows MapServer syntax; what each parameter it carries means is described per parameter under
  `docs/semantics/`.
- **`expr`** — evaluates the style IR's expressions against a feature's properties, which it reads
  through a trait of its own, as MapServer's parser evaluates its expressions, and matches
  `regexp_like` with the `regex` crate in byte mode, each pattern a tree writes compiled once per
  render and kept, at most 1024 of them, and one computed per feature compiled where it is used
  ([IR-expressions-evaluated-as-mapserver](adr/IR-expressions-evaluated-as-mapserver.md)); C's
  `printf` and `strptime` it needs are ported in `c.rs` and `time.rs`, the reading of PCRE2's syntax
  in `pattern.rs`, and it reads numbers with `style-ir`'s `c.rs`, as the engine reads a style's or a
  label's bound values. Synchronous, without I/O; the only crate that uses `regex`.
- **`proj`** — the reprojection: its own port of PROJ 9.4.0's formulas, the version the pinned
  MapServer build links, every transcendental function from `libm`, so that a point reprojects to
  the same bits on every target (GEO-proj-ported-on-libm, Q-2). It reads a projection as the style
  IR's proj4 string, parameters and tables as PROJ's `pj_init` reads them (`params.rs`), implements
  longitude and latitude, `lcc`, `merc`, `tmerc` with `utm` by PROJ's Poder/Engsager algorithm, and
  `ortho`, with `+over` (`lcc.rs`, `merc.rs`, `tmerc.rs`, `ortho.rs`, their shared functions in
  `common.rs`), and shifts a datum through WGS84 by an exact Helmert transform of an explicit
  `+towgs84`, as PROJ's cs2cs emulation chains it (`datum.rs`); a named `+datum` shifts nothing, as
  MapServer's call of PROJ does not for NAD83. Its tables hold only the datums, ellipsoids, and
  units the cases in scope name: WGS84 and NAD83, their ellipsoids, and metres. Anything else is an
  error value naming it; a point that does not transform is one too, never a panic. It decides
  whether two projections differ as `msProjectionsDiffer` compares their parameters, and reprojects
  a rectangle as `msProjectRect` does (`rect.rs`): its sides and a diagonal sampled, the horizon
  found where points fail, a grid where none of them reprojects, all longitudes where a polar
  projection's pole lies inside it, with the `+over` it adds. It reprojects a shape's lines as
  `msProjectShapeLine` does and a point shape's as `msProjectLineEx` does (`shape.rs`): cut at the
  horizon, wrapped at the dateline; it says where MapServer would cut a line shape with GEOS, which
  it does not port, for a projected source whose origin is the north pole into longitude and
  latitude; MapServer's other cases, a target written `init=epsg:3857` among them, it does not see.
  It computes a rotated map's geotransform as `msMapComputeGeotransform` and `msMapSetFakedExtent`
  do (`geotransform.rs`), and a reprojection may hold it on the map's side, the way into the map
  applying its inverse after the formulas and the way back applying it before them; a way from a CRS
  into itself runs no formula, so only the geotransform moves its points
  (GEO-map-rotation-in-reprojection). These ports of MapServer's `mapproject.c` and `mapobject.c`
  live here beside the port of PROJ. Its test `tests/reference.rs` holds points, rectangles, and
  shapes against the records MapServer's call of PROJ wrote at the pinned build, under
  `tests/reference/` (TST-proj-references-from-mapserver, G-11). Synchronous, without I/O; it
  depends on `style-ir` and `libm` alone, and each file that ports a PROJ source holds PROJ's notice
  (`scripts/check-notice.sh`).
- **`engine`** — renders a map: fits its extent to the image as MapServer does, asks each layer's
  bound feature source for the features in view, or, for a layer with inline features, a source in
  memory of its own over them, which reports a bound source as not read (`inline.rs`,
  IR-inline-features-in-layer); for a layer whose projection differs from the map's, it asks for the
  map's extent reprojected into the layer's and reprojects each feature's shape into the map's
  before anything else touches it, as `msProjectShapeEx` does, with a warning for the points that do
  not reproject, the horizon points held to a bound per layer (Q-9), and a map of `AUTO` taken as
  each layer's base geographic CRS, and draws nothing of a layer whose projection does not read,
  with a warning (`reproject.rs`, which warns of a layer's features as it reprojects them); a layer
  of `PROJECTION AUTO` takes the projection its bound source declares
  (API-source-declares-projection), longitude and latitude with a warning where that does not read;
  a layer with lines from such a polar source into longitude and latitude is drawn uncut with a
  warning (`lines-not-cut`); on a map with an `ANGLE`, it computes the scale from the real extent
  and the scale factors from `msGetGeoCellSize`'s cellsize, reprojects every layer with a projection
  through the map's geotransform into the frame of the image, and draws everything after in that
  frame, a layer without a projection unrotated with a warning (`rotation-without-projection`,
  GEO-map-rotation-in-reprojection); replaces the shape of each feature that passes the layer's
  filter by the layer's `GEOMTRANSFORM` through `symbolize`, up to the first feature past its
  `MAXFEATURES`, and draws nothing of a layer whose transform tree is `not_drawn` or fails, with a
  warning (`classes.rs`, IR-geomtransform-with-simplifypt), hands the budget the layer's transform
  left to its class styles' trees and warns of each style's first failure and of the bound they pass
  (IR-geomtransform-with-simplifypt), draws each feature that passes the layer's filter with the
  first class whose expression matches it, up to the layer's `MAXFEATURES`, which the frontend takes
  from the layer, its metadata, the map's, or the output format, its styles' bound and computed
  properties bound to it and every style and label scaled by its layer's scale factor, which
  `SIZEUNITS` or `SYMBOLSCALEDENOM` set and the map's `RESOLUTION` over its `DEFRESOLUTION`
  otherwise, the bounds of a style and a label by that resolution factor alone (`classes.rs`, the
  properties of a style a feature may bind listed once in `bindable.rs`), and turns each feature and
  style into display items by the layer's render mode; a circle layer's features it keeps in the
  layer's projection and reprojects only each circle's centre, as `circleLayerDrawShape` does, and
  draws none of its labels (`circle.rs`, which the one dispatch on a layer's render mode in `lib.rs`
  hands a circle layer). A layer without a source, or whose source fails, is skipped with a
  diagnostic (G-8); a source that skips records yields one warning for its layer
  ([API-skipped-records-reported](adr/API-skipped-records-reported.md)); the fonts a label names and
  the images its pixmap symbols name it loads by one load, once per render and path through the
  host's resource loader, each file held to the 32 MiB of Q-9 that a font file and a symbol image's
  file share (`resource.rs`, the fonts and the face a line is drawn in `fonts.rs`); each image it
  decodes once and holds within Q-9's bound on the bytes one render's images, tiles, and brushes'
  copies come to (`images.rs`,
  [REN-pixmaps-held-once-per-render](adr/REN-pixmaps-held-once-per-render.md)); one value holds what
  a render reads through the loader, its fonts, images, tiles, and TrueType markers' glyphs, loads a
  pixmap by one call, and lends the images and fonts to the labels and the images, tiles, and glyphs
  to the canvas (`render_resources.rs`); it draws the labels of point layers after every layer, as
  MapServer's label cache does, through `label` (REN-label-glyphs-from-skrifa), and those of a point
  layer of `LABELCACHE OFF` at each point after its markers, before the next point's, as
  `pointLayerDrawShape` draws them, without a test against other labels, markers, or the image's
  edge ([label.md](semantics/label.md)): it holds each label as its glyphs' indices and its point,
  draws each glyph once per font and size, and builds a label's path only as it draws it; a label it
  cannot draw yet is left out with a diagnostic. It draws a label's styles before its text, as
  `msDrawLabelCache` does, through `symbolize`, which it hands the label's point and the box around
  its text (`labels.rs`, its binding to a feature `label_binding.rs`, which reads a bound value as
  `classes.rs` does, its styles held for the cache, which hand the cache their marker, and their
  drawing `label_styles.rs`); a label's `PRIORITY` it may compute per feature through `expr`. A
  label takes its text from the label, the class, the `LABELITEM`, or last its inline feature's own
  `TEXT`, which the port's `Feature` does not carry: the labels read it beside the port, from the
  layer's inline features in the style IR at the place the feature's id names, which holds while the
  in-memory source numbers every feature by its place (`inline.rs`, IR-inline-features-in-layer). It
  reports every label of its cache in `Rendered.labels`, in the order the cache walks them, with its
  member box, that of its text and its `labelpoint` marker, where it was drawn, or none where it was
  discarded. It draws each feature in its styles through `symbolize`, in the order MapServer's shape
  cache draws a line layer's styles and their outlines (`plan.rs`, its `Drawing` in `lib.rs`, which
  draws a layer in `draw_layer`), into an image of its own for a layer with an opacity, and reports
  per layer what `symbolize` left undrawn: markers past their budget, hatches refused, a label's
  `labelpoly` hatches among them, pixmaps whose image the store or whose tile the cache refused, a
  label's among them, vector and TrueType symbols whose fill or brush tile the cache refused,
  TrueType symbols whose font cannot be used or lacks the character, and geometries its render mode
  cannot draw (Q-9); the markers, hatches, pixmaps, and symbols, and the bound the transform trees
  of its class styles passed, are one value, `Refusals`, which a canvas yields in one call, the
  labels keep per layer and merge, and the layer's reports turn into its diagnostics, the labels'
  refusals among them, in one module, `layer_reports.rs`, which writes the reports of a layer's
  styles and transform trees too, and those of what the renderer refused, a cached label's on its
  own layer. It loads the images of a layer's pixmap marks and fills, and of
  its labels' `labelpoint` and `labelcenter` pixmaps, into the render's store before it draws the
  layer, since `symbolize` does no I/O, and hands them to it on the canvas, and to the labels, which
  size the marker a class's first style holds beneath each label, and a `labelpoint` style's marker,
  by them. It answers the glyph port of a TrueType marker: it loads the fonts the render's TrueType
  symbols name before the layer is drawn, into the store the labels' fonts use
  (`render_resources.rs`), and the glyphs are read through `label` once per render by their font,
  character, and size (`marker_glyphs.rs`,
  [API-truetype-marker-through-port](adr/API-truetype-marker-through-port.md)). It turns every
  drawing operation into a display item of its feature in one place (`draw_items` in `layer.rs`). It
  is the one core crate that awaits the ports. Its modules import one another in one direction only,
  `labels.rs` at the top, then `label_styles.rs`, `label_binding.rs`, `circle.rs`, `classes.rs`,
  `render_resources.rs`, `reproject.rs`, `layer_reports.rs`, `fonts.rs` and `images.rs`, and
  `bind.rs`, `bindable.rs`, `inline.rs`, `label_cache.rs`, `layer.rs`, `marker_glyphs.rs`,
  `plan.rs`, and `resource.rs` the leaves, and none takes an item of the crate's root, as `lib.rs`
  lists them: what the root and the modules share of a layer drawn and of the map's rotation lies in
  `layer.rs`, and the address of a label and the growth of the label cache's lists, which the labels
  and their styles share, in `label_cache.rs`; `arch-test`'s `tests/engine_modules.rs` holds this
  direction. Every host binds its sources to the layers by name through the engine's `bind_sources`
  (`bind.rs`), which reports a source no layer is named for and one that cannot be read the same way
  for each.
- **`symbolize`** — the symbolization of a style, synchronous and without I/O: a feature's geometry
  in a style bound to it turned into drawing operations, as MapServer draws it. The dispatch of a
  style by the layer's render mode, the symbols a `GEOMTRANSFORM` places, and the paths of the
  images a layer's styles will draw, which the engine loads before it draws the layer (`draw.rs`);
  the circle a circle layer draws of a shape of two points, as a polygon in pixels (`circle.rs`); a
  polygon's fill through MapServer's default gamma, and a polygon filled with its pixmap's tile
  (`shade.rs`); a line brushed with its symbol's brush tile, where its `GAP` is 0 (`line.rs`); a
  point's marker, and a pixmap's image placed at a point, unscaled at a whole pixel or, scaled or
  turned, as the square `agg2RenderPixmapSymbol` fills about the point and the inverse of the
  image's transformation (`marker.rs`); a TrueType symbol's glyph at a point, anchored, along a
  line, and tiled over a polygon, asked of the port `Glyphs` the engine answers through `label`; the
  label cache sizes a class's TrueType marker by the same glyphs
  ([API-truetype-marker-through-port](adr/API-truetype-marker-through-port.md), `glyph.rs`,
  `glyph_marker.rs`); a line's dashes, and the style of an outline pass, prepared once for a line
  and a `GEOMTRANSFORM` alike (`line.rs`); the canvas a layer draws on, which holds the render's
  symbol resources, the images of its pixmaps and the glyph port, in one value, `SymbolResources`,
  the label cache sizes a marker with too, whose one lookup of a pixmap's image both share, and
  which yields what it left undrawn (`canvas.rs`, `symbol.rs`); a label's styles, which of them are
  drawn, and their operations on the label's point and the box around its text: a `labelpoly` style
  shaded on the box, a `labelpoint` style's marker at the point, and a `labelcenter` style's at the
  centre of the box, a vector, an ellipse, or a pixmap drawn as a point's marker is, MapServer's
  default symbol as nothing, and a `labelpoint` style's marker sized and placed as
  `computeMarkerBounds` takes it, `label_style_marker` (`label.rs`); a style's width and size
  bounds, one function per site of MapServer's that bounds them, with the constants they bound by
  (`bounds.rs`); a property's value as bound, the gamma, and degrees to radians (`style.rs`); the
  view that maps the extent to the image, and a line's or a ring's vertices to the pixels
  msTransformShapeSimplify keeps (`extent.rs`); a style's symbol resolved, its vector and ellipse
  symbols, a marker's size and anchor point, a pixmap's scale, square, and transformation, in the
  order of operations of AGG's `trans_affine`, and the images of a render's pixmaps by their path
  (`symbol.rs`); the class's clip buffers, and the clip of a hatched polygon and of a line shape by
  them, as msDrawShape clips them (`clip.rs`); hatches, and the reference point a hatch's lines
  count from (`hatch.rs`); a style's symbol by its kind, `Mark`, placed along a line, each marker
  drawn and priced by one styled mark, and asked as a brush or a fill tile, one dispatch over the
  kinds per placement (`mark.rs`); the placement of symbols along a line, and the layer's budget of
  markers (`line_marker.rs`); a polygon's fill tile and a line's brush tile, its size held to Q-9's
  bound, and the render's cache of six tiles, counted with the decoded images and a brush's copy
  (`tile.rs`); line offsets (`offset.rs`); and the style's `GEOMTRANSFORM` and `POLAROFFSET`
  (`geom_transform.rs`); and a layer's `GEOMTRANSFORM`, its transform tree evaluated on each
  feature's shape before the engine classes it, and a class style's tree evaluated on the shape in
  pixels as it is drawn (`draw.rs`), what both add and visit held to one budget per layer and
  render, which the canvas carries from the layer's transform to its styles' (`layer_transform.rs`,
  Q-9), `simplify` among them by a Douglas-Peucker ported from JTS without recursion, a polygon's
  collapsed rings removed by the steps of JTS, and an invalid result tested and repaired with the
  geo crate, and `buffer` by geo's buffer with round joins and caps of 30 segments a quadrant, but
  for a point's circle, which a port of JTS's draws with `libm` and geo's unions merge, a tiny shape
  scaled by a power of two around it and back, and a line's distance raised to a floor, so that
  i_overlay's grid neither drops the shape nor loops on it, a polygon's part that a shrink surely
  empties skipped (`vanishes`, ARCH-third-party-failures-guarded) before geo's overlay cuts its
  offset curves for seconds (`geometry.rs`,
  [GEO-own-circle-for-buffer](adr/GEO-own-circle-for-buffer.md)), a polygon's `simplify` and any
  `buffer` of a coordinate that is no finite number failing before geo sees it
  (`layer_transform.rs`), and `simplifypt` by a port of JTS's topology-preserving simplifier without
  recursion and without a spatial index (`geometry/topology.rs`,
  [GEO-simplifypt-ported-from-jts](adr/GEO-simplifypt-ported-from-jts.md)), and `smoothsia` by a
  port of MapServer's `src/mapsmoothing.c`, its line window, its passes, and its preprocessing, in a
  module of its own beneath the transform tree (`layer_transform/smoothsia.rs`). A line style's
  symbol with a `GAP` it places along the line; those markers, a point layer's at its features, and
  the ones a `GEOMTRANSFORM` places share one budget per layer, `MAX_MARKER_POINTS`, each symbol
  priced and taken from it one way (Q-9); the square Forager draws at a point for symbol 0, which
  MapServer does not draw, takes none of it. Its modules import one another in one direction only,
  `draw.rs`, `label.rs`, and `circle.rs` at the top, then `shade.rs`, `marker.rs`, `line.rs`,
  `mark.rs`, `glyph_marker.rs`, `canvas.rs`, `clip.rs` and `hatch.rs`, `line_marker.rs` and
  `tile.rs`, `symbol.rs`, `geom_transform.rs`, and `layer_transform.rs`, and `bounds.rs`,
  `style.rs`, `extent.rs`, `geometry.rs`, `glyph.rs`, and `offset.rs` the leaves, as `lib.rs` lists
  them; ARCH-crates-as-ports-and-adapters decides the direction only between crates, and
  `arch-test`'s `tests/symbolize_modules.rs` holds this one.
- **`label`** — a label's text as MapServer lays out its Latin lines: its sizes, the fonts of its
  font list, read by `style-ir`'s `font_list`, in the order MapServer tries them, and its glyphs
  read with skrifa, unhinted with FreeType's arithmetic, laid out by their advances, broken into
  lines at the label's `WRAP` character and its `MAXLENGTH`, aligned line by line, and turned by the
  label's angle; and where a label stands, its point and its box placed by its position, its offset,
  and its marker's, with its labelpoly and the bounds of its `labelpoint` marker, as a pure function
  of the text's box (`place.rs`); and which labels MapServer's label cache draws, by priority,
  collisions with the labels drawn, their `labelpoint` markers among them, and the markers cached,
  the image's edge and the gutter inside it that `labelcache_map_edge_buffer` sets, and
  `MINDISTANCE`, each test bounded by a grid that wraps around the image, so that a label drawn
  beyond it, by a large `OFFSET` or a point outside the image, costs what one within it does, and
  that files a drawn label by its box and, for `MINDISTANCE`, by its point apart; the cache takes
  the first `MAX_LABELS`, reports how many it left out, and hands its caller every label it visits,
  drawn or not, in its walk's order, with the box it filed a drawn one by, which the engine's report
  of the labels follows; it computes the box of the marker cached beneath a label and
  `msDrawLabelCache`'s offset of a label from its markers (`cache.rs`). It is the one crate that
  depends on skrifa, and does no I/O (REN-label-glyphs-from-skrifa).
- **`render`** — the display list, its fills and hatches each with the gamma the engine gives them
  or none, a stroke's width, cap, join, inner join, dashes, and antialiasing as one value (`Pen`), a
  pixmap's image placed at a whole pixel or resampled into a square through an affine
  transformation, each by a counted reference to the one image, a polygon filled with a tile and a
  line brushed with one, by a counted reference to the tile, which holds its size within Q-9's
  bound, the bytes a brush's copy of it takes, the drawing that makes it, and its image once the
  renderer has built it (`tile.rs`), the renderer trait, whose `take_refused` hands the engine what
  a renderer refused: brushed pieces by the kind of their tile's symbol, the paths the clip cut, and
  the glyphs past their reach, those of a tile's own drawing among them, counted by the renderer
  that builds the tile (`Refused`,
  [ARCH-third-party-failures-guarded](adr/ARCH-third-party-failures-guarded.md)), the RGBA image,
  and the premultiplied image a pixmap is decoded to (`PremultipliedImage`,
  REN-pixmaps-held-once-per-render); the cost model that bounds a hatch before it is cut
  (`Hatch::is_bounded`, REN-i-overlay-shared-with-geo, `hatch.rs`); and the clip of every path to
  the image, its segments, lines, and rings, each saying whether it dropped a part, the image grown
  by its margin, the width a stroke is drawn at, and the reach past the image a glyph's point may
  have (`MAX_GLYPH_REACH`), properties of the display list in one module (`clip.rs`,
  [ARCH-one-clip-to-image](adr/ARCH-one-clip-to-image.md)), which the bound measures a hatch's lines
  with and every renderer clips with.
- **`render-agg`** — the reference renderer on agg-rust; it clips every path near the image before
  rasterizing, by the clip of `render`, fills through the gamma it is given, strokes an aliased line
  by blending each pixel agg-rust's scanlines cover at full cover, as AGG's
  `renderer_scanline_bin_solid` does, blends premultiplied colours in a pixel format of its own as
  MapServer's AGG 2.4 does, draws a layer with an opacity into an image of its own and lays it over,
  fills glyphs as MapServer's AGG renderer does, blends a pixmap's image as `blend_from` does,
  resamples a scaled or turned one with a port of AGG 2.4's bilinear clip filter and linear
  interpolator, `iround` being `style-ir`'s `lrint` narrowed to an `int`, over the packed scanlines
  of the square it fills (`resample.rs`,
  [REN-agg-blender-and-resampler](adr/REN-agg-blender-and-resampler.md)), builds a tile the first
  time it draws with it, in a transparent image of its own, and repeats it from the image's origin,
  brushes a line with a tile through agg-rust's outline-image rasterizer, a port of AGG 2.4's
  bilinear pattern filter, and the pattern's start carried across the clip, a piece whose pattern's
  place or joins would pass agg-rust's `i32` left undrawn and counted as a pixmap's or another
  symbol's by its tile's marks (`brush.rs`,
  [REN-symbol-line-brushed-by-tile](adr/REN-symbol-line-brushed-by-tile.md)), bounds a glyph's
  outline width as a stroke's (`glyphs.rs`), and is the one crate that may use `unsafe`
  ([REN-agg-rust-rasterizer](adr/REN-agg-rust-rasterizer.md)); it cuts a hatch from its polygon with
  i_overlay, the one crate of the workspace that depends on it directly
  ([REN-i-overlay-shared-with-geo](adr/REN-i-overlay-shared-with-geo.md); geo brings its own
  i_overlay into `symbolize`).
- **`encode`** — PNG from and to an RGBA image, and a pixmap symbol's PNG decoded as MapServer's
  `readPNG` decodes it, premultiplied, its header held to Q-9's 4096 × 4096 before anything is
  allocated for it (`pixmap.rs`, [REN-png-through-image-rs](adr/REN-png-through-image-rs.md),
  [REN-pixmaps-held-once-per-render](adr/REN-pixmaps-held-once-per-render.md)).
- **`adapter-geojson`** — a feature source over a GeoJSON document
  ([API-geojson-through-georust](adr/API-geojson-through-georust.md)), declaring WGS84 longitude and
  latitude.
- **`adapter-shapefile`** — a feature source over an ESRI shapefile, its `.shp`, `.shx`, and `.dbf`
  loaded through the resource loader and read with the records MapServer reads, in memory that
  follows the files' size
  ([API-shapefile-reader-from-mapserver](adr/API-shapefile-reader-from-mapserver.md)), each rule of
  the reading written down in `docs/semantics/shapefile.md`, and its `.prj`, loaded at every open
  whatever the layer's projection, read into the projection it declares by a WKT reader of its own
  (`prj.rs`, API-source-declares-projection); a record it cannot read is skipped and counted, and
  the engine reports it per layer
  ([API-skipped-records-reported](adr/API-skipped-records-reported.md)).
- **`adapter-epsg`** — resolves `init=epsg:` projections for the frontend through the
  `ProjectionResolver` port: built in are only EPSG:4326, EPSG:3857, and the WGS84 UTM zones;
  every other code comes from a table the host supplies
  ([API-init-projections-through-resolver](adr/API-init-projections-through-resolver.md)).
- **`cli`** — the `forager` command, a host with a file loader rooted at the base context — the
  mapfile's directory, or the directory `--base` names — that also refuses symbolic links out of it,
  and that hands the frontend an `adapter-epsg` table, extended by the file `--epsg` names; `forager
  render` binds each local layer the engine draws to the shapefile its `DATA` names, and the GeoJSON
  files `--source` names to layers by name, and writes a PNG. A file is checked by its path before
  it is opened, so one who can write into the base context during a load can swap it in the window
  between, for a link out of the base or for a FIFO; `read_bounded` in `src/files.rs` names the risk
  the maintainer accepted. Its binding of a map's sources and fonts to a base context is the crate's
  library (`src/lib.rs`), on which the binary is built and through which the conformance harness
  renders.
- **`bindings-wasm`** — the host for the browser: a mapfile, GeoJSON per layer name, an optional
  EPSG table, a viewport, and the files the mapfile names, such as its font set and fonts, in, the
  RGBA image and the diagnostics out; it keeps a layer's source reference only when that is a
  `DATA` without credentials, and drops and unbinds every other (Q-7).
  `scripts/build-web.sh` builds it into `target/web/`. Its feature `conformance` adds exports of
  plain integers that render a style document with inline features and the files of a render, for
  the comparison of G-9; `scripts/check-rust.sh` builds that module into `target/conformance/`
  ([TST-wasm-renders-in-wasmi](adr/TST-wasm-renders-in-wasmi.md)).
- **`dev-server`** — serves `examples/web/` and the bundle on localhost, for trying it out. The
  page shows the image, and a Leaflet map whose tiles each call the bindings with the tile's
  extent, grown by a buffer of a tile on every side that it cuts away, so that the label cache
  places a label beside a tile's edge as the neighbouring tile does; its labels use the font
  DejaVu Sans, which the page hands in beside the mapfile. Leaflet and the font are vendored
  copies that `scripts/check-vendor.sh` checks by checksum
  ([SEC-third-party-files-summed](adr/SEC-third-party-files-summed.md)).
  The sample's GeoJSON is a synthetic landscape of 4000 × 2500 map units that
  `scripts/generate-example.sh` writes from a fixed seed in bash and awk;
  `scripts/test-generate-example.sh` holds two runs of it to each other and to the checked-in
  files.
  Its test `tests/browser.rs` opens the page in headless Chrome over ChromeDriver, with a
  WebDriver client of its own on `std` and `serde_json`, and compares the canvas and the list of
  diagnostics with the native render of `bindings-wasm` (G-14); `scripts/check-browser.sh` runs
  it, and only where `FORAGER_BROWSER_TEST=required`, as in the job of CI, does it open a
  browser ([TST-browser-test-alone-in-gate](adr/TST-browser-test-alone-in-gate.md)).
- **`arch-test`** — the dependency test of
  [ARCH-crates-as-ports-and-adapters](adr/ARCH-crates-as-ports-and-adapters.md): the allowed edges
  between the crates, and no C code under the IR, the core, the ports, or the frontend; it also
  refuses `unsafe` outside `render-agg` ([REN-agg-rust-rasterizer](adr/REN-agg-rust-rasterizer.md)),
  skrifa outside `label` (REN-label-glyphs-from-skrifa), `regex` outside `expr`
  ([IR-expressions-evaluated-as-mapserver](adr/IR-expressions-evaluated-as-mapserver.md)), i_overlay
  as a direct dependency of any package but `render-agg` and geo, and geo outside `symbolize`
  (REN-i-overlay-shared-with-geo), `adapter-shapefile` as a dependency of `bindings-wasm`
  ([API-browser-binds-geojson-only](adr/API-browser-binds-geojson-only.md)), `wasmi` anywhere but
  among the dev-dependencies of `cli`
  ([TST-wasm-renders-in-wasmi](adr/TST-wasm-renders-in-wasmi.md)), and a future polled with a no-op
  waker anywhere but `poll_once` of `ports`, and requires every crate on the output path, the IR,
  the core, the ports, the frontend, and the adapters, to turn on the lints of `clippy.toml` that
  ban hash maps, clocks, and random sources (Q-2) and to lift them nowhere but the one test time
  bound it names; the hosts alone are free. It holds the clippy.toml of `engine`, `label`, and
  `symbolize`, which clippy reads in place of the workspace's, to those lists with the bans of `min`
  and `max` of `f64` and `f32` added, and refuses one in any other crate, and a `.clippy.toml`
  anywhere under `crates/`. `tests/c_numbers.rs` refuses a definition of one of `c.rs`'s ports, or
  one named `lrint_…` or `ms_nint_…`, outside `style-ir`'s `c.rs`, and a `PI / 180` in code
  (IR-style-ir-holds-c-ports). `tests/symbolize_modules.rs` refuses an import between the modules of
  `symbolize`, outside its tests, against the direction its `lib.rs` states, and a module of the
  crate its table has no row for; `tests/engine_modules.rs` refuses the same of the engine's
  modules, and an item of its root taken by one, both reading the imports by
  `tests/module_direction/`. `tests/symbol_names.rs` refuses an `eq_ignore_ascii_case`, an ASCII
  case fold, or a `to_uppercase` near a symbol's name outside `style-ir`'s `c.rs`, whose
  `ms_get_symbol_index` and `symbol_name_key` the frontend, the engine, and `symbolize` call;
  `tests/c_numbers.rs` refuses a function of either name outside it. `tests/manifest_dir.rs` refuses
  code under `crates/` that takes the crate's directory from the path compiled in rather than from
  `CARGO_MANIFEST_DIR` at run time, which `cargo test` and `cargo run` set: a binary built in
  another checkout over the same `target/` holds that checkout's path. The checks share the crate's
  directory and one walk of the `.rs` files under a directory, `target` left out, from the crate's
  `src/lib.rs`; the other crates' tests keep a copy of the directory's reading each, since a crate
  they shared would add an edge ARCH-crates-as-ports-and-adapters does not allow.

Outside the workspace, `fuzz/` is a Cargo workspace of its own with the fuzz targets of Q-3 — the
mapfile frontend, the style document readers with and without a migration step, the renderer on
structured shapes with a label of arbitrary text and size and its pixmap markers, a pixmap at
points, along lines, and tiled over polygons, the layers' feature limit and drawing after the label
cache, the cache's edge buffer, a layer's and a class style's transform tree, `simplify`,
`simplifypt`, and `buffer` among its steps, a TrueType symbol at points, along lines, and over
polygons, of the test font or of a font in the input, a circle layer, `ANTIALIAS FALSE`, a rotated
map, and expressions built from the same bytes, the expression evaluator on arbitrary trees,
patterns, and properties, the core's reprojection on pairs of projections and the points,
rectangles, and shapes it moves, through a rotated map's geotransform too, the browser path on
GeoJSON, the shapefile adapter on arbitrary `.shp`, `.shx`, and `.dbf` files and its `.prj` reader
on arbitrary bytes, the text path on an arbitrary font file, and the pixmap decoder on an arbitrary
image file — run by `scripts/fuzz.sh`, which reads them from the manifest, every Sunday through
`.github/workflows/fuzz.yml`; it keeps libFuzzer and the nightly toolchain out of the product's
build, and `scripts/check-rust.sh` lints it on every push and runs its test
`fuzz/tests/render_seeds.rs`, which decodes each seed of the render target through the target's own
decoding, `fuzz_targets/render_input.rs`, and holds it to the path it was made for, told from the
map it builds and from the display items a recorder in front of agg-rust sees;
`scripts/check-fuzz-variants.sh` holds the render target to naming every node of the transform tree,
every kind of symbol, and every transform of a class's and a label's style, but those its allow-list
names with a reason. Beside it, `scripts/check-guards.sh` holds each guard against a third-party
crate, marked `// Guard: <crate> <version>` in `render`, `render-agg`, and `symbolize`, to a version
that `Cargo.lock` holds (ARCH-third-party-failures-guarded), and nuc's rule `comments/width` holds
each comment line of the code, which rustfmt on the stable toolchain does not wrap, and of the
scripts, the hooks, the workflows, the TOML files, and `devcontainer.json` to 100 columns, but a
line that cannot break. `scripts/mutants.sh` runs cargo-mutants every week through
`.github/workflows/mutants.yml` over the Rust code the week changed on main, in 16 shards, and
reports the edits no test notices. `scripts/package.sh` packs the CLI's archive, the browser
bindings' package, and the demo, the page of `examples/web/` with the bundle under `pkg/`, under
`target/package/`, each with `THIRD-PARTY-NOTICES.md` and the two licences, and reads each archive
back for them, by the check of the notices that `scripts/check-notice.sh` shares
(`scripts/lib/notice.sh`). An annotated tag `v<semver>` on main starts
`.github/workflows/release.yml`, no gate, which refuses a tag whose commit the checks did not pass
or whose version or fidelity line is missing, runs `scripts/package.sh`, and attaches the three
archives to the GitHub release (OPS-releases-built-from-tags); the project's web site fetches the
demo from there.

The conformance suite is msautotest at the MapServer release that `scripts/fetch-msautotest.sh`
pins, by tag and commit: a sparse checkout into `target/` of its mapfiles, the shapefiles, fonts,
and symbol images the cases of `misc` and `renderers` read, and the non-cairo PNG references of
those two directories, cached in CI, never in the repository. `scripts/check-rust.sh` loads every
mapfile of it through the CLI on every push (G-1), with the suite's directory as the base context
and the suite's own EPSG table `wxs/data/epsg2`, with a stand-in in longitude and latitude for each
code it lacks (GEO-proj-ported-on-libm), and round-trips the style IR of each through YAML and
JSON (G-3); `crates/cli/tests/msautotest.rs` names the files it skips with a reason each, and loads
the one mapfile that names the suite's init file bare in-process with a stand-in for it. Its module
`metric/` compares a rendering with a reference image as RGBA buffers, decoding the reference by the
`png` crate whatever its colour type, and writes the rendering and a difference image when a case
fails. Beside them, `.github/workflows/noise.yml` measures MapServer's own noise against the same
references: `scripts/build-mapserver.sh` builds `map2img` from the pinned commit on the runner
([TST-noise-measured-on-mapserver-build](adr/TST-noise-measured-on-mapserver-build.md)), and the
harness's module `conformance/noise/` runs it over the cases in scope and reports the share of
differing pixels per case at each threshold of a set, and its maximum over each category. Its
ignored test runs where `FORAGER_MAP2IMG` and `FORAGER_MAPSERVER_LABELS` name MapServer's build and
skips itself where neither is set, so `scripts/check-rust.sh` runs it without naming it and it
measures nothing there; the workflow runs the ignored tests of that module and fails when its job
summary holds no report. The conformance harness there reads the cases of `misc` and `renderers`,
their `RUN_PARMS` lines, in its module `conformance/`, whose list `cases.txt` names each in scope
with its category and expected outcome, passing or failing, or out of scope with its reason, and
marks those whose reference is blank; it renders each case in scope in-process: with the suite's
directory as the base context, the mapfile loads through the CLI's `FileLoader`, as `forager render
--base` loads it, with the stand-in EPSG table and the case's `-i` applied, and the CLI's library
binds its shapefiles and reads the fonts of its labels from the same `FileLoader` as `forager
render` does; G-1's in-process load and G-3's round trips load through it too; it compares the
rendering by the metric of its category, geometry and symbols or text, and holds its outcome,
leaving the renderings of failing cases under Cargo's `target/tmp/msautotest/`. It counts the cases
in scope and those that pass, the blank ones apart, and `scripts/check-fidelity.sh` holds the share
of passing cases without a blank reference against that of the last release tag `v<semver>` in the
record `crates/cli/tests/conformance/fidelity.txt`, to which each release adds its line (Q-4); the
first is v0.1.0. For each text case it compares the
labels the engine reports in its `Rendered` with MapServer's, recorded under `conformance/labels/`,
and holds the list's mark `labels-hold` of the cases whose labels all match (G-10). A test that runs
on every push without the suite holds the records under `conformance/labels/` and the text cases in
scope of the list equal, naming each record no such case reads and each such case without its
record. The noise measurement runs, for each text case, the C reader
`conformance/mapserver_labels.c` beside `map2img`, which `scripts/build-mapserver.sh` compiles
against the pinned build (TST-noise-measured-on-mapserver-build); it holds the reader's image byte
for byte equal to `map2img`'s and fails when the labels the reader takes from MapServer's label
cache differ from the record, and keeps them in the run's artifact, from which a record is taken
again. The same run builds the C reader `conformance/mapserver_proj.c` against the pinned build,
which reprojects the points, rectangles, and shapes listed under `crates/proj/tests/reference/` by
MapServer's `msProjectPoint`, `msProjectRect`, and `msProjectShape`, and keeps what it writes as the
records `proj`'s test reads (TST-proj-references-from-mapserver).

The same harness holds G-9 (TST-wasm-renders-in-wasmi): its module `conformance/wasm.rs` writes the
features of each case's shapefiles into its map, renders the style document natively and in the
bindings' wasm32 module, which wasmi runs, with the files the native render read, and compares the
two RGBA buffers byte for byte, naming the case and the first pixel that differs; a case whose map
does not load or whose shapefile does not read is a difference too. The native render and the
module's input format are written in the test and again in
`crates/bindings-wasm/src/conformance.rs`.

The crates and their allowed edges are
[ARCH-crates-as-ports-and-adapters](adr/ARCH-crates-as-ports-and-adapters.md); the toolchain and its
checks are [OPS-toolchain-steps-as-check-tables](adr/OPS-toolchain-steps-as-check-tables.md).

**Golden path:** `forager read`, from the CLI's argument through the file loader and the frontend's
`load` to the style document — `crates/cli/src/main.rs`, `crates/cli/src/files.rs`,
`crates/mapfile/src/lib.rs`. **Test pattern:** behaviour is tested at the highest seam that decides
it — the frontend's `load` with files in memory (`crates/mapfile/src/tests.rs`, and beside each
module of the translation that it tests), the binary as a process with fixtures
(`crates/cli/tests/read.rs`) — each test naming the goal or ADR it verifies with `Verifies:`.

## How it runs

The few paths worth following end to end, such as a request, a job, or a build, and where state
lives between them. Only what a newcomer would otherwise reconstruct from code.

`forager read <mapfile>`: the CLI canonicalizes the mapfile's path and roots a file loader at the
base context, its directory or the one `--base` names. The frontend reads the mapfile through the
loader, lexes it, and splices in each `INCLUDE`'s tokens, resolved against that directory as
MapServer resolves them. The parser builds the `MAP` block; the symbol file, the font set, and the
init files it names are read next, through the same loader and within the same size bound. The
translation then walks the block into the style IR, resolving each `init=` from an init file or
through the CLI's EPSG table, and adds a warning for each keyword not carried over. With no error,
the CLI prints the style document; diagnostics go to standard error. No state outlives the call.

`forager render <mapfile> --source <layer>=<file> -o <png>` loads the mapfile the same way and hands
it to the binding of the CLI's library (`render` in `src/lib.rs`), which binds each local layer the
engine draws and whose shapefile the base context holds to the shapefile adapter, opening each
shapefile once for all the layers that name it, parses the GeoJSON file of each name a layer carries
into a source bound to that layer instead, reads the fonts its labels name from the base context,
and runs the engine with the agg-rust renderer. For each layer that is ON or DEFAULT, in order, the
engine queries the source with the fitted extent and draws its features in the styles of the first
class whose expression matches: a point or polygon layer each feature in every style before the next
feature, a point layer's point by point, every style's marker at a point before the next point,
whatever its `LABELCACHE`, and a line layer style by style over all its features, with each
style's outline in a pass before the style, as MapServer's line layers do. The labels of point
layers are placed by the label cache and drawn after the last layer, but for those of a point
layer of `LABELCACHE OFF`, drawn after each of its features; a label of a line or a polygon layer
is not drawn yet. A layer of `POSTLABELCACHE TRUE` is drawn after the label cache, past every
other layer, its labels at once. The image is encoded as PNG.

In the browser, the page calls the bundle's `render`, or `renderWith`, with the mapfile text, a JSON
object of GeoJSON by layer name, an optional viewport, and the files the mapfile names. The bindings
hand the frontend a loader that holds the mapfile and the files the page handed in, and nothing
else; they drop every source reference the credential filter does not admit, apply the viewport over
`SIZE` and `EXTENT`, parse the GeoJSON, and run the engine with the agg-rust renderer. Every port
answers from memory, so each future is polled once; one that waits ends the call with a diagnostic
instead of a spinning tab. The page puts the pixels on a canvas and lists the diagnostics.
