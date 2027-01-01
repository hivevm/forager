# `SYMBOL` (style) and `GEOMTRANSFORM`

**Where:** `STYLE`. **IR:** the style's `symbol` and `geom_transform`.

**Meaning.** `SYMBOL` names the symbol the style draws: by its name, by MapServer's index into the
[symbols](symbol.md) (at least 0, a fraction cut as `loadStyle` casts it to an `int`, and a number
past an `int` `INT_MIN`, which draws nothing as an index past the symbols does, though
`msDrawShape` fails the draw of a shape it clips on either, `src/mapdraw.c` 2470–2474, which
Forager does not port; 0 is the default symbol), or bound to a property.
A name resolves at import to the index of the first symbol of that name,
without regard to case, as `msGetSymbolIndex` in `src/mapfile.c` resolves it. A name no symbol
carries is an image file, as `msAddImageSymbol` in `src/mapsymbol.c` reads it once the map is read:
the frontend appends a symbol named by the file name to the map's symbols, after the symbol file's,
layer by layer and class by class, a class's styles before its labels' styles, as
`classResolveSymbolNames` takes them; an SVG symbol for a `.svg` extension and a pixmap otherwise,
its `IMAGE` the name against the main mapfile's directory inside the base context (Q-8), as
MapServer's `mappath`. A later style of the same name, in any case, refers to the same symbol. No
file is read at load: one that does not exist warns with `pixmap-not-drawn` as the symbol is drawn
([`symbol.md`](symbol.md)): at a point, along a line with a `GAP`, or over a polygon, where its
image does not load, and along a line without a `GAP`, where MapServer tiles the image and Forager
draws a line in its place without reading it. A path that leaves the base context is a load error,
as `IMAGE`'s. A name that begins with `http`, without regard to case, MapServer fetches
with curl, and fails the load where it cannot; Forager never reads it, and the frontend warns. The
name still takes its index, as `msAddImageSymbol` grows the symbols before it fetches
(`src/mapsymbol.c`, 402–406), so that the images after it are numbered as MapServer numbers them: a
pixmap symbol of that name without an image, a `.svg` name among them, drawn as a pixmap whose
image does not load. An empty name is a load error, as MapServer's: `msAddImageSymbol` makes no
symbol of it (398–399), and
`classResolveSymbolNames` fails with "Undefined symbol" (`src/mapfile.c`, 3723–3762). An index past
the last symbol, those the styles append among them, is a warning too: MapServer draws nothing for
it.

In a style document, a `symbol` that is a name resolves as `msGetSymbolIndex` resolves it
(`src/mapfile.c`, 408–426): to the first symbol of that name from index 1, without regard to case. A
name no symbol carries draws nothing, as a document has no image file to read it as, and the layer
warns with `symbol-unknown` once for each such name of its classes' styles.

`GEOMTRANSFORM` draws the style on another geometry than the feature's: `start`, `end`,
`vertices` (every point of a line but its ends), `bbox`, `centroid`, `labelpnt` (the IR's
`labelpoint`), `labelpoly`, and `labelcenter` are carried over, written quoted or bare.
`msStyleSetGeomTransform` in `src/mapgeomtransform.c` takes the first of its names, in the order
`start`, `end`, `vertices`, `bbox`, `labelpnt`, `labelpoly`, `labelcenter`, `centroid`, that the
value begins with, without regard to case, so `'startpoint'` is `start`; a value that begins with
none is no transform; a class's style of it draws the feature's own geometry, a label's style
draws at its `labelpnt`, and the frontend warns with `unsupported-value`. A style's expression,
`(buffer([shape], 5))` and the like, is carried as its transform tree (below). Of a line or a
polygon layer, the engine draws a class's style of one as `msDrawTransformedShape` draws it, on the
shape in pixels (*A class style's expression*, below); of a tree `not_drawn`, it draws nothing of
the style and warns `geomtransform-not-drawn`, naming the reason, the class's other styles drawn in
their passes as before.
A point layer draws the style at its points without a warning, as `pointLayerDrawShape` draws
every style whatever its transform. A label's style draws at its `labelpnt` unless it names
another. A label with a style of any other transform or of an expression is left out, and its
class's other labels with it, with the one warning `label-not-drawn` ([`label.md`](label.md)).

**Drawing a transform.** On a line or a polygon layer, `msDrawTransformedShape` in
`src/mapgeomtransform.c` draws the style's symbol, as at a point, on the feature's unclipped shape
in pixels, its vertices simplified as `msTransformShapeSimplify` in `src/mapprimitive.cpp`
simplifies them (a vertex less than a pixel from the one kept before it is dropped, and a polygon's
first two and last two are kept): `start` at the first point of each line or ring, `end` at the
last, `vertices` at every other, each only inside the image, and `centroid` once, at the centre of
the shape's segments weighted by their lengths (`msGetPolygonCentroid`), wherever it falls. A
collection's members are one shape. With `ANGLE AUTO` the symbol turns with the segment at `start`
and `end`, and at a vertex halfway between its two segments (`calcOrientation` and `calcMidAngle`).
`labelpnt` and `labelpoly` draw nothing there, nor does `labelcenter`, on which
`msDrawTransformedShape` fails the layer's draw, so the engine warns of it on a class's style of a
line or polygon layer with `geomtransform-not-drawn`, of a style document as of a mapfile, as it
renders a layer it draws, so that `forager read` alone does not report it; nor does
a style without a symbol or with symbol 0, as `msDrawMarkerSymbol` draws none. `bbox` draws no
symbol at a point but a polygon, the bounds of the shape in pixels as a ring of five points from
their lower left corner up and around: each side is held within the image grown by a padding, the
larger of the style's `WIDTH` (1 by default) and `SIZE` (-1 by default) and 3 pixels, cut to an
`int`, so the left and the upper side at no less than minus the padding and the right and the lower
at no more than the image's width or height and the padding. `msDrawShadeSymbol` draws that ring as
a polygon of a polygon layer is drawn, below, symbol 0 included: without a `COLOR`, stroked in the
`OUTLINECOLOR`, and with neither, not at all. A `WIDTH` or `SIZE` past an `int` gives the padding
`INT_MIN`, as the x86-64 build at the pin converts it; the lower bounds then hold nothing and the
upper ones fall far below the image. A line layer that draws its features style by style draws the
transformed styles with its first style, before the rest, and its first style, when it has an
outline, as its outline prepares it. A point layer draws every style at its points, whatever its
transform. The symbols a transform places count towards a layer's bound on the points of its markers
([`line.md`](line.md), Q-9).

A part the simplification empties draws nothing in Forager: a line of fewer than two points, or
one simplified to fewer, and a ring of fewer than four. MapServer keeps such a part with no points
and still reads its first point for `start` — in pixels where the simplification began on it, in
map units where it skipped a part too short to begin — and for `end` the point before its first,
outside the part.

**A `GEOMTRANSFORM` expression.** An expression of a layer or of a style is read as MapServer's
lexer and grammar read it (`src/maplexer.l`, `src/mapparser.y`, the rules `shape_exp`, `math_exp`,
and `string_exp`), function names without regard to case, without the parentheses `loadLayer` and
`loadStyle` strip. The frontend translates it into a transform tree
(IR-geomtransform-with-simplifypt): `[shape]`, and `generalize`, `densify`, `simplify`,
`simplifypt`, `buffer`, `outer`, `inner`, and `smoothsia` of a shape, nested. A number is written,
`[map_cellsize]`, or computed of those by `+ - * / % ^` and parentheses, as the grammar reduces
them; the frontend folds every operation without `[map_cellsize]` to one number. A unary `-` leaves
its operand as it is, as the rule `'-' math_exp %prec NEG { $$ = $2; }` does, while `-3` written
together is one negative number, so `[map_cellsize]-2` does not parse. `%` takes its operands cut to
`int`s, `INT_MIN` past an `int` (IR-style-ir-holds-c-ports). `[data_cellsize]` is 0, as
`msGeomTransformShape` binds it on every layer but a contour layer
(`src/mapgeomtransform.c:285-291`), which Forager does not carry. `smoothsia`'s size and iterations
are 3 and 1 where they are not written, as the grammar calls `msSmoothShapeSIA(s, 3, 1, NULL)`; its
preprocessing `all` or `angle` is read without regard to case, as `strcasecmp` reads it, and any
other text is none.

An expression the grammar parses that holds any other construct is the tree `not_drawn`, naming the
first such construct in the expression's reading order: a function the tree lacks, `centerline`,
`difference`, `javascript`, `length`, `area`, or `round`; `binding`, an
attribute where a number or a text is due; `text`, a computed preprocessing of `smoothsia`;
`fromtext`, a shape read from a text, which the tree cannot hold; or `literal`, an operation of
literals that folds to no finite number, which a style document cannot carry: a `%` by 0 or of
`INT_MIN` by -1, on which the x86-64 build traps, a result past a double, and a literal past one,
which `atof` reads as infinite. An expression the grammar does not parse, anywhere in it, is
`not_drawn: syntax`, whatever construct comes before the error, as MapServer refuses the whole
expression; a division of literals by 0, which `math_exp` fails with `yyerror(p, "Division by
zero.")`, is one. The frontend warns `invalid-expression` at the place it stops, but on a label's
style, whose label it leaves out. A style document of a newer minor version whose tree names a
reason this reader does not know is read as not drawn, with a warning naming the reason and its
path; the tree holds it as `syntax`, the reason the engine's warning then names. A tree that nests
more than 24 levels, each node and each operator of a chain one level, fails the load with
`expression-too-deep` (Q-9), from a mapfile and from a style document alike.

**A layer's `GEOMTRANSFORM`.** A layer's `GEOMTRANSFORM` is an expression alone (RFC 89, read by
`getSymbol(1, MS_EXPRESSION)`); anything else fails the load. `msLayerNextShape` in
`src/maplayer.c` replaces each shape it reads by the expression, after the layer's filter passes
it and before it is classed or drawn (`msGeomTransformShape`, `src/mapgeomtransform.c`). A
multipoint is the point shape of its parts: one for a GeoJSON or a shapefile multipoint, one per
`POINTS` block of an inline feature. The engine draws its tree's functions:

- `generalize(s, t)` (`msGeneralize`, `src/maputil.c`): the first part of `s` alone, of its points
  the first, each at least `t` from the last kept, and the last. A polygon's other rings and a
  line's other parts are dropped.
- `densify(s, t)` (`msDensify`, `src/mapprimitive.cpp`): each segment of a line or a polygon
  longer than `t` cut into `floor(length / t) + 1` equal ones. It fails a point and a `t` not
  above 0.
- `simplify(s, t)` (`msGEOSSimplify`, `src/mapgeos.c`): `s` as GEOS's Douglas-Peucker simplifies it
  at the tolerance `t`, by a Douglas-Peucker ported from JTS (GEO-own-circle-for-buffer). A point
  shape keeps the points of its first part, which `msGEOSShape2Geometry` builds into a point or a
  multipoint, and loses its other parts. Each part of a line keeps its end points and the points the
  Douglas-Peucker keeps, which splits a section at the first of its farthest points, as GEOS does,
  and needs no recursion, so no line overflows the stack. A part without points is dropped. A
  polygon's rings are grouped as `msGEOSShape2Geometry` groups them: each outer ring, by
  `msIsOuterRing`, with the inner rings whose first or second point lies in it, one polygon where
  one ring is outer, a multipolygon otherwise; a ring neither outer nor in an outer one is dropped.
  Each ring is simplified as a line, then loses its first point where it lies within `t` of the
  segment between its neighbours, and is removed below 4 coordinates. A polygon whose shell is
  removed is removed with its holes, and a shape without polygons draws nothing. The result is kept
  where geo's `Validation` finds it valid, a multipolygon as a whole, and is otherwise replaced by
  geo's `unary_union` of its polygons, where GEOS takes a buffer of 0: the two agree on most
  results, within 10⁻⁶ in the shape's unit and in another order of the vertices, but where the
  simplified ring crosses itself `unary_union` may keep another lobe than GEOS, as it did for 7 of
  40 repaired random polygons; no case in scope simplifies a polygon. A tolerance of 0 drops the
  points that lie on the segment of their section, as GEOS does; a tolerance that is no number keeps
  every point, as GEOS's comparisons with it are false. A multipolygon's member whose shell is
  removed while one of its holes is kept leaves the hole as a stray line in GEOS's result, which
  turns the shape into a line; Forager removes the member with its holes.
- `simplifypt(s, t)` (`msGEOSTopologyPreservingSimplify`, `src/mapgeos.c`): `s` as GEOS's
  topology-preserving simplifier simplifies it at the tolerance `t`, by a port of JTS's
  `TopologyPreservingSimplifier` (GEO-simplifypt-ported-from-jts). The shape is built as for
  `simplify`, and a point shape keeps the points of its first part. The lines of the shape, each
  part of a line, or each polygon's shell and then its holes, are simplified together, one after the
  other in the shape's order. Each is a Douglas-Peucker as for `simplify`, but a section is
  flattened only where its new segment meets no other segment of the shape, simplified or not yet,
  in a point interior to either, lies on no equal segment, and carries no other line of the shape to
  its other side; a line keeps at least 2 points, and a closed one 4. A polygon's ring then loses
  its first point where it lies within `t` of the segment between its neighbours, the ring holds
  more than 4 coordinates, and the new segment passes the same tests; a closed line keeps its first
  point. No ring is removed and nothing is repaired. The port follows JTS's `master`, not GEOS
  3.12.1, which lacks the test of an equal segment and of a line carried across: where a flattening
  carries one line of a shape across another, or a hole out of its shell by its ring's first point,
  MapServer at the pin flattens it and Forager keeps the points. GEOS 3.12.1's results for a polygon
  with holes also vary from run to run. On the case's lines and on `world_testpoly.shp` the two
  agree bit for bit. A tolerance that is no number flattens every section the tests allow, as GEOS's
  comparisons with it are false; a section whose distances are all no number is kept whole where the
  tests refuse to flatten it, where GEOS would split it again without end.
- `buffer(s, d)` (`msGEOSBuffer`, `src/mapgeos.c`): `s` as `GEOSBuffer_r` buffers it by the distance
  `d` with 30 segments a quadrant, by geo's buffer with round joins and round caps of π/60, but for
  a point's circle (GEO-own-circle-for-buffer). The shape is built as for `simplify`: a point shape
  is the point, or the multipoint, of its first part; a line's parts are one line or a multiline, a
  part without points dropped; a polygon's rings are grouped into polygons as `simplify` groups
  them. The result is always a polygon: each polygon's shell and holes, a point's circle of 120
  segments, a line's outline with round ends, and a polygon grown by a positive `d` and shrunk by a
  negative one. A line whose `d` lies above 0 but below a floor is buffered by the floor, where GEOS
  keeps the thinner buffer: the larger of 2^-24 of the size of its parts' joint bounds, the larger
  of their width and height, and 2^-40 of their reach, the largest magnitude of their coordinates.
  i_overlay 4.5.2, under geo, may walk a thinner stroke without end or return no polygon. A
  polygon's part is empty before geo's buffer runs, as GEOS's is, where it is shrunk by more than
  half the width of a strip that holds each of its rings: the strips across x, across y, across
  x + y and across x - y, the half width of the first two times 1 + 10⁻⁹, that of the others plus
  10⁻¹² of the ring's reach. geo leaves of such a part at most a sliver of a cell of i_overlay's
  grid, where other parts lie far from it, and takes seconds over a ring of a few hundred points. A
  point or a line buffered by a `d` not above 0, and a polygon shrunk until nothing is left, is
  GEOS's empty polygon, which `msGEOSGeometry2Shape` turns into one ring without points. The shape
  keeps GEOS's geometry, so `buffer` or `simplify` after it returns it empty, as `msGEOSBuffer` and
  `msGEOSSimplify` build no geometry for a shape that has one; a function of MapServer's own after
  it fails on a ring without points. Forager knows that geometry by the shape alone, a polygon of
  one ring without points. MapServer also keeps it through a function of its own, so in
  `buffer(generalize(buffer([shape], 1), 5), 1)` the outer `buffer` takes the inner one's geometry,
  not the generalized shape; Forager buffers the generalized shape. A point's circle, about a point,
  each point of a multipoint, and each line whose points are all equal, is drawn as JTS 1.19.0 draws
  it, with `cos` and `sin` from the `libm` crate, so its bits are alike on every target: from (x +
  d, y) clockwise, each vertex within 10⁻¹² of GEOS's at the unit circle. A vertex that rounds onto
  the one before it is dropped, as GEOS drops it; a circle that rounds onto fewer than 3 places, far
  from the origin by a `d` below the last bit of its coordinates, is no polygon. The circles of a
  multipoint, and those of a line's parts whose points are all equal, are merged by geo's union, and
  the latter joined to the outline of the other parts. Each vertex of another buffer lies within
  10⁻⁶ of GEOS's on the case's polygons (measured within 2.3 × 10⁻⁷ px, with GEOS's point count),
  but the rings run the other way and start at another point, and the polygons of a multipolygon may
  come in another order; that matters only to a function after `buffer` that reads the first point
  or the first part, such as `generalize`. geo's buffer works on a grid of integers fitted to the
  shape and the distance: a distance or a coordinate near the limits of a double, such as 10³⁰⁰,
  buffers to nothing or to a coarse ring, where GEOS buffers it.
- `outer(s)` and `inner(s)` (`msRings2Shape`, `msIsOuterRing`, `src/mapprimitive.cpp`): the rings
  of a polygon that are outer, or inner, in their order. A ring alone is outer; another is outer
  where its first point lies in an even number of the other rings by `msPointInPolygon`. Where its
  first and second points disagree, its third decides. They fail any shape that is no polygon.
- `smoothsia(s, size, iterations[, preprocessing])` (`msSmoothShapeSIA`, `src/mapsmoothing.c`).
  Each part of three points or more is smoothed by a window of `size` points, at least 3, odd,
  and at most one below the part's count, weighed by halves away from its centre and wrapped
  around a closed ring. A point whose window runs off a line is kept. The passes are as many as
  `iterations` less one where it is above 1: the C smooths the shape it was given on both its
  first and its second pass. The preprocessing `all` adds the midpoints towards both neighbours of
  each point whose window of five is whole; `angle` adds them only where that window's path is
  over 1.3 times the distance between its ends. A size or a number of iterations past an `int` is
  `INT_MIN`, which `msSmoothShapeSIA` raises to its least.

`[map_cellsize]` is the map's cellsize times the inches of the map's `UNITS` over those of the
layer's (`src/mapgeomtransform.c:283-284`). The frontend does not carry a layer's `UNITS` and
warns of one, so the layer's unit is `initLayer`'s, meters.

A layer whose tree is `not_drawn` draws nothing, with the warning `geomtransform-not-drawn` naming
the reason: MapServer evaluates those functions through GEOS or a JavaScript engine, and fails the
others. So does a layer whose transform fails on a shape as MapServer's fails: `densify` of a point
or by a tolerance not above 0, `outer` or `inner` of a line, a division by 0, or a `%` by 0, of a
computed number. `simplify` fails, with "Executing simplify failed", where GEOS is given no geometry
or fails: a tolerance below 0, which GEOS's simplifier refuses; a point shape without points, a line
whose first part has fewer than 2 points, or a polygon whose first ring has fewer than 4, which
`msGEOSShape2Geometry` does not convert; and a line's part of 1 point, or a ring of a polygon of
fewer than 4 points or not closed, which GEOS cannot build; a ring in no polygon is never built and
fails nothing. `buffer` fails, with "Executing buffer failed", where `msGEOSShape2Geometry` gives no
geometry or GEOS cannot build one, as for `simplify`, and on a distance that is no finite number,
for which `GEOSBuffer_r` returns none. `simplifypt` fails, with "Executing simplifypt failed", where
`simplify` fails, a tolerance below 0 among them. The engine also fails `buffer` on a shape with a
coordinate that is no finite number, on which geo's buffer panics, anywhere `msGEOSShape2Geometry`
reads it, so not in a point shape's later parts; GEOS buffers such a shape into a polygon of its
own. It fails `simplify` of a polygon with a coordinate that is no finite number, on which geo's
repair of the simplified polygon may panic, as it does by a tolerance that is no number;
whether GEOS simplifies such a polygon is not confirmed. A line and a point shape with such a
coordinate are simplified. The engine treats a geometry collection the same way. MapServer fails
`msGeomTransformShape` on these:
`msDrawVectorLayer` returns a failure (`src/mapdraw.c`, 1427–1434), and `msDrawMap` frees the image
and returns none (508–519), so MapServer makes no map at all.
Forager deviates: the layer draws nothing, with the warning, and the rest of the map is drawn.
`msDrawVectorLayer` reads no shape past the first whose
class it finds beyond the layer's `MAXFEATURES` (`src/mapdraw.c:1282-1286`), so a shape past it, or
one the filter leaves out, is never transformed and fails nothing. A layer draws nothing, with
`geomtransform-over-limit`, where its transforms add more than 1,000,000 points or visit more than
100,000,000; the smoothing passes and the tests of `outer` and `inner` count as visits, and so does
what `simplify` visits: the inner points of each section its Douglas-Peucker scans, charged as it
goes, the tests that group a polygon's rings, and the pairs of segments and of rings the validity
test and the repair compare. The points the repair returns beyond those it was given count as added.
So does what `simplifypt` visits: the inner points of each section it scans, each segment its
indexes hold on each test of a flattening, as it examines every one, and the other lines its test of
a line carried across compares, with the segments whose crossings it counts. Without a spatial
index, a wiggling line of about 22,000 points at a tolerance of 1, a ring of 20,000 points at 50, or
a polygon of about 2,000 holes passes the bound alone, and its layer draws nothing, where MapServer
draws it. Before `buffer` runs, its offset curves are charged, so that the bounds stop it before it
holds them: the points of their round joins and caps count as added, one for each step of π/60 a
vertex turns by, a half turn at each end of a line, and a whole one about a point; those and the two
ends of each point's offset segments on each side count as visits. After it, the points of its
result beyond those of its shape and those arcs count as added too. A vertex's turn is counted
whatever side of it the buffer rounds, so the charge may come to twice what the buffer adds: a
jagged shape of about 17,000 sharp vertices passes the bound on its own, where MapServer buffers it.
The validity test is charged the square of a simplified ring's segments, so a polygon whose
simplified ring keeps more than about 10,000 points passes the bound alone and its layer draws
nothing, where MapServer draws it. In its worst case, as on a zigzag of falling amplitude, the
Douglas-Peucker scans about n²/2 points for a part of n points kept, so such a line of more than
about 14,000 points passes the bound too, and its layer draws nothing.

**A class style's expression.** On a line or a polygon layer, `lineLayerDrawShape` and
`polygonLayerDrawShape` (`src/mapdraw.c:2140-2148`, `2304-2311`) hand a class style's expression,
in its scale range, the feature's unclipped shape in pixels, as `msDrawShape` transforms it before
it clips (`:2505-2518`): its lines and rings simplified as for the keyword transforms above, a part
the simplification leaves without points kept empty, as `msTransformShapeSimplify` keeps it, and a
multipolygon's rings listed flat. A shape left without a point draws no style at all, as
`msDrawShape` returns before it draws one (`:2506-2507`, `2577-2580`), so its tree is not evaluated.
`msDrawTransformedShape` (`src/mapgeomtransform.c:198-240`) evaluates the tree on that shape, so
its numbers are pixels:
`generalize([shape], 50)` keeps, of the first part alone, its first point, each point at least 50
pixels from the last kept, and its last; `buffer([shape], 1)` grows a polygon by a pixel and
`buffer([shape], -1)` shrinks it by one, as the styles of `renderers/polygon-as-line-offset.map`
outline it. A line result is stroked as `msDrawLineSymbol` strokes a
line of a line layer, a part of fewer than two points drawing nothing; a point or a polygon result
is shaded as `msDrawShadeSymbol` shades a polygon, below. Each is drawn in the style, as its pass
prepares it: a line layer draws such a style in the pass of a style of a keyword transform, with
its first style, before the rest. The functions are those of a layer's transform, above, with the
same failures.

`[map_cellsize]` of a style's tree is the layer's value, above. MapServer sets none for a style:
`msDrawTransformedShape` leaves its parser's `dblval` unset, so a style's `[map_cellsize]` reads an
uninitialised double at the pin (`src/mapparser.y:1121-1128`). No case of msautotest uses it;
Forager deviates to the one value the name has on a layer
(IR-geomtransform-with-simplifypt).

Where a style's tree fails on a shape, MapServer's draw of the layer fails and `msDrawMap` makes no
map (`src/mapdraw.c:1402-1405`, `508-519`). Forager deviates: the style draws nothing on that
shape, its class's other styles and the rest of the map are drawn, and the engine warns
`geomtransform-not-drawn` once for each such style and render, naming the style and its first
failure in the order the shapes are drawn. A geometry collection fails as on a layer.

The trees of a layer's class styles share the bounds of a layer's transform (Q-9) with the layer's
`GEOMTRANSFORM`, in one budget a layer and render: the points they add, 1,000,000, and the points
they visit, 100,000,000. Where an evaluation passes a bound, the layer's style trees draw nothing on
that shape and on every later shape of the layer; the shapes drawn before stay drawn, so what is
drawn depends on the order of the features. The engine warns `geomtransform-over-limit` once for the
layer and render, whatever the number of style trees the bound stops.

**A polygon's fill.** A polygon layer's style with a `COLOR` and without a symbol, or with a
simple one, fills the polygon under the even-odd rule, as `msDrawShadeSymbol` in
`src/maprendering.c` and `agg2RenderPolygon` in `src/mapagg.cpp` fill it, a hatch symbol hatches
it, a pixmap symbol fills it with its image tiled, with or without a `COLOR`, and a vector symbol
with the symbol tiled ([`symbol.md`](symbol.md)). The fill and the hatch go through the gamma of
MapServer's AGG output format: a pixel covered by at least 0.75 of the polygon is filled fully,
one covered less in proportion, so that edges come out darker than their coverage; a symbol's
fill, a tile's, and a line do not. The gamma is MapServer's default of 0.75:
`FORMATOPTION "GAMMA=…"` of the output format and `PROCESSING "GAMMA=…"` of a layer are not
carried yet.

**Repeated directives.** A later directive replaces an earlier one, but for a binding:
`loadStyle` never frees a property's binding when a later directive gives it a number, and
`bindStyle` in `src/maputil.c` draws the binding, so `WIDTH [w] WIDTH 3` is bound to `w`. Of
`SIZE`, a later directive frees only an expression, which `bindStyle` evaluates after the binding:
`SIZE [a] SIZE ([b] + 1)` is the expression, `SIZE [a] SIZE ([b] + 1) SIZE 5` the binding `a`.
`OFFSET` and `POLAROFFSET` keep the binding of each of their two numbers so, and a later `OFFSET`
replaces a line offset of −99 or −999 ([`offset.md`](offset.md)).
