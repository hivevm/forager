// The tests pin the behaviour of MapServer's bindStyle, src/maputil.c, loadStyle, src/mapfile.c,
// and aggCompositeRasterBufferNoPixman, src/mapagg.cpp, among the functions they name, of the
// release pinned in scripts/fetch-msautotest.sh.
// Copyright (c) 1996-2005 Regents of the University of Minnesota.
// Copyright (c) 1996-2007 Regents of the University of Minnesota (src/mapagg.cpp).
// Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
// associated documentation files (the "Software"), to deal in the Software without restriction,
// including without limitation the rights to use, copy, modify, merge, publish, distribute,
// sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions: The above copyright notice and this
// permission notice shall be included in all copies of this Software or works derived from this
// Software. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
// INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE
// AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
// DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

//! The class that draws each feature, the layer's filter, and the properties bound to each
//! feature, through the engine's display list (IR-expressions-evaluated-as-mapserver).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use forager_adapter_geojson::GeoJsonSource;
use forager_engine::{Rendered, render};
use forager_render::{DisplayItem, Draw, DrawOp, Renderer, RgbaImage};
use forager_style_ir::{
    Bound, Class, Expr, Extent, Layer, LayerStatus, Map, Op, RenderMode, Rgba, Style, Symbol,
    SymbolKind, SymbolRef,
};

const RED: Rgba = Rgba::opaque(255, 0, 0);
const GREEN: Rgba = Rgba::opaque(0, 255, 0);
const BLUE: Rgba = Rgba::opaque(0, 0, 255);

/// A renderer that keeps what it is asked to draw.
#[derive(Clone, Default)]
struct Recorder(Rc<RefCell<Vec<DisplayItem>>>);

impl Draw for Recorder {
    fn draw(&mut self, item: &DisplayItem) {
        self.0.borrow_mut().push(item.clone());
    }
}

/// A layer's items are recorded as if drawn onto the map.
impl Renderer for Recorder {
    type Layer<'a> = &'a mut Self;

    fn begin(&mut self, _: u32, _: u32, _: Rgba) {}

    fn layer(&mut self, _: u8) -> &mut Self {
        self
    }

    fn finish(self) -> RgbaImage {
        RgbaImage {
            width: 0,
            height: 0,
            pixels: Vec::new(),
        }
    }
}

fn layer(mode: RenderMode, filter: Option<Expr>, classes: Vec<Class>) -> Layer {
    Layer {
        name: Some("data".into()),
        render_mode: Some(mode),
        status: Some(LayerStatus::On),
        filter,
        classes,
        ..Layer::default()
    }
}

fn class(expression: Option<Expr>, styles: Vec<Style>) -> Class {
    Class {
        expression,
        styles,
        ..Class::default()
    }
}

fn filled(color: Rgba, size: f64) -> Style {
    Style {
        color: Some(Bound::Value(color)),
        size: Some(Bound::Value(size)),
        ..Style::default()
    }
}

/// A point at x = 10, 20, … for each property object, in order.
fn points(properties: &[&str]) -> String {
    let features: Vec<String> = properties
        .iter()
        .enumerate()
        .map(|(i, p)| {
            format!(
                r#"{{"type": "Feature", "properties": {p},
                    "geometry": {{"type": "Point", "coordinates": [{}, 50]}}}}"#,
                10 * (i + 1)
            )
        })
        .collect();
    format!(
        r#"{{"type": "FeatureCollection", "features": [{}]}}"#,
        features.join(",")
    )
}

fn draw(layer: Layer, geojson: &str) -> (Vec<DisplayItem>, Rendered) {
    draw_with_symbols(layer, geojson, Vec::new())
}

/// [`draw`] with the map's `symbols`.
fn draw_with_symbols(
    layer: Layer,
    geojson: &str,
    symbols: Vec<Symbol>,
) -> (Vec<DisplayItem>, Rendered) {
    let map = Map {
        extent: Some(Extent {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 100.0,
            max_y: 100.0,
        }),
        size: Some([101, 101]),
        layers: vec![layer],
        symbols,
        ..Map::default()
    };
    let sources: BTreeMap<String, GeoJsonSource> =
        [("data".to_owned(), GeoJsonSource::parse(geojson).unwrap())].into();
    let recorder = Recorder::default();
    let rendered = forager_ports::poll_once(render(&map, &sources, recorder.clone())).unwrap();
    let items = recorder.0.borrow().clone();
    (items, rendered)
}

/// Each feature's fills: its place in the source from 1, the colour, and the width of the square.
fn fills(items: &[DisplayItem]) -> Vec<(u64, Rgba, f64)> {
    items
        .iter()
        .filter_map(|item| match &item.op {
            DrawOp::Fill { rings, color, .. } => {
                let xs = rings[0].iter().map(|p| p.x);
                let width = xs.clone().fold(f64::MIN, f64::max) - xs.fold(f64::MAX, f64::min);
                Some((item.feature_id.unwrap() + 1, *color, width))
            }
            DrawOp::Stroke { .. }
            | DrawOp::Hatch(_)
            | DrawOp::Glyphs { .. }
            | DrawOp::Pixmap { .. }
            | DrawOp::ResampledPixmap { .. }
            | DrawOp::TiledFill { .. }
            | DrawOp::BrushedLine { .. } => None,
        })
        .collect()
}

fn number(name: &str) -> Expr {
    Expr::call(Op::ToNumber, vec![Expr::property(name)])
}

fn text(name: &str) -> Expr {
    Expr::call(Op::ToString, vec![Expr::property(name)])
}

#[test]
fn each_feature_is_drawn_with_the_first_class_that_matches() {
    // Verifies: IR-expressions-evaluated-as-mapserver
    let classes = vec![
        class(
            Some(Expr::call(Op::Gt, vec![number("n"), Expr::Number(1.0)])),
            vec![filled(RED, 2.0)],
        ),
        class(
            Some(Expr::call(
                Op::RegexpLike,
                vec![text("name"), "^r".into(), "i".into()],
            )),
            vec![filled(GREEN, 4.0)],
        ),
        class(
            Some(Expr::call(
                Op::In,
                vec![text("name"), Expr::List(vec!["lake".into(), "sea".into()])],
            )),
            vec![filled(BLUE, 6.0)],
        ),
    ];
    let geojson = points(&[
        r#"{"n": 2, "name": "Road"}"#,
        r#"{"n": "1", "name": "Road"}"#,
        r#"{"N": 0, "NAME": "sea"}"#,
        r#"{"n": 0, "name": "field"}"#,
    ]);
    let (items, rendered) = draw(layer(RenderMode::Point, None, classes), &geojson);
    // The first matches the first class and the second as well, the third the third class by
    // its names in another case, and the fourth no class: it is not drawn.
    assert_eq!(
        fills(&items),
        vec![(1, RED, 2.0), (2, GREEN, 4.0), (3, BLUE, 6.0)]
    );
    assert!(
        rendered.diagnostics.is_empty(),
        "{:?}",
        rendered.diagnostics
    );
}

#[test]
fn a_class_without_an_expression_draws_every_feature_that_reaches_it() {
    let classes = vec![
        class(Some(Expr::Bool(false)), vec![filled(RED, 2.0)]),
        class(None, vec![filled(GREEN, 2.0)]),
    ];
    let (items, _) = draw(
        layer(RenderMode::Point, None, classes),
        &points(&["{}", "{}"]),
    );
    assert_eq!(fills(&items), vec![(1, GREEN, 2.0), (2, GREEN, 2.0)]);
}

#[test]
fn features_that_fail_the_layer_s_filter_are_not_drawn() {
    // Verifies: IR-expressions-evaluated-as-mapserver
    let filter = Expr::call(
        Op::Eq,
        vec![
            Expr::call(Op::CaseI, vec![text("kind")]),
            Expr::call(Op::CaseI, vec!["road".into()]),
        ],
    );
    let classes = vec![class(None, vec![filled(RED, 2.0)])];
    let geojson = points(&[r#"{"kind": "ROAD"}"#, r#"{"kind": "river"}"#, "{}"]);
    let (items, _) = draw(layer(RenderMode::Point, Some(filter), classes), &geojson);
    assert_eq!(fills(&items), vec![(1, RED, 2.0)]);
}

#[test]
fn bound_and_computed_sizes_and_colours_are_each_feature_s_own() {
    // Verifies: IR-expressions-evaluated-as-mapserver
    let bound = Style {
        color: Some(Bound::Binding {
            binding: "color".into(),
        }),
        size: Some(Bound::Binding {
            binding: "size".into(),
        }),
        ..Style::default()
    };
    // SIZE ([size] * 2), as the frontend writes msEvalDoubleExpression; COLOR by an expression.
    let computed = Style {
        color: Some(Bound::Expr(Expr::call(
            Op::Concat,
            vec!["0 ".into(), text("green"), " 0".into()],
        ))),
        size: Some(Bound::Expr(Expr::call(
            Op::ToNumber,
            vec![Expr::call(
                Op::Tostring,
                vec![
                    Expr::call(Op::Mul, vec![number("size"), Expr::Number(2.0)]),
                    "%g".into(),
                ],
            )],
        ))),
        ..Style::default()
    };
    let classes = vec![class(None, vec![bound, computed])];
    let geojson = points(&[
        r##"{"size": 4, "color": "#ff0000", "green": "255"}"##,
        r##"{"size": "", "color": "0 0 255", "green": "128"}"##,
    ]);
    let (items, _) = draw(layer(RenderMode::Point, None, classes), &geojson);
    assert_eq!(
        fills(&items),
        vec![
            (1, RED, 4.0),
            (1, GREEN, 8.0),
            // An empty size binds 1, as bindStyle sets it before it reads the value; the
            // expression reads it as 0.
            (2, BLUE, 1.0),
            (2, Rgba::opaque(0, 128, 0), 0.0),
        ]
    );
}

#[test]
fn a_symbol_named_in_other_case_is_found_by_a_binding_and_by_a_name() {
    // msGetSymbolIndex's match (forager_style_ir::c::ms_get_symbol_index): a `SYMBOL [kind]`
    // bound to `pin` or `PIN` and a style document's `"symbol": "pIN"` find the symbol `Pin`, a
    // filled box 2 wide and 4 high, so 4 wide at size 8. `pín`, whose `í` the C locale does not
    // fold, names none, and the binding takes the default symbol, the square of side 8.
    let pin = Symbol {
        name: Some("Pin".to_owned()),
        kind: SymbolKind::Vector,
        paths: vec![vec![[0.0, 0.0], [2.0, 0.0], [2.0, 4.0], [0.0, 4.0]]],
        extent: Some([2.0, 4.0]),
        filled: true,
        anchor_point: None,
        character: None,
        font: None,
        image: None,
        transparent: None,
        span: None,
    };
    let bound = Style {
        symbol: Some(Bound::Binding {
            binding: "kind".into(),
        }),
        ..filled(RED, 8.0)
    };
    let named = Style {
        symbol: Some(Bound::Value(SymbolRef::Name("pIN".to_owned()))),
        ..filled(GREEN, 8.0)
    };
    let classes = vec![class(None, vec![bound, named])];
    let geojson = points(&[
        r#"{"kind": "pin"}"#,
        r#"{"kind": "PIN"}"#,
        r#"{"kind": "pín"}"#,
    ]);
    let (items, rendered) =
        draw_with_symbols(layer(RenderMode::Point, None, classes), &geojson, vec![pin]);
    assert!(
        rendered.diagnostics.is_empty(),
        "{:?}",
        rendered.diagnostics
    );
    assert_eq!(
        fills(&items),
        vec![
            (1, RED, 4.0),
            (1, GREEN, 4.0),
            (2, RED, 4.0),
            (2, GREEN, 4.0),
            (3, RED, 8.0),
            (3, GREEN, 4.0),
        ]
    );
}

#[test]
fn a_line_layer_draws_cached_styles_after_every_feature_whatever_its_class() {
    // msDrawVectorLayer: a feature of a class of several styles draws its first at once and the
    // rest after every feature; one of a single style draws at once.
    let line = |color| Style {
        color: Some(Bound::Value(color)),
        ..Style::default()
    };
    let classes = vec![
        class(
            Some(Expr::call(Op::Eq, vec![text("k"), "a".into()])),
            vec![line(RED), line(GREEN)],
        ),
        class(None, vec![line(BLUE)]),
    ];
    let geojson = r#"{"type": "FeatureCollection", "features": [
        {"type": "Feature", "properties": {"k": "a"},
         "geometry": {"type": "LineString", "coordinates": [[0, 10], [100, 10]]}},
        {"type": "Feature", "properties": {"k": "b"},
         "geometry": {"type": "LineString", "coordinates": [[0, 20], [100, 20]]}}]}"#;
    let (items, _) = draw(layer(RenderMode::Line, None, classes), geojson);
    let strokes: Vec<(u64, Rgba)> = items
        .iter()
        .filter_map(|item| match &item.op {
            DrawOp::Stroke { color, .. } => Some((item.feature_id.unwrap() + 1, *color)),
            DrawOp::Fill { .. }
            | DrawOp::Hatch(_)
            | DrawOp::Glyphs { .. }
            | DrawOp::Pixmap { .. }
            | DrawOp::ResampledPixmap { .. }
            | DrawOp::TiledFill { .. }
            | DrawOp::BrushedLine { .. } => None,
        })
        .collect();
    assert_eq!(strokes, vec![(1, RED), (2, BLUE), (1, GREEN)]);
}

#[test]
fn a_pattern_the_crate_cannot_match_is_reported_once_per_render() {
    // Verifies: IR-expressions-evaluated-as-mapserver
    let classes = vec![
        class(
            Some(Expr::call(
                Op::RegexpLike,
                vec![text("name"), "(a)\\1".into(), "".into()],
            )),
            vec![filled(RED, 2.0)],
        ),
        class(None, vec![filled(GREEN, 2.0)]),
    ];
    let geojson = points(&[r#"{"name": "aa"}"#, r#"{"name": "b"}"#]);
    let (items, rendered) = draw(layer(RenderMode::Point, None, classes), &geojson);
    // The class never matches, so each feature falls to the next.
    assert_eq!(fills(&items), vec![(1, GREEN, 2.0), (2, GREEN, 2.0)]);
    let codes: Vec<_> = rendered
        .diagnostics
        .iter()
        .map(|d| d.code.as_str())
        .collect();
    assert_eq!(codes, ["pattern-unsupported"]);
    assert!(rendered.diagnostics[0].message.contains("class 1"));
    assert!(rendered.diagnostics[0].message.contains("a back-reference"));
}

#[test]
fn a_computed_pattern_is_quoted_at_most_64_characters_long() {
    // Verifies: Q-9
    // A pattern computed from a feature's property may be as long as a text the expression reads;
    // each layer reports it once, quoting only its start.
    let pattern = format!("é{}", "a".repeat(1 << 20));
    let computed = Expr::call(
        Op::RegexpLike,
        vec![text("name"), text("pattern"), "".into()],
    );
    let geojson = points(&[&format!(r#"{{"name": "a", "pattern": "{pattern}"}}"#)]);
    let layers = 100;
    let map = Map {
        extent: Some(Extent {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 100.0,
            max_y: 100.0,
        }),
        size: Some([101, 101]),
        layers: vec![
            layer(
                RenderMode::Point,
                None,
                vec![class(Some(computed), vec![filled(RED, 2.0)])]
            );
            layers
        ],
        ..Map::default()
    };
    let sources: BTreeMap<String, GeoJsonSource> =
        [("data".to_owned(), GeoJsonSource::parse(&geojson).unwrap())].into();
    let rendered = forager_ports::poll_once(render(&map, &sources, Recorder::default())).unwrap();
    let expected = format!(
        "layer `data`: the pattern `é{}\u{2026}` ({} characters) of its class 1 uses a pattern \
         past 65536 bytes, which Forager cannot match as MapServer does; the expression that \
         holds it never matches",
        "a".repeat(63),
        (1 << 20) + 1
    );
    assert_eq!(rendered.diagnostics.len(), layers);
    for diagnostic in &rendered.diagnostics {
        assert_eq!(diagnostic.code, "pattern-unsupported");
        assert_eq!(diagnostic.message, expected);
    }
    // A short pattern is quoted whole.
    let short = Expr::call(
        Op::RegexpLike,
        vec![text("name"), text("pattern"), "".into()],
    );
    let geojson = points(&[r#"{"name": "a", "pattern": "(a)\\1"}"#]);
    let (_, rendered) = draw(
        layer(
            RenderMode::Point,
            None,
            vec![class(Some(short), vec![filled(RED, 2.0)])],
        ),
        &geojson,
    );
    let messages: Vec<_> = rendered.diagnostics.iter().map(|d| &d.message).collect();
    assert_eq!(
        messages,
        [
            "layer `data`: the pattern `(a)\\1` of its class 1 uses a back-reference, which \
             Forager cannot match as MapServer does; the expression that holds it never matches"
        ]
    );
}

#[test]
fn a_property_no_feature_has_reads_as_empty_and_the_layer_draws() {
    // MapServer reads "" for a field of the source's schema a feature has no value for; without a
    // schema, Forager reads every name a feature lacks so, whatever the features in view hold.
    let classes = vec![
        class(
            Some(Expr::call(Op::Eq, vec![text("nowhere"), "x".into()])),
            vec![filled(RED, 2.0)],
        ),
        class(None, vec![filled(GREEN, 2.0)]),
    ];
    let (items, rendered) = draw(
        layer(RenderMode::Point, None, classes),
        &points(&[r#"{"name": "a"}"#]),
    );
    assert_eq!(fills(&items), vec![(1, GREEN, 2.0)]);
    assert!(
        rendered.diagnostics.is_empty(),
        "{:?}",
        rendered.diagnostics
    );
}

/// The scale of [`draw`]'s map: 100 metres over 100 pixel steps at 72 dpi.
const SCALE: f64 = 100.0 / (100.0 / (72.0 * 39.3701));

#[test]
fn a_class_outside_its_scale_range_draws_no_feature() {
    // msShapeGetNextClass skips a class msScaleInBounds puts out of the map's scale.
    let ranged = |min: Option<f64>, max: Option<f64>, color| Class {
        min_scale_denom: min,
        max_scale_denom: max,
        ..class(None, vec![filled(color, 2.0)])
    };
    let classes = vec![
        ranged(None, Some(SCALE - 1.0), RED),
        ranged(Some(SCALE + 1.0), None, BLUE),
        ranged(Some(SCALE - 1.0), Some(SCALE + 1.0), GREEN),
    ];
    let (items, _) = draw(layer(RenderMode::Point, None, classes), &points(&["{}"]));
    assert_eq!(fills(&items), vec![(1, GREEN, 2.0)]);
}

#[test]
fn a_class_range_holds_its_minimum_and_not_its_maximum() {
    // msScaleInBounds: excluded at MAXSCALEDENOM, included at MINSCALEDENOM.
    let ranged = |min: Option<f64>, max: Option<f64>, color| Class {
        min_scale_denom: min,
        max_scale_denom: max,
        ..class(None, vec![filled(color, 2.0)])
    };
    let classes = vec![
        ranged(None, Some(SCALE), RED),
        ranged(Some(SCALE), None, GREEN),
    ];
    let (items, _) = draw(layer(RenderMode::Point, None, classes), &points(&["{}"]));
    assert_eq!(fills(&items), vec![(1, GREEN, 2.0)]);
}

#[test]
fn a_layer_outside_its_scale_range_draws_nothing() {
    // msLayerIsVisible: a layer past its MAXSCALEDENOM, or at its MINSCALEDENOM, is skipped.
    let one = || vec![class(None, vec![filled(RED, 2.0)])];
    for (min, max) in [(None, Some(SCALE - 1.0)), (Some(SCALE), None)] {
        let layer = Layer {
            min_scale_denom: min,
            max_scale_denom: max,
            ..layer(RenderMode::Point, None, one())
        };
        let (items, _) = draw(layer, &points(&["{}"]));
        assert!(items.is_empty(), "{min:?} {max:?}");
    }
    // At its MAXSCALEDENOM a layer draws.
    let at_max = Layer {
        max_scale_denom: Some(SCALE),
        ..layer(RenderMode::Point, None, one())
    };
    assert_eq!(
        fills(&draw(at_max, &points(&["{}"])).0),
        vec![(1, RED, 2.0)]
    );
}

#[test]
fn a_layer_whose_only_class_is_out_of_scale_is_skipped() {
    // msLayerIsVisible skips a layer when no class passes its own check: the scale on the only
    // class's MINSCALEDENOM fails it, where msScaleInBounds would admit it.
    let classes = vec![Class {
        min_scale_denom: Some(SCALE),
        ..class(None, vec![filled(RED, 2.0)])
    }];
    let (items, _) = draw(layer(RenderMode::Point, None, classes), &points(&["{}"]));
    assert!(items.is_empty());
}

#[test]
fn a_style_outside_its_scale_range_draws_nothing() {
    let out = Style {
        max_scale_denom: Some(SCALE - 1.0),
        ..filled(RED, 2.0)
    };
    let classes = vec![class(None, vec![out, filled(GREEN, 2.0)])];
    let (items, _) = draw(layer(RenderMode::Point, None, classes), &points(&["{}"]));
    assert_eq!(fills(&items), vec![(1, GREEN, 2.0)]);
}

#[test]
fn a_line_class_whose_outline_width_is_bound_is_cached_whatever_its_value() {
    // msDrawVectorLayer caches a class whose one style binds OUTLINEWIDTH, even where a feature
    // binds 0: the second feature's line of the first layer then draws after the third's.
    let bound = Style {
        color: Some(Bound::Value(RED)),
        outline_width: Some(Bound::Binding {
            binding: "w".into(),
        }),
        ..Style::default()
    };
    let classes = vec![
        class(
            Some(Expr::call(Op::Eq, vec![text("k"), "a".into()])),
            vec![bound],
        ),
        class(
            None,
            vec![Style {
                color: Some(Bound::Value(BLUE)),
                ..Style::default()
            }],
        ),
    ];
    let geojson = r#"{"type": "FeatureCollection", "features": [
        {"type": "Feature", "properties": {"k": "a", "w": "0"},
         "geometry": {"type": "LineString", "coordinates": [[0, 10], [100, 10]]}},
        {"type": "Feature", "properties": {"k": "b"},
         "geometry": {"type": "LineString", "coordinates": [[0, 20], [100, 20]]}}]}"#;
    let (items, _) = draw(layer(RenderMode::Line, None, classes), geojson);
    let strokes: Vec<(u64, Rgba)> = items
        .iter()
        .filter_map(|item| match &item.op {
            DrawOp::Stroke { color, .. } => Some((item.feature_id.unwrap() + 1, *color)),
            DrawOp::Fill { .. }
            | DrawOp::Hatch(_)
            | DrawOp::Glyphs { .. }
            | DrawOp::Pixmap { .. }
            | DrawOp::ResampledPixmap { .. }
            | DrawOp::TiledFill { .. }
            | DrawOp::BrushedLine { .. } => None,
        })
        .collect();
    // The cached feature draws its first pass at once, then its line after every feature.
    assert_eq!(strokes, vec![(1, RED), (2, BLUE), (1, RED)]);
}

#[test]
fn a_pattern_of_a_style_s_expression_is_reported_once_per_render() {
    // Verifies: IR-expressions-evaluated-as-mapserver
    let size = Expr::call(
        Op::ToNumber,
        vec![Expr::call(
            Op::Concat,
            vec![
                Expr::call(
                    Op::ToString,
                    vec![Expr::call(
                        Op::RegexpLike,
                        vec![text("name"), "a++".into(), "".into()],
                    )],
                ),
                "".into(),
            ],
        )],
    );
    let style = Style {
        size: Some(Bound::Expr(size)),
        ..filled(RED, 2.0)
    };
    let classes = vec![class(None, vec![style])];
    let geojson = points(&[r#"{"name": "a"}"#, r#"{"name": "b"}"#]);
    let (items, rendered) = draw(layer(RenderMode::Point, None, classes), &geojson);
    // The size that fails is 0, as msEvalDoubleExpression gives it.
    assert_eq!(fills(&items), vec![(1, RED, 0.0), (2, RED, 0.0)]);
    let codes: Vec<_> = rendered
        .diagnostics
        .iter()
        .map(|d| d.code.as_str())
        .collect();
    assert_eq!(codes, ["pattern-unsupported"]);
    assert!(
        rendered.diagnostics[0]
            .message
            .contains("style 1 of its class 1")
    );
}

#[test]
fn a_text_past_the_limit_is_reported_and_its_class_never_matches() {
    // Verifies: Q-9
    let long = "x".repeat(forager_expr::MAX_TEXT_BYTES / 4 + 1);
    let four = Expr::call(Op::Concat, vec![text("a"), text("a"), text("a"), text("a")]);
    let classes = vec![
        class(
            Some(Expr::call(Op::Eq, vec![four, "".into()])),
            vec![filled(RED, 2.0)],
        ),
        class(None, vec![filled(GREEN, 2.0)]),
    ];
    let geojson = points(&[
        &format!(r#"{{"a": "{long}"}}"#),
        &format!(r#"{{"a": "{long}"}}"#),
    ]);
    let (items, rendered) = draw(layer(RenderMode::Point, None, classes), &geojson);
    assert_eq!(fills(&items), vec![(1, GREEN, 2.0), (2, GREEN, 2.0)]);
    let codes: Vec<_> = rendered
        .diagnostics
        .iter()
        .map(|d| d.code.as_str())
        .collect();
    assert_eq!(codes, ["text-too-long"]);
}

/// What a [`LayerRecorder`] is asked to draw: an item onto the map, or a layer of its own.
#[derive(Clone, Debug, PartialEq)]
enum Recorded {
    Item(DisplayItem),
    Layer {
        opacity: u8,
        items: Vec<DisplayItem>,
    },
}

/// A renderer that keeps the items and the layers it is asked to draw, in order.
#[derive(Clone, Default)]
struct LayerRecorder(Rc<RefCell<Vec<Recorded>>>);

/// A layer of a [`LayerRecorder`]: it keeps its items in the layer it recorded last.
struct RecordedLayer<'a>(&'a LayerRecorder);

impl Draw for RecordedLayer<'_> {
    fn draw(&mut self, item: &DisplayItem) {
        match self.0.0.borrow_mut().last_mut() {
            Some(Recorded::Layer { items, .. }) => items.push(item.clone()),
            _ => unreachable!("a layer is recorded when it begins"),
        }
    }
}

impl Draw for LayerRecorder {
    fn draw(&mut self, item: &DisplayItem) {
        self.0.borrow_mut().push(Recorded::Item(item.clone()));
    }
}

impl Renderer for LayerRecorder {
    type Layer<'a> = RecordedLayer<'a>;

    fn begin(&mut self, _: u32, _: u32, _: Rgba) {}

    fn layer(&mut self, opacity: u8) -> RecordedLayer<'_> {
        self.0.borrow_mut().push(Recorded::Layer {
            opacity,
            items: Vec::new(),
        });
        RecordedLayer(self)
    }

    fn finish(self) -> RgbaImage {
        RgbaImage {
            width: 0,
            height: 0,
            pixels: Vec::new(),
        }
    }
}

fn record_layers(layer: Layer, geojson: &str) -> Vec<Recorded> {
    let map = Map {
        extent: Some(Extent {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 100.0,
            max_y: 100.0,
        }),
        size: Some([101, 101]),
        layers: vec![layer],
        ..Map::default()
    };
    let sources: BTreeMap<String, GeoJsonSource> =
        [("data".to_owned(), GeoJsonSource::parse(geojson).unwrap())].into();
    let recorder = LayerRecorder::default();
    forager_ports::poll_once(render(&map, &sources, recorder.clone())).unwrap();
    recorder.0.borrow().clone()
}

#[test]
fn a_layer_with_an_opacity_is_recorded_with_its_items_and_its_opacity() {
    let classes = vec![class(None, vec![filled(RED, 2.0)])];
    let mut half = layer(RenderMode::Point, None, classes);
    half.opacity = Some(50.0);
    let recorded = record_layers(half, &points(&["{}", "{}"]));
    // One layer, laid over at MS_NINT(50 × 2.55) = 127, holding both features' squares.
    let [Recorded::Layer { opacity, items }] = recorded.as_slice() else {
        panic!("expected one layer, got {recorded:?}");
    };
    assert_eq!(*opacity, 127);
    assert_eq!(fills(items), vec![(1, RED, 2.0), (2, RED, 2.0)]);
}

#[test]
fn a_layer_without_an_opacity_is_recorded_as_items_onto_the_map() {
    let classes = vec![class(None, vec![filled(RED, 2.0)])];
    let recorded = record_layers(
        layer(RenderMode::Point, None, classes),
        &points(&["{}", "{}"]),
    );
    let items: Vec<DisplayItem> = recorded
        .iter()
        .map(|r| match r {
            Recorded::Item(item) => item.clone(),
            Recorded::Layer { .. } => panic!("expected no layer, got {r:?}"),
        })
        .collect();
    assert_eq!(fills(&items), vec![(1, RED, 2.0), (2, RED, 2.0)]);
}

#[test]
fn an_opacity_past_an_int_is_rounded_as_ms_nint_rounds_at_the_pin() {
    // Verifies: IR-style-ir-holds-c-ports
    // bindIntegerAttribute stores MS_NINT(atof("3e9")), lrint's long 3000000000, in an int, which
    // keeps its low 32 bits: -1294967296, below 100, so bindStyle sets the alpha to
    // MS_NINT(-1294967296 × 2.55), -3302166605, whose low bits are 992800691, 179 in a byte.
    let style = Style {
        opacity: Some(Bound::Binding {
            binding: "op".into(),
        }),
        ..filled(RED, 2.0)
    };
    let classes = vec![class(None, vec![style])];
    let geojson = points(&[r#"{"op": "3e9"}"#, r#"{"op": "1e19"}"#]);
    let (items, _) = draw(layer(RenderMode::Point, None, classes), &geojson);
    // Past a long, lrint gives LONG_MIN, whose low bits are 0: no opacity, an alpha of 0.
    assert_eq!(
        fills(&items),
        vec![
            (1, Rgba { a: 179, ..RED }, 2.0),
            (2, Rgba { a: 0, ..RED }, 2.0),
        ]
    );
}

#[test]
fn a_style_s_opacity_of_100_4_or_of_minus_1_gives_the_alpha_bind_style_gives() {
    // Verifies: IR-style-ir-holds-c-ports
    // bindIntegerAttribute stores MS_NINT(100.4) = 100, not below 100, so the colour keeps its
    // alpha; MS_NINT(-1) = -1 is, and bindStyle sets the alpha MS_NINT(-1 × 2.55) = -3, which
    // AGG's int8u keeps as 253 (src/maputil.c:80-86, 268-274).
    let bound = Style {
        opacity: Some(Bound::Binding {
            binding: "op".into(),
        }),
        ..filled(RED, 2.0)
    };
    let classes = vec![class(None, vec![bound])];
    let geojson = points(&[r#"{"op": "100.4"}"#, r#"{"op": "-1"}"#]);
    let (items, _) = draw(layer(RenderMode::Point, None, classes), &geojson);
    assert_eq!(
        fills(&items),
        vec![(1, RED, 2.0), (2, Rgba { a: 253, ..RED }, 2.0)]
    );
    // A style document's number is rounded as a bound one is.
    for (opacity, alpha) in [(100.4, 255), (-1.0, 253)] {
        let style = Style {
            opacity: Some(Bound::Value(opacity)),
            ..filled(RED, 2.0)
        };
        let classes = vec![class(None, vec![style])];
        let (items, _) = draw(layer(RenderMode::Point, None, classes), &points(&["{}"]));
        assert_eq!(
            fills(&items),
            vec![(1, Rgba { a: alpha, ..RED }, 2.0)],
            "{opacity}"
        );
    }
}

#[test]
fn a_layer_s_opacity_of_100_4_or_of_minus_1_is_laid_over_as_mapserver_lays_it() {
    // Verifies: IR-style-ir-holds-c-ports
    // A layer's opacity, cast to an `int` and bounded to 0 to 100 as a mapfile's must be: 100.4
    // is 100, laid over at MS_NINT(100 × 2.55) = 255 (src/mapagg.cpp:1389-1395); 99.6 is 99, at
    // MS_NINT(252.45) = 252; -1 is 0, a layer msDrawLayer skips.
    for (opacity, laid) in [(100.4, Some(255)), (99.6, Some(252)), (-1.0, None)] {
        let classes = vec![class(None, vec![filled(RED, 2.0)])];
        let mut drawn = layer(RenderMode::Point, None, classes);
        drawn.opacity = Some(opacity);
        let recorded = record_layers(drawn, &points(&["{}"]));
        let alpha = match recorded.as_slice() {
            [Recorded::Layer { opacity, .. }] => Some(*opacity),
            [] => None,
            _ => panic!("expected one layer or none, got {recorded:?}"),
        };
        assert_eq!(alpha, laid, "{opacity}");
    }
}

#[test]
fn maxfeatures_counts_the_features_once_their_class_is_found() {
    // msDrawVectorLayer finds a feature's class first, skipping one of none, and only then counts
    // it against the layer's limit: with a limit of 1, the first feature matches no class and is
    // not counted, and of the next two only the first is drawn. A feature the FILTER leaves out
    // never reaches the count either.
    let classes = || {
        vec![class(
            Some(Expr::call(Op::Gt, vec![number("n"), Expr::Number(1.0)])),
            vec![filled(BLUE, 2.0)],
        )]
    };
    let geojson = points(&[r#"{"n": 1}"#, r#"{"n": 2}"#, r#"{"n": 3}"#]);
    let mut unclassed = layer(RenderMode::Point, None, classes());
    unclassed.max_features = Some(1);
    let (items, rendered) = draw(unclassed, &geojson);
    assert!(
        rendered.diagnostics.is_empty(),
        "{:?}",
        rendered.diagnostics
    );
    let drawn: Vec<u64> = fills(&items).iter().map(|&(id, _, _)| id).collect();
    assert_eq!(drawn, [2], "the first classed feature alone");
    let filter = Expr::call(Op::Gt, vec![number("n"), Expr::Number(1.0)]);
    let mut filtered = layer(
        RenderMode::Point,
        Some(filter),
        vec![class(None, vec![filled(BLUE, 2.0)])],
    );
    filtered.max_features = Some(1);
    let (items, _) = draw(filtered, &geojson);
    let drawn: Vec<u64> = fills(&items).iter().map(|&(id, _, _)| id).collect();
    assert_eq!(drawn, [2], "the first feature the FILTER keeps alone");
}
