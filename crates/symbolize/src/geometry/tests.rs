//! The expected coordinates are GEOS 3.12.1's, the runner's `libgeos-dev` the noise run builds
//! MapServer against: `GEOSSimplify_r` called on the same coordinates, as `msGEOSShape2Geometry`
//! builds them, and printed with 17 significant digits (taken by hand from a local build of the
//! release tarball, 2026-11-15). The lines are those of msautotest's `misc/data/testlines.shp`.

use super::*;

pub(super) fn c(x: f64, y: f64) -> Coord {
    Coord { x, y }
}

pub(super) fn coords(points: &[(f64, f64)]) -> Vec<Coord> {
    points.iter().map(|&(x, y)| c(x, y)).collect()
}

pub(super) fn bits(points: &[Coord]) -> Vec<(u64, u64)> {
    points
        .iter()
        .map(|p| (p.x.to_bits(), p.y.to_bits()))
        .collect()
}

fn area(shell: &[(f64, f64)], holes: &[&[(f64, f64)]]) -> Area {
    Area {
        shell: coords(shell),
        holes: holes.iter().map(|h| coords(h)).collect(),
    }
}

/// A budget that records each charge, and refuses the first past `limit` visits.
#[derive(Default)]
pub(super) struct Recorder {
    pub(super) visits: Vec<usize>,
    pub(super) added: Vec<usize>,
    pub(super) limit: Option<usize>,
}

impl Charge for Recorder {
    type Error = ();

    fn visit(&mut self, points: usize) -> Result<(), ()> {
        self.visits.push(points);
        match self.limit {
            Some(limit) if self.visits.iter().sum::<usize>() > limit => Err(()),
            _ => Ok(()),
        }
    }

    fn add(&mut self, points: usize) -> Result<(), ()> {
        self.added.push(points);
        Ok(())
    }
}

fn line(points: &[(f64, f64)], tolerance: f64) -> Vec<Coord> {
    simplify_line(&coords(points), tolerance, &mut Recorder::default()).unwrap()
}

fn areas(areas: &[Area], tolerance: f64) -> Vec<Area> {
    simplify_areas(areas, tolerance, &mut Recorder::default()).unwrap()
}

/// The three lines of `testlines.shp`, in map units.
pub(super) const TESTLINES: [&[(f64, f64)]; 3] = [
    &[
        (-28.106284293591287, 32.95354302414644),
        (-48.43848871542007, 53.88375345838195),
        (-145.91346873771687, 43.11964523506083),
        (-166.24567315954565, -30.435094290966816),
        (-113.02313805534679, -53.15932276242251),
        (-18.538188095083626, -22.06301011727261),
        (-23.920242206744188, 23.38544682563878),
    ],
    &[
        (31.096310934674868, 15.611368664351305),
        (56.81056946816421, 1.2592243665898124),
        (68.77068971629879, -14.288931955985138),
        (82.52482800165355, -29.83708827856009),
        (100.46500837385541, -33.42512435300046),
        (113.62114064680345, -44.78723858872831),
        (116.6111707088371, -47.179262638355226),
        (159.06959758971485, -55.55134681204943),
        (162.05962765174849, -34.02313036540719),
        (174.01974789988307, -16.082949993205325),
    ],
    &[
        (-134.02785089976587, -25.98630703753902),
        (-58.852932293612994, 28.275288347353268),
        (-41.89618373583416, 18.10123921268596),
    ],
];

/// The same lines in the pixels of `renderers/geomtransform-vertex.map`, 500 by 500 over its
/// extent as msAdjustExtent widens it: x from -170.245673, y down from 173.79891349999997, by a
/// cellsize of 0.6999307034068136.
pub(super) const TESTLINES_PX: [&[(f64, f64)]; 3] = [
    &[
        (203.07637315317842, 201.22759266068576),
        (174.02749113833798, 171.32433176305588),
        (34.76373324366195, 186.70315165326554),
        (5.714851228821556, 291.7917542363646),
        (81.75457179708025, 324.25815178236275),
        (216.74643527780918, 279.8304498773127),
        (209.05702533270437, 214.8976547853165),
    ],
    &[
        (287.65988254933137, 226.00458026157898),
        (324.39817450927654, 246.50967344852518),
        (341.48575216506504, 268.7235244010502),
        (361.1364664692218, 290.9373753535752),
        (386.7678329529045, 296.06364865031173),
        (405.5641683742718, 312.2968474233108),
        (409.83606278821895, 315.71436295446847),
        (470.49696346626797, 327.6756673135204),
        (474.76885788021514, 296.91802753310117),
        (491.85643553600363, 271.28666104941846),
    ],
    &[
        (51.74486834760787, 285.4357146573406),
        (159.14824162477603, 207.9114752993847),
        (183.37456642413727, 222.44727017900146),
    ],
];

#[test]
fn the_case_s_lines_keep_geos_s_points_in_map_units() {
    // Verifies: GEO-own-circle-for-buffer
    // The layer vertex2 of renderers/geomtransform-vertex.map: simplify([shape],25).
    let expected: [&[(f64, f64)]; 3] = [
        &[
            (-28.106284293591287, 32.95354302414644),
            (-145.91346873771687, 43.11964523506083),
            (-166.24567315954565, -30.435094290966816),
            (-113.02313805534679, -53.15932276242251),
            (-18.538188095083626, -22.06301011727261),
            (-23.920242206744188, 23.38544682563878),
        ],
        &[
            (31.096310934674868, 15.611368664351305),
            (116.6111707088371, -47.179262638355226),
            (159.06959758971485, -55.55134681204943),
            (174.01974789988307, -16.082949993205325),
        ],
        &[
            (-134.02785089976587, -25.98630703753902),
            (-41.89618373583416, 18.10123921268596),
        ],
    ];
    for (input, expected) in TESTLINES.iter().zip(expected) {
        assert_eq!(bits(&line(input, 25.0)), bits(&coords(expected)));
    }
}

#[test]
fn the_case_s_lines_keep_geos_s_points_in_pixels() {
    // Verifies: GEO-own-circle-for-buffer
    // The style simplify([shape],10) of renderers/geomtransform-vertex.map, on the lines in pixels.
    let expected: [&[(f64, f64)]; 3] = [
        &[
            (203.07637315317842, 201.22759266068576),
            (174.02749113833798, 171.32433176305588),
            (34.76373324366195, 186.70315165326554),
            (5.714851228821556, 291.7917542363646),
            (81.75457179708025, 324.25815178236275),
            (216.74643527780918, 279.8304498773127),
            (209.05702533270437, 214.8976547853165),
        ],
        &[
            (287.65988254933137, 226.00458026157898),
            (409.83606278821895, 315.71436295446847),
            (470.49696346626797, 327.6756673135204),
            (491.85643553600363, 271.28666104941846),
        ],
        &[
            (51.74486834760787, 285.4357146573406),
            (159.14824162477603, 207.9114752993847),
            (183.37456642413727, 222.44727017900146),
        ],
    ];
    for (input, expected) in TESTLINES_PX.iter().zip(expected) {
        assert_eq!(bits(&line(input, 10.0)), bits(&coords(expected)));
    }
}

#[test]
fn a_ring_loses_its_first_point_where_it_lies_within_the_tolerance_of_its_neighbours() {
    // Verifies: GEO-own-circle-for-buffer
    // GEOS: POLYGON ((0 0, 0 10.5, 10.25 10.75, 10.5 0.25, 0 0)) at 2.
    let input = area(
        &[
            (5.25, 0.5),
            (0.0, 0.0),
            (0.0, 10.5),
            (10.25, 10.75),
            (10.5, 0.25),
            (5.25, 0.5),
        ],
        &[],
    );
    let expected = area(
        &[
            (0.0, 0.0),
            (0.0, 10.5),
            (10.25, 10.75),
            (10.5, 0.25),
            (0.0, 0.0),
        ],
        &[],
    );
    assert_eq!(areas(&[input], 2.0), [expected]);
}

#[test]
fn a_hole_that_collapses_is_removed() {
    // Verifies: GEO-own-circle-for-buffer
    // GEOS: POLYGON ((0 0, 0 100, 100 100, 100 0, 0 0)) at 2.
    let input = area(
        &[
            (0.0, 0.0),
            (0.0, 100.0),
            (100.0, 100.0),
            (100.0, 0.0),
            (0.0, 0.0),
        ],
        &[&[(40.5, 40.0), (41.25, 40.5), (41.0, 41.5), (40.5, 40.0)]],
    );
    let expected = area(
        &[
            (0.0, 0.0),
            (0.0, 100.0),
            (100.0, 100.0),
            (100.0, 0.0),
            (0.0, 0.0),
        ],
        &[],
    );
    assert_eq!(areas(&[input], 2.0), [expected]);
}

#[test]
fn a_shell_that_collapses_leaves_no_polygon() {
    // Verifies: GEO-own-circle-for-buffer
    // GEOS: POLYGON EMPTY at 2, the hole removed with its shell.
    let input = area(
        &[
            (0.0, 0.0),
            (50.0, 1.5),
            (100.0, 0.0),
            (50.0, -1.25),
            (0.0, 0.0),
        ],
        &[&[(20.0, 0.25), (30.0, 0.5), (40.0, 0.25), (20.0, 0.25)]],
    );
    assert_eq!(areas(&[input], 2.0), []);
}

#[test]
fn a_valid_result_is_kept_as_it_is() {
    // Verifies: GEO-own-circle-for-buffer
    // GEOS: POLYGON ((0 0, 0 100, 100 99.75, 100 0, 0 0), (20 20, 40 20, 40 40, 20 40, 20 20)) at
    // 2: the shell's and the hole's slight bends are dropped, and nothing is repaired.
    let input = area(
        &[
            (0.0, 0.0),
            (0.0, 100.0),
            (30.0, 100.5),
            (60.0, 100.0),
            (100.0, 99.75),
            (100.0, 0.0),
            (0.0, 0.0),
        ],
        &[&[
            (20.0, 20.0),
            (40.0, 20.0),
            (40.0, 40.0),
            (30.0, 40.5),
            (20.0, 40.0),
            (20.0, 20.0),
        ]],
    );
    let expected = area(
        &[
            (0.0, 0.0),
            (0.0, 100.0),
            (100.0, 99.75),
            (100.0, 0.0),
            (0.0, 0.0),
        ],
        &[&[
            (20.0, 20.0),
            (40.0, 20.0),
            (40.0, 40.0),
            (20.0, 40.0),
            (20.0, 20.0),
        ]],
    );
    assert_eq!(areas(&[input], 2.0), [expected]);
}

#[test]
fn an_invalid_result_is_repaired_within_a_millionth_of_geos_s() {
    // Verifies: GEO-own-circle-for-buffer
    // At 10 the ring keeps 51.46 30.09, 26.46 46.85, 73.13 65.88, and 59.31 62.82, whose last
    // edge crosses its first: GEOS's buffer of 0 gives POLYGON ((51.460000000000001 30.09,
    // 26.460000000000001 46.850000000000001, 58.625411520418055 59.965658479399089,
    // 51.460000000000001 30.09)), the crossing for a vertex.
    let input = area(
        &[
            (51.46, 30.09),
            (38.76, 34.05),
            (26.46, 46.85),
            (53.93, 64.53),
            (73.13, 65.88),
            (59.31, 62.82),
            (51.46, 30.09),
        ],
        &[],
    );
    let geos = coords(&[
        (51.46, 30.09),
        (26.46, 46.85),
        (58.625411520418055, 59.96565847939909),
    ]);
    let repaired = areas(&[input], 10.0);
    let [Area { shell, holes }] = repaired.as_slice() else {
        panic!("one polygon: {repaired:?}");
    };
    assert!(holes.is_empty());
    assert_eq!(shell.len(), geos.len() + 1, "{shell:?}");
    assert_eq!(shell.first(), shell.last());
    for vertex in &shell[1..] {
        let nearest = geos
            .iter()
            .map(|g| ((g.x - vertex.x).powi(2) + (g.y - vertex.y).powi(2)).sqrt())
            .fold(f64::INFINITY, |a, b| if b < a { b } else { a });
        assert!(nearest < 1e-6, "{vertex:?} is {nearest} from GEOS's");
    }
}

#[test]
fn a_tolerance_of_zero_drops_only_points_on_their_segment() {
    // GEOS's Douglas-Peucker drops a point whose distance is not above 0, where geo's keeps the
    // line as it is: the collinear (5, 0) goes, (15, 1) stays. GEOS: LINESTRING (0 0, 10 0, 15 1,
    // 20 0).
    let input = [
        (0.0, 0.0),
        (5.0, 0.0),
        (10.0, 0.0),
        (15.0, 1.0),
        (20.0, 0.0),
    ];
    assert_eq!(
        line(&input, 0.0),
        coords(&[(0.0, 0.0), (10.0, 0.0), (15.0, 1.0), (20.0, 0.0)])
    );
}

#[test]
fn a_tolerance_that_is_no_number_keeps_every_point() {
    // GEOS compares each distance with the tolerance, which is false for a NaN, so it splits every
    // section and keeps each point, where geo's would keep the end points alone. GEOS: LINESTRING
    // (0 0, 5 0, 10 0).
    let input = [(0.0, 0.0), (5.0, 0.0), (10.0, 0.0)];
    assert_eq!(line(&input, f64::NAN), coords(&input));
}

#[test]
fn each_section_is_charged_before_it_is_scanned() {
    // Verifies: Q-9, GEO-own-circle-for-buffer
    // A line of 5 points at 0.5: the whole line's 3 inner points, split at (1, 1), the first of
    // two farthest; then (1, 1) to (4, 0), whose 2 inner points lie equally far, split at the
    // first; then (2, 0) to (4, 0), its 1 inner point. Every point is kept.
    let input = coords(&[(0.0, 0.0), (1.0, 1.0), (2.0, 0.0), (3.0, 1.0), (4.0, 0.0)]);
    let mut recorder = Recorder::default();
    assert_eq!(simplify_line(&input, 0.5, &mut recorder), Ok(input.clone()));
    assert_eq!(recorder.visits, [3, 2, 1]);
    // A budget that refuses the first section stops the scan before it.
    let mut refusing = Recorder {
        limit: Some(2),
        ..Recorder::default()
    };
    assert_eq!(simplify_line(&input, 0.5, &mut refusing), Err(()));
    assert_eq!(refusing.visits, [3]);
}

#[test]
fn equally_far_points_split_at_the_first_as_geos_splits() {
    // Verifies: GEO-own-circle-for-buffer
    // (1, 1) and (2, 1) lie 1 from the segment between the ends: GEOS splits at the first and
    // keeps it, LINESTRING (0 0, 1 1, 3 0) at 0.5, where geo's Simplify keeps (2, 1).
    let input = [(0.0, 0.0), (1.0, 1.0), (2.0, 1.0), (3.0, 0.0)];
    assert_eq!(
        line(&input, 0.5),
        coords(&[(0.0, 0.0), (1.0, 1.0), (3.0, 0.0)])
    );
    // A ring on an integer grid: GEOS gives POLYGON ((9 3, 2 2, 3 7, 5 9, 9 3)) at 2, where the
    // rule of geo's Simplify drops (3, 7).
    let ring = area(
        &[
            (9.0, 3.0),
            (7.0, 2.0),
            (2.0, 2.0),
            (3.0, 7.0),
            (5.0, 9.0),
            (9.0, 3.0),
        ],
        &[],
    );
    let expected = area(
        &[(9.0, 3.0), (2.0, 2.0), (3.0, 7.0), (5.0, 9.0), (9.0, 3.0)],
        &[],
    );
    assert_eq!(areas(&[ring], 2.0), [expected]);
}

/// A zigzag of `n` points whose amplitude shrinks towards its end, so that each section's farthest
/// point lies beside its first end, and a Douglas-Peucker keeps every point, one section deeper
/// for each.
pub(super) fn zigzag(n: u32) -> Vec<Coord> {
    (0..n)
        .map(|i| {
            let amplitude = f64::from(n - i);
            c(
                f64::from(i),
                if i % 2 == 0 { amplitude } else { -amplitude },
            )
        })
        .collect()
}

#[test]
fn a_zigzag_that_keeps_every_point_needs_no_recursion() {
    // Verifies: GEO-own-circle-for-buffer
    // geo's recursive Simplify overflowed a stack of 1 MiB at 4,500 such points. The sections
    // shrink by one point each, so 10,000 points visit 49,985,001 inner points in all.
    let input = zigzag(10_000);
    let mut recorder = Recorder::default();
    assert_eq!(simplify_line(&input, 0.5, &mut recorder), Ok(input));
    assert_eq!(recorder.visits.iter().sum::<usize>(), 49_985_001);
}

#[test]
fn the_points_a_repair_adds_are_charged_as_added() {
    // Verifies: Q-9, GEO-own-circle-for-buffer
    // Two bars that cross, a multipolygon GEOS finds invalid: the union's outline is a cross of 12
    // corners and its closing point, 13 points from the bars' 10, so 3 are added.
    let rectangle = |x0: f64, y0: f64, x1: f64, y1: f64| {
        area(&[(x0, y0), (x0, y1), (x1, y1), (x1, y0), (x0, y0)], &[])
    };
    let bars = [
        rectangle(0.0, 4.0, 20.0, 6.0),
        rectangle(9.0, 0.0, 11.0, 10.0),
    ];
    let mut recorder = Recorder::default();
    let repaired = simplify_areas(&bars, 0.1, &mut recorder).unwrap();
    assert_eq!(repaired.len(), 1, "{repaired:?}");
    assert_eq!(repaired[0].shell.len(), 13, "{repaired:?}");
    assert_eq!(recorder.added, [3]);
}

/// The rings of `text`, `;` between rings, of points `x y` with `,` between them.
fn rings_of(text: &str) -> Vec<Vec<Coord>> {
    text.split(';')
        .map(|ring| {
            ring.split(',')
                .map(|point| {
                    let (x, y) = point.split_once(' ').unwrap();
                    c(x.parse().unwrap(), y.parse().unwrap())
                })
                .collect()
        })
        .collect()
}

/// How far the closed ring `ours` lies from `theirs` at worst, vertex by vertex, where it starts
/// at any of its points and runs either way; `None` where their point counts differ.
fn ring_distance(ours: &[Coord], theirs: &[Coord]) -> Option<f64> {
    if ours.len() != theirs.len() || ours.first() != ours.last() || theirs.first() != theirs.last()
    {
        return None;
    }
    let open = &ours[..ours.len() - 1];
    let n = open.len();
    let distance =
        |p: Coord, q: Coord| ((p.x - q.x) * (p.x - q.x) + (p.y - q.y) * (p.y - q.y)).sqrt();
    let mut best = f64::INFINITY;
    for start in 0..n {
        for forward in [true, false] {
            let at = |k: usize| {
                if forward {
                    open[(start + k) % n]
                } else {
                    open[(start + n - k % n) % n]
                }
            };
            let worst = (0..n)
                .map(|k| distance(at(k), theirs[k]))
                .fold(0.0, |a: f64, b| if b > a { b } else { a });
            if worst < best {
                best = worst;
            }
        }
    }
    Some(best)
}

#[test]
fn the_case_s_polygons_buffer_to_geos_s_rings_within_a_millionth_of_a_pixel() {
    // Verifies: GEO-own-circle-for-buffer
    // The polygons of renderers/polygon-as-line-offset.map in its pixels, buffered by 1 and by -1
    // with 30 segments a quadrant: each ring of GEOS's result has a ring of Forager's of its point
    // count, each vertex within 1e-6 px, whatever point the ring starts at and its direction. The
    // rings of the result are as many as GEOS's.
    let fixture = include_str!("geos-buffer.txt");
    let mut lines = fixture.lines().filter(|line| !line.starts_with('#'));
    let mut compared = 0;
    while let Some(shape) = lines.next() {
        let rings = rings_of(shape.strip_prefix("shape ").unwrap());
        let given = [Area {
            shell: rings[0].clone(),
            holes: rings[1..].to_vec(),
        }];
        for _ in 0..2 {
            let (distance, expected) = lines.next().unwrap().split_once(' ').unwrap();
            let distance: f64 = distance.parse().unwrap();
            let theirs: Vec<Vec<Coord>> = expected.split('|').flat_map(rings_of).collect();
            let ours: Vec<Vec<Coord>> =
                buffer(Buffered::Areas(&given), distance, &mut Recorder::default())
                    .unwrap()
                    .into_iter()
                    .flat_map(|area| std::iter::once(area.shell).chain(area.holes))
                    .collect();
            assert_eq!(ours.len(), theirs.len(), "{distance}: {ours:?}");
            let mut unmatched = ours.clone();
            for ring in &theirs {
                let (at, worst) = unmatched
                    .iter()
                    .enumerate()
                    .filter_map(|(i, mine)| ring_distance(mine, ring).map(|d| (i, d)))
                    .fold((usize::MAX, f64::INFINITY), |best, next| {
                        if next.1 < best.1 { next } else { best }
                    });
                assert!(
                    worst <= 1e-6,
                    "{distance}: GEOS's ring of {} points lies {worst} px from Forager's",
                    ring.len()
                );
                unmatched.remove(at);
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 10, "4 shells and a hole by 1 and by -1");
}

#[test]
fn a_line_buffers_to_geos_s_ring_and_not_at_all_by_a_distance_not_above_0() {
    // Verifies: GEO-own-circle-for-buffer
    // GEOSBuffer_r(LINESTRING (0 0, 10 0, 10 10), 1, 30): 155 coordinates, round caps and the
    // round join outside the corner; a line buffered by 0 or less is GEOS's empty polygon.
    let line = [vec![c(0.0, 0.0), c(10.0, 0.0), c(10.0, 10.0)]];
    let buffered = buffer(Buffered::Lines(&line), 1.0, &mut Recorder::default()).unwrap();
    assert_eq!(buffered.len(), 1);
    assert!(buffered[0].holes.is_empty());
    assert_eq!(buffered[0].shell.len(), 155);
    // GEOS's first three coordinates, which lie on the inner corner and the cap's start.
    for (x, y) in [
        (9.0, 1.0),
        (9.0, 10.0),
        (9.001370465245426, 10.052335956242944),
    ] {
        let p = c(x, y);
        assert!(
            buffered[0]
                .shell
                .iter()
                .any(|q| (q.x - p.x).abs() < 1e-8 && (q.y - p.y).abs() < 1e-8),
            "({x}, {y})"
        );
    }
    for distance in [0.0, -1.0] {
        assert!(
            buffer(Buffered::Lines(&line), distance, &mut Recorder::default())
                .unwrap()
                .is_empty()
        );
    }
}

/// JTS 1.19.0's circle about `(x, y)` of radius `d`, worked from its formula with `libm`: the
/// first point (x + d, y), the vertex `i` at the angle −`i` × 2π/120 for `i` from 1 to 119, and the
/// first point again. No vertex is dropped: each lies apart from the one before it.
fn jts_circle(x: f64, y: f64, d: f64) -> Vec<Coord> {
    let increment = (2.0 * PI) / 120.0;
    let mut ring = vec![c(x + d, y)];
    for i in 1..120 {
        let angle = 0.0 + f64::from(-i) * increment;
        ring.push(c(x + d * libm::cos(angle), y + d * libm::sin(angle)));
    }
    ring.push(c(x + d, y));
    ring
}

#[test]
fn a_point_buffers_to_a_circle_of_120_segments() {
    // Verifies: GEO-own-circle-for-buffer
    // GEOSBuffer_r(POINT (0 0), 1, 30): 121 coordinates, from (1, 0) clockwise, the vertex k at
    // −k × π/60. Forager's circle is JTS's by `libm`, bit for bit, the same on every target, each
    // vertex within 1e-12 of GEOS's; geo's started at (−1, 0) and ran the other way.
    let point = [c(0.0, 0.0)];
    let buffered = buffer(Buffered::Points(&point), 1.0, &mut Recorder::default()).unwrap();
    assert_eq!(buffered.len(), 1);
    assert!(buffered[0].holes.is_empty());
    let shell = &buffered[0].shell;
    assert_eq!(bits(shell), bits(&jts_circle(0.0, 0.0, 1.0)));
    assert_eq!(shell[0], c(1.0, 0.0));
    assert_eq!(shell[120], c(1.0, 0.0));
    for (k, q) in (0..120).zip(shell) {
        let angle = -f64::from(k) * PI / 60.0;
        let p = c(libm::cos(angle), libm::sin(angle));
        assert!(
            (q.x - p.x).abs() < 1e-12 && (q.y - p.y).abs() < 1e-12,
            "the vertex {k}, {q:?}, at {k} × π/60"
        );
    }
    assert!(
        buffer(Buffered::Points(&point), 0.0, &mut Recorder::default())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_point_away_from_the_origin_buffers_to_jts_s_circle_bit_for_bit() {
    // Verifies: GEO-own-circle-for-buffer
    // Each vertex is x + d × cos a and y + d × sin a, `cos` and `sin` from `libm`.
    for (x, y, d) in [
        (100.25, -3.5, 7.3),
        (-2.5e6, 4.75e6, 1250.0),
        (0.1, 0.2, 1e-3),
    ] {
        let point = [c(x, y)];
        let buffered = buffer(Buffered::Points(&point), d, &mut Recorder::default()).unwrap();
        assert_eq!(buffered.len(), 1, "({x}, {y}) by {d}");
        assert_eq!(
            bits(&buffered[0].shell),
            bits(&jts_circle(x, y, d)),
            "({x}, {y}) by {d}"
        );
    }
}

#[test]
fn a_circle_drops_a_vertex_that_rounds_onto_the_one_before_it() {
    // Verifies: GEO-own-circle-for-buffer
    // At (1e9, 1e9) a coordinate's last bit is about 1.2e-7, so the vertices of a circle of 1e-6,
    // some 5.2e-8 apart, round onto one another: JTS's OffsetSegmentString drops a vertex closer
    // than d × 1e-6 to the point before it, and the ring closes on its first point.
    let (x, y, d) = (1e9, 1e9, 1e-6);
    let mut expected = vec![c(x + d, y)];
    for p in jts_circle(x, y, d).into_iter().skip(1).take(119) {
        let last = expected[expected.len() - 1];
        let (dx, dy) = (p.x - last.x, p.y - last.y);
        if (dx * dx + dy * dy).sqrt() >= d * 1e-6 {
            expected.push(p);
        }
    }
    if expected.last() != expected.first() {
        expected.push(expected[0]);
    }
    assert!(expected.len() < 121 && expected.len() >= 4, "{expected:?}");
    let point = [c(x, y)];
    let buffered = buffer(Buffered::Points(&point), d, &mut Recorder::default()).unwrap();
    assert_eq!(buffered.len(), 1);
    assert_eq!(bits(&buffered[0].shell), bits(&expected));
    assert!(
        buffered[0].shell.windows(2).all(|pair| pair[0] != pair[1]),
        "{:?}",
        buffered[0].shell
    );
}

#[test]
fn a_circle_that_rounds_onto_fewer_than_3_places_is_no_polygon() {
    // Verifies: GEO-own-circle-for-buffer
    // At (1e10, 1e10) a last bit is about 1.9e-6: a circle of 1e-7 rounds onto its centre, a ring
    // of one coordinate, which bounds no area and is no ring of a polygon (`Area`).
    let point = [c(1e10, 1e10)];
    assert_eq!(
        buffer(Buffered::Points(&point), 1e-7, &mut Recorder::default()),
        Ok(Vec::new())
    );
    let points = [c(1e10, 1e10), c(2e10, 1e10)];
    assert_eq!(
        buffer(Buffered::Points(&points), 1e-7, &mut Recorder::default()),
        Ok(Vec::new())
    );
}

/// `circles`, geo's polygons of the circles of JTS's formula about `centres` by `d`.
fn circles_of(centres: &[(f64, f64)], d: f64) -> Vec<Polygon> {
    centres
        .iter()
        .map(|&(x, y)| Polygon::new(to_line_string(&jts_circle(x, y, d)), Vec::new()))
        .collect()
}

/// The shells of `areas`, each as its coordinate count and its bounds, `[x, y, x, y]`, and the
/// count of holes across them.
fn shells(areas: &[Area]) -> (Vec<(usize, [f64; 4])>, usize) {
    let shells = areas
        .iter()
        .map(|area| {
            let bounds = area.shell.iter().fold(
                [
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                ],
                |[x0, y0, x1, y1], p| {
                    [
                        ms_min(x0, p.x),
                        ms_min(y0, p.y),
                        ms_max(x1, p.x),
                        ms_max(y1, p.y),
                    ]
                },
            );
            (area.shell.len(), bounds)
        })
        .collect();
    (shells, areas.iter().map(|area| area.holes.len()).sum())
}

#[test]
fn a_multipoint_buffers_to_geo_s_union_of_jts_s_circles() {
    // Verifies: GEO-own-circle-for-buffer
    // geo's MultiPoint buffer merges its circles by unary_union; Forager merges its own circles
    // the same way. The circles of (0, 0) and (1, 0) overlap into one ring from x = -1 to 2 of 161
    // coordinates, as GEOSBuffer_r gives it (`buffer_buffers_the_first_part_of_a_multipoint`);
    // that of (4, 0) stands apart, 121 coordinates. i_overlay's union snaps the circles to its
    // grid, so no vertex keeps the circle's bits, and geo's circle merges to the same result as
    // Forager's: this test holds the composition, not the circle's bits, which the tests of a
    // point's circle above decide.
    let centres = [(0.0, 0.0), (1.0, 0.0), (4.0, 0.0)];
    let points: Vec<Coord> = centres.iter().map(|&(x, y)| c(x, y)).collect();
    let buffered = buffer(Buffered::Points(&points), 1.0, &mut Recorder::default()).unwrap();
    assert_eq!(
        shells(&buffered),
        (
            vec![(161, [-1.0, -1.0, 2.0, 1.0]), (121, [3.0, -1.0, 5.0, 1.0])],
            0
        )
    );
    let expected: Vec<Area> = unary_union(&circles_of(&centres, 1.0))
        .0
        .iter()
        .map(from_polygon)
        .collect();
    assert_eq!(buffered, expected);
}

#[test]
fn a_line_of_equal_points_buffers_to_geo_s_union_of_jts_s_circle() {
    // Verifies: GEO-own-circle-for-buffer
    // geo buffers a line whose points are all equal as a point: its circles merged by unary_union,
    // joined by union to the stroke of the other lines, empty where there are none. Forager joins
    // its own circles the same way. The line of one place at (2, 3) alone is one ring of 121
    // coordinates from (1, 2) to (3, 4); beside the line from (5, 0) to (8, 0), whose stroke is a
    // ring of 123 from (4, -1) to (9, 1), it is the same circle, a ring apart. As for a multipoint,
    // i_overlay's union snaps the circle to its grid: this test holds the composition, not the
    // circle's bits.
    let style = BufferStyle::new(1.0)
        .line_join(LineJoin::Round(SEGMENT_ANGLE))
        .line_cap(LineCap::Round(SEGMENT_ANGLE));
    let place = vec![c(2.0, 3.0), c(2.0, 3.0)];
    let alone = buffer(
        Buffered::Lines(std::slice::from_ref(&place)),
        1.0,
        &mut Recorder::default(),
    )
    .unwrap();
    assert_eq!(shells(&alone), (vec![(121, [1.0, 2.0, 3.0, 4.0])], 0));
    let circle = unary_union(&circles_of(&[(2.0, 3.0)], 1.0));
    let expected: Vec<Area> = circle
        .union(&MultiPolygon::new(Vec::new()))
        .0
        .iter()
        .map(from_polygon)
        .collect();
    assert_eq!(alone, expected);
    let other = coords(&[(5.0, 0.0), (8.0, 0.0)]);
    let both = buffer(
        Buffered::Lines(&[place, other.clone()]),
        1.0,
        &mut Recorder::default(),
    )
    .unwrap();
    assert_eq!(
        shells(&both),
        (
            vec![(121, [1.0, 2.0, 3.0, 4.0]), (123, [4.0, -1.0, 9.0, 1.0])],
            0
        )
    );
    let stroked = MultiLineString(vec![to_line_string(&other)]).buffer_with_style(style);
    let expected: Vec<Area> = circle.union(&stroked).0.iter().map(from_polygon).collect();
    assert_eq!(both, expected);
}

#[test]
fn a_buffer_charges_its_offset_curves_before_it_runs_and_its_added_points_after() {
    // Verifies: Q-9, GEO-own-circle-for-buffer
    // A square of 5 coordinates turns a quarter at each of its 4 corners, 30 steps of π/60 each:
    // 120 points of arcs, charged as added before the buffer runs, and with the 2 ends of each
    // point's offset segments, 130, as visited. The result's points beyond the square's 5 and those
    // 120 are charged after it. A line of 2 points has a half turn of 60 at each end, and is
    // buffered on both sides: 120 added, 128 visited.
    let square = [area(
        &[
            (0.0, 0.0),
            (0.0, 10.0),
            (10.0, 10.0),
            (10.0, 0.0),
            (0.0, 0.0),
        ],
        &[],
    )];
    let mut recorder = Recorder::default();
    let buffered = buffer(Buffered::Areas(&square), 1.0, &mut recorder).unwrap();
    assert_eq!(recorder.visits, [130]);
    assert_eq!(recorder.added[0], 120);
    assert_eq!(recorder.added[1], count(&buffered).saturating_sub(125));
    assert!(
        count(&buffered) <= 125,
        "the arcs bound what the buffer adds"
    );
    let line = [vec![c(0.0, 0.0), c(10.0, 0.0)]];
    let mut recorder = Recorder::default();
    buffer(Buffered::Lines(&line), 1.0, &mut recorder).unwrap();
    assert_eq!((recorder.visits[0], recorder.added[0]), (128, 120));
    // A point's circle, 120 segments.
    let mut recorder = Recorder::default();
    buffer(Buffered::Points(&[c(0.0, 0.0)]), 1.0, &mut recorder).unwrap();
    assert_eq!(recorder.added[0], 120);
    // Past the bound on visits, nothing is buffered and nothing more is charged.
    let mut recorder = Recorder {
        limit: Some(129),
        ..Recorder::default()
    };
    assert!(buffer(Buffered::Areas(&square), 1.0, &mut recorder).is_err());
    assert_eq!(recorder.added, [120]);
}

#[test]
fn a_repeated_point_hides_no_turn_from_the_charge() {
    // Verifies: Q-9, GEO-own-circle-for-buffer
    // i_overlay drops a point equal to the one before it and still rounds the turn at the next:
    // a zigzag line and a jagged ring with each point doubled are charged the arcs of the same
    // turns as without the repeats.
    let charged = |shape: Buffered<'_>| {
        let mut recorder = Recorder::default();
        buffer(shape, 1.0, &mut recorder).unwrap();
        recorder.added[0]
    };
    let zigzag: Vec<Coord> = (0..20)
        .map(|i| c(f64::from(i), if i % 2 == 0 { 0.0 } else { 10.0 }))
        .collect();
    let doubled: Vec<Coord> = zigzag.iter().flat_map(|&p| [p, p]).collect();
    let once = charged(Buffered::Lines(std::slice::from_ref(&zigzag)));
    assert!(once > 18 * 50, "{once}");
    assert_eq!(charged(Buffered::Lines(&[doubled])), once);
    let mut ring = zigzag.clone();
    ring.extend([c(19.0, -10.0), c(0.0, -10.0), c(0.0, 0.0)]);
    let doubled_ring: Vec<Coord> = ring.iter().flat_map(|&p| [p, p]).collect();
    let jagged = [Area {
        shell: ring,
        holes: vec![],
    }];
    let doubled_jagged = [Area {
        shell: doubled_ring,
        holes: vec![],
    }];
    assert_eq!(
        charged(Buffered::Areas(&doubled_jagged)),
        charged(Buffered::Areas(&jagged))
    );
}

/// `buffered`, the buffer of the points `given` by `distance`, checked at a scale geo's
/// arithmetic does not underflow at: its coordinates are finite, it holds a polygon, each point of
/// `given` lies inside it or within a millionth of the extent of its boundary, and each of its
/// vertices lies within `given`'s bounds grown by `distance`. The result and `given` are scaled
/// alike by the power of two that brings `given`'s extent near 1.
fn assert_covers(buffered: &[Area], given: &[Coord], distance: f64) {
    let rings: Vec<&Vec<Coord>> = buffered
        .iter()
        .flat_map(|area| std::iter::once(&area.shell).chain(&area.holes))
        .collect();
    assert!(!rings.is_empty(), "no polygon");
    assert!(
        rings
            .iter()
            .flat_map(|ring| ring.iter())
            .all(|p| p.x.is_finite() && p.y.is_finite()),
        "{buffered:?}"
    );
    let (min_x, max_x) = given
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (ms_min(lo, p.x), ms_max(hi, p.x))
        });
    let (min_y, max_y) = given
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (ms_min(lo, p.y), ms_max(hi, p.y))
        });
    let (_, e) = libm::frexp(ms_max(max_x - min_x, max_y - min_y));
    let up = |p: &Coord| c(libm::scalbn(p.x, -e), libm::scalbn(p.y, -e));
    let tolerance = 1e-6;
    let scaled: Vec<Vec<Coord>> = rings
        .iter()
        .map(|ring| ring.iter().map(up).collect())
        .collect();
    for p in given.iter().map(up) {
        let mut inside = false;
        let mut near = f64::INFINITY;
        for ring in &scaled {
            for pair in ring.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x)
                {
                    inside = !inside;
                }
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let length = dx * dx + dy * dy;
                let t = if length > 0.0 {
                    (((p.x - a.x) * dx + (p.y - a.y) * dy) / length).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (qx, qy) = (a.x + t * dx - p.x, a.y + t * dy - p.y);
                near = ms_min(near, (qx * qx + qy * qy).sqrt());
            }
        }
        assert!(
            inside || near <= tolerance,
            "{p:?} lies {near} outside the buffer"
        );
    }
    let grown = libm::scalbn(distance, -e) + tolerance;
    let (low, high) = (up(&c(min_x, min_y)), up(&c(max_x, max_y)));
    for q in scaled.iter().flatten() {
        assert!(
            q.x >= low.x - grown
                && q.x <= high.x + grown
                && q.y >= low.y - grown
                && q.y <= high.y + grown,
            "{q:?} lies beyond the bounds grown by the distance"
        );
    }
}

#[test]
fn a_point_s_tiny_circle_buffers_by_a_tinier_distance_to_a_ring_that_covers_it() {
    // Verifies: Q-3, GEO-own-circle-for-buffer, ARCH-third-party-failures-guarded
    // The render fuzzer's input: the point (3.07847e-319, 0) buffered by 6.6e-163 is a circle
    // some 1.3e-162 across, whose shortest edge is 3.46e-164, so the square of its direction
    // underflows to 0 in i_overlay's offset. That ring buffered by 9.6e-281 neither panics nor
    // vanishes.
    let point = [c(3.07847e-319, 0.0)];
    let circle = buffer(
        Buffered::Points(&point),
        6.607_605_628_962_252e-163,
        &mut Recorder::default(),
    )
    .unwrap();
    assert_covers(&circle, &point, 6.607_605_628_962_252e-163);
    assert_eq!(circle.len(), 1);
    let distance = 9.633_340_286_202_275e-281;
    let buffered = buffer(Buffered::Areas(&circle), distance, &mut Recorder::default()).unwrap();
    assert_covers(&buffered, &circle[0].shell, distance);
}

#[test]
fn a_ring_with_edges_too_short_to_square_buffers_by_its_own_size() {
    // Verifies: Q-3, GEO-own-circle-for-buffer
    // The fuzzer's circle buffered by 1e-163, a distance about its own size: the squares of its
    // edges underflow as they do by the fuzzer's distance.
    let point = [c(3.07847e-319, 0.0)];
    let circle = buffer(
        Buffered::Points(&point),
        6.607_605_628_962_252e-163,
        &mut Recorder::default(),
    )
    .unwrap();
    let buffered = buffer(Buffered::Areas(&circle), 1e-163, &mut Recorder::default()).unwrap();
    assert_covers(&buffered, &circle[0].shell, 1e-163);
}

#[test]
fn a_line_with_edges_too_short_to_square_buffers_by_its_own_size() {
    // Verifies: Q-3, GEO-own-circle-for-buffer
    // A line of edges 1.4e-164 long buffered by 1e-164: the squares of its edges underflow too.
    let line = [vec![c(0.0, 0.0), c(1e-164, 1e-164), c(2e-164, 0.0)]];
    let buffered = buffer(Buffered::Lines(&line), 1e-164, &mut Recorder::default()).unwrap();
    assert_covers(&buffered, &line[0], 1e-164);
}

/// The distance `line` is buffered by in place of `distance`, as ticket 19 raises it: the larger
/// of 2^-24 of its size and 2^-40 of its reach, where `distance` lies below that.
fn raised(distance: f64, line: &[Coord]) -> f64 {
    let (mut low, mut high) = (line[0], line[0]);
    for p in line {
        low = c(ms_min(low.x, p.x), ms_min(low.y, p.y));
        high = c(ms_max(high.x, p.x), ms_max(high.y, p.y));
    }
    let size = ms_max(high.x - low.x, high.y - low.y);
    let reach = ms_max(
        ms_max(low.x.abs(), low.y.abs()),
        ms_max(high.x.abs(), high.y.abs()),
    );
    ms_max(
        distance,
        ms_max(libm::scalbn(size, -24), libm::scalbn(reach, -40)),
    )
}

#[test]
fn a_tiny_line_buffered_near_the_grid_step_returns_a_buffer_that_covers_it() {
    // Verifies: Q-3, Q-9, GEO-own-circle-for-buffer, ARCH-third-party-failures-guarded
    // The render fuzzer's input: a line some 4.3e-304 long buffered by 5.4e-312, about 1.25e-8 of
    // its length. Scaled near 1, its stroke's width is a few steps of i_overlay's grid, where
    // find_contour walks the stroke's graph without end and grows the contour until an
    // allocation fails.
    let line = [vec![
        c(2.177_167_665_407e-311, 4.329_103_712_692_384e-304),
        c(5.908_302_005e-315, 0.0),
    ]];
    let distance = 5.432_309_224_87e-312;
    let buffered = buffer(Buffered::Lines(&line), distance, &mut Recorder::default()).unwrap();
    assert_covers(&buffered, &line[0], raised(distance, &line[0]));
}

#[test]
fn a_line_buffered_by_some_grid_steps_does_not_loop() {
    // Verifies: Q-3, Q-9, GEO-own-circle-for-buffer
    // i_overlay's grid is about 2^-30 of the line's size: by 1e-8 its stroke allocates gigabytes.
    let line = [vec![c(0.0, 0.0), c(1.0, 0.0)]];
    let buffered = buffer(Buffered::Lines(&line), 1e-8, &mut Recorder::default()).unwrap();
    assert_covers(&buffered, &line[0], raised(1e-8, &line[0]));
}

#[test]
fn a_line_buffered_by_a_grid_step_or_less_does_not_vanish() {
    // Verifies: Q-3, GEO-own-circle-for-buffer
    // By 3e-9 and less, about three grid steps and fewer, the stroke returns no polygon.
    let line = [vec![c(0.0, 0.0), c(1.0, 0.0)]];
    for distance in [3e-9, 1e-9, 1e-12] {
        let buffered = buffer(Buffered::Lines(&line), distance, &mut Recorder::default()).unwrap();
        assert_covers(&buffered, &line[0], raised(distance, &line[0]));
    }
}

#[test]
fn a_line_far_from_the_origin_buffered_by_a_few_ulps_neither_loops_nor_vanishes() {
    // Verifies: Q-3, Q-9, GEO-own-circle-for-buffer
    // Far from the origin the coordinates are coarser than i_overlay's grid: a zigzag 0.1 across
    // at (2e7, 2e7), as in Web Mercator's metres, buffered by 1e-300 and by 1e-9, and a line 1
    // long at 1e12 buffered by 8 ulps of its coordinates, each loop or vanish under a floor of the
    // size alone.
    let zigzag: Vec<Coord> = (0..5)
        .map(|i| c(2e7 + f64::from(i) * 0.025, 2e7 + f64::from(i % 2) * 0.1))
        .collect();
    let far = vec![c(1e12, 1e12), c(1e12 + 1.0, 1e12 + 0.5)];
    for (line, distance) in [
        (&zigzag, 1e-300),
        (&zigzag, 1e-9),
        (&far, 8.0 * libm::scalbn(1.0, -13)),
    ] {
        let lines = [line.clone()];
        let buffered = buffer(Buffered::Lines(&lines), distance, &mut Recorder::default()).unwrap();
        assert_covers(&buffered, line, raised(distance, line));
    }
}

#[test]
fn a_ring_buffered_as_a_line_near_the_grid_step_does_not_panic() {
    // Verifies: Q-3, GEO-own-circle-for-buffer
    // A closed ring of 200 points buffered as a line by 1e-9 breaks i_overlay's debug assertion
    // that each extracted contour's top runs direct.
    let ring: Vec<Coord> = (0..=200)
        .map(|i| {
            let angle = f64::from(i) * std::f64::consts::TAU / 200.0;
            c(0.3 * libm::cos(angle), 0.3 * libm::sin(angle))
        })
        .collect();
    let lines = [ring];
    let buffered = buffer(Buffered::Lines(&lines), 1e-9, &mut Recorder::default()).unwrap();
    assert_covers(&buffered, &lines[0], raised(1e-9, &lines[0]));
}

#[test]
fn a_buffer_of_at_least_2_to_the_minus_450_is_buffered_unscaled() {
    // Verifies: ARCH-third-party-failures-guarded
    // The ordinary input beside the scaling of a tiny buffer: a point buffered by 2^-449, a size
    // of at least 2^-450, is buffered as it is, to the same circle geo's buffer gives unscaled.
    let point = [c(0.0, 0.0)];
    let distance = libm::scalbn(1.0, -449);
    assert_eq!(magnification(Buffered::Points(&point), distance), 0);
    let buffered = buffer(Buffered::Points(&point), distance, &mut Recorder::default()).unwrap();
    assert_eq!(buffered[0].shell.len(), 121);
    assert_eq!(
        buffered,
        buffer_with_style(Buffered::Points(&point), distance)
    );
}

#[test]
fn a_line_s_distance_at_or_above_its_floor_is_kept() {
    // Verifies: ARCH-third-party-failures-guarded
    // The ordinary input beside the floor of a line's buffer: a line 1 long at the origin has a
    // floor of 2^-24, and a distance of 2^-24 or 0.5 is buffered as it is, as geo's buffer gives
    // it unfloored.
    let line = [vec![c(0.0, 0.0), c(1.0, 0.0)]];
    for distance in [libm::scalbn(1.0, -24), 0.5] {
        assert_eq!(floored(Buffered::Lines(&line), distance), distance);
        let buffered = buffer(Buffered::Lines(&line), distance, &mut Recorder::default()).unwrap();
        assert_eq!(
            buffered,
            buffer_with_style(Buffered::Lines(&line), distance)
        );
    }
    // Just below the floor, the distance is raised to it.
    let below = libm::scalbn(1.0, -25);
    assert_eq!(
        floored(Buffered::Lines(&line), below),
        libm::scalbn(1.0, -24)
    );
}

#[test]
fn an_area_shrunk_past_its_inner_circle_is_empty_without_the_overlay() {
    // Verifies: Q-9, GEO-own-circle-for-buffer, ARCH-third-party-failures-guarded
    // The input of the fuzz run 52043374061: a point buffered twice by d, a ring of 241 points,
    // shrunk by 32 d. Shrunk past the radius of the largest circle it holds, an area
    // is empty, as geo's buffer leaves it after 1 to 4 s of i_overlay's cuts, at any scale; the
    // buffer returns it empty without running geo's.
    let d = 1.463_472_315_200_932_3e15;
    let circle = buffer(
        Buffered::Points(&[c(0.0, 0.0)]),
        d,
        &mut Recorder::default(),
    )
    .unwrap();
    let twice = buffer(Buffered::Areas(&circle), d, &mut Recorder::default()).unwrap();
    assert_eq!(count(&twice), 241);
    let mut recorder = Recorder::default();
    let shrunk = buffer(Buffered::Areas(&twice), -32.0 * d, &mut recorder).unwrap();
    assert!(shrunk.is_empty(), "{shrunk:?}");
    // The charge after a buffer that ran is not made: geo's buffer did not run.
    assert_eq!(recorder.added.len(), 1, "{:?}", recorder.added);
    // Three such rings apart, whose joint bounds and hull hold a circle far wider than 32 d,
    // vanish each, as i_overlay shrinks each path alone.
    let apart: Vec<Area> = [(0.0, 0.0), (1000.0, 0.0), (500.0, 866.0)]
        .iter()
        .map(|&(x, y)| Area {
            shell: twice[0]
                .shell
                .iter()
                .map(|p| c(p.x + x * d, p.y + y * d))
                .collect(),
            holes: Vec::new(),
        })
        .collect();
    let mut recorder = Recorder::default();
    let shrunk = buffer(Buffered::Areas(&apart), -32.0 * d, &mut recorder).unwrap();
    assert!(shrunk.is_empty(), "{shrunk:?}");
    assert_eq!(recorder.added.len(), 1, "{:?}", recorder.added);
}

fn geo_s_shrink(areas: &[Area], distance: f64) -> Vec<Area> {
    let style = BufferStyle::new(distance)
        .line_join(LineJoin::Round(SEGMENT_ANGLE))
        .line_cap(LineCap::Round(SEGMENT_ANGLE));
    MultiPolygon(areas.iter().map(to_polygon).collect())
        .buffer_with_style(style)
        .0
        .iter()
        .map(from_polygon)
        .collect()
}

fn square(x: f64, y: f64, side: f64) -> Area {
    area(
        &[
            (x, y),
            (x, y + side),
            (x + side, y + side),
            (x + side, y),
            (x, y),
        ],
        &[],
    )
}

#[test]
fn an_area_shrunk_short_of_its_inner_circle_keeps_geo_s_result() {
    // Verifies: GEO-own-circle-for-buffer, ARCH-third-party-failures-guarded
    // A pin: a square of side 10 shrunk by 4.9 keeps geo's square of side 0.2, and a point's
    // circle of 121 points shrunk by 0.9 of its radius keeps geo's ring, near the origin and far
    // from it; each by geo's buffer as it stands. Shrunk by 5.01, past half its side, the square
    // is empty without geo's buffer.
    let shrunk = buffer(
        Buffered::Areas(&[square(0.0, 0.0, 10.0)]),
        -4.9,
        &mut Recorder::default(),
    )
    .unwrap();
    assert!(!shrunk.is_empty());
    assert_eq!(shrunk, geo_s_shrink(&[square(0.0, 0.0, 10.0)], -4.9));
    let mut recorder = Recorder::default();
    let past = buffer(
        Buffered::Areas(&[square(0.0, 0.0, 10.0)]),
        -5.01,
        &mut recorder,
    )
    .unwrap();
    assert!(past.is_empty(), "{past:?}");
    assert_eq!(recorder.added.len(), 1, "{:?}", recorder.added);
    for radius in [1.0, 1e155, 1e160] {
        let circle = buffer(
            Buffered::Points(&[c(0.0, 0.0)]),
            radius,
            &mut Recorder::default(),
        )
        .unwrap();
        let distance = -0.9 * radius;
        let shrunk = buffer(Buffered::Areas(&circle), distance, &mut Recorder::default()).unwrap();
        assert!(!shrunk.is_empty(), "{radius:e}");
        assert_eq!(shrunk, geo_s_shrink(&circle, distance), "{radius:e}");
    }
    // A holed square whose shell is kept, its hole alone vanishing, is buffered by geo.
    let holed = [holed_square()];
    let mut recorder = Recorder::default();
    let shrunk = buffer(Buffered::Areas(&holed), -1.5, &mut recorder).unwrap();
    assert!(!shrunk.is_empty());
    assert_eq!(shrunk, geo_s_shrink(&holed, -1.5));
    assert_eq!(recorder.added.len(), 2, "{:?}", recorder.added);
}

/// A square of side 10 with a hole of side 2 at its middle.
fn holed_square() -> Area {
    area(
        &[
            (0.0, 0.0),
            (0.0, 10.0),
            (10.0, 10.0),
            (10.0, 0.0),
            (0.0, 0.0),
        ],
        &[&[(4.0, 4.0), (6.0, 4.0), (6.0, 6.0), (4.0, 6.0), (4.0, 4.0)]],
    )
}

/// An ellipse about (x, y), its axes `long` and `short`, turned by 45°: the circle of a point's
/// buffer by 1, stretched and turned.
fn turned_ellipse(x: f64, y: f64, long: f64, short: f64) -> Area {
    let circle = buffer(
        Buffered::Points(&[c(0.0, 0.0)]),
        1.0,
        &mut Recorder::default(),
    )
    .unwrap();
    let s = std::f64::consts::FRAC_1_SQRT_2;
    Area {
        shell: circle[0]
            .shell
            .iter()
            .map(|p| {
                let (u, v) = (long * p.x, short * p.y);
                c(x + s * (u - v), y + s * (u + v))
            })
            .collect(),
        holes: Vec::new(),
    }
}

#[test]
fn a_holed_or_diagonal_area_shrunk_past_its_inner_circle_is_empty_without_the_overlay() {
    // Verifies: Q-9, GEO-own-circle-for-buffer
    // A holed area whose rings all vanish is empty, as geo's is: its shell shrinks away and its
    // hole grows, which adds nothing. A ring of 241 points with a hole took geo 2 s.
    let holed = [holed_square()];
    let mut recorder = Recorder::default();
    let shrunk = buffer(Buffered::Areas(&holed), -6.0, &mut recorder).unwrap();
    assert!(shrunk.is_empty(), "{shrunk:?}");
    assert_eq!(geo_s_shrink(&holed, -6.0), Vec::new());
    assert_eq!(recorder.added.len(), 1, "{:?}", recorder.added);
    // A thin ellipse turned by 45°, whose bounds hold a circle of radius 700, but which holds
    // none of 100, vanishes by its diagonal strip; geo's is empty too.
    for (x, y) in [(0.0, 0.0), (1e12, 1e12)] {
        let thin = [turned_ellipse(x, y, 1000.0, 100.0)];
        let mut recorder = Recorder::default();
        let shrunk = buffer(Buffered::Areas(&thin), -300.0, &mut recorder).unwrap();
        assert!(shrunk.is_empty(), "{shrunk:?}");
        assert_eq!(geo_s_shrink(&thin, -300.0), Vec::new());
        assert_eq!(recorder.added.len(), 1, "{:?}", recorder.added);
        // Shrunk short of its inner circle, it keeps geo's result, far from the origin too.
        let shrunk = buffer(Buffered::Areas(&thin), -90.0, &mut Recorder::default()).unwrap();
        assert!(!shrunk.is_empty(), "{x}");
        assert_eq!(shrunk, geo_s_shrink(&thin, -90.0), "{x}");
    }
}

#[test]
fn a_diagonal_strip_far_from_the_origin_takes_the_rounding_of_its_sums() {
    // Verifies: GEO-own-circle-for-buffer
    // A thin parallelogram along x - y at 10¹⁵, 0.125 wide across x + y, holds a circle of
    // radius 0.125 / (2√2) ≈ 0.044. Its sums x + y round to one value, a width of 0: shrunk by
    // 0.04 it does not vanish, by the margin of 10⁻¹² of its reach.
    let x = 1e15;
    let ring = [
        c(x, x),
        c(x + 1000.0, x - 1000.0),
        c(x + 1000.125, x - 1000.0),
        c(x + 0.125, x),
        c(x, x),
    ];
    assert_eq!((x + 0.125) + x, x + x);
    assert!(strip_bounds(&ring, 0.04).is_none());
    // Near the origin the same shape vanishes by its diagonal strip past its half width.
    let near: Vec<Coord> = ring.iter().map(|p| c(p.x - x, p.y - x)).collect();
    assert!(strip_bounds(&near, 0.04).is_none());
    assert!(strip_bounds(&near, 0.045).is_some());
}

#[test]
fn a_strip_s_margin_and_its_bound_keep_a_ring_the_shrink_only_reaches() {
    // Verifies: ARCH-third-party-failures-guarded
    // The half width of a straight strip takes a margin of 10⁻⁹ above it, and a ring vanishes only
    // past that: a square of side 10 shrunk by 5, by 5 and half the margin, and by the half width
    // with its margin is kept; shrunk past it, it vanishes.
    let ring = &square(0.0, 0.0, 10.0).shell;
    let bound = 10.0 / 2.0 * (1.0 + 1e-9);
    for shrink in [5.0, 5.0 * (1.0 + 0.5e-9), bound] {
        assert!(strip_bounds(ring, shrink).is_none(), "{shrink}");
    }
    assert!(strip_bounds(ring, 5.0 * (1.0 + 2e-9)).is_some());
}

#[test]
fn a_ring_with_one_coordinate_that_is_no_number_is_kept() {
    // Verifies: ARCH-third-party-failures-guarded
    // A point whose x or whose y alone is no finite number keeps the ring, whatever the shrink.
    for bad in [
        c(f64::NAN, 0.5),
        c(0.5, f64::NAN),
        c(f64::INFINITY, 0.5),
        c(0.5, f64::INFINITY),
    ] {
        let mut ring = square(0.0, 0.0, 1.0).shell;
        ring.insert(2, bad);
        assert!(strip_bounds(&ring, 10.0).is_none(), "{bad:?}");
    }
}

#[test]
fn a_vanishing_holed_area_beside_a_kept_one_keeps_its_holes() {
    // Verifies: GEO-own-circle-for-buffer
    // geo joins the offset of each path, and a grown hole takes from the areas it meets: a holed
    // area that vanishes beside one that is kept loses its shell to a ring of no area on its
    // bounds, and keeps its holes. The result is geo's of both, and not that without the holes.
    let both = [holed_square(), square(5.0, -20.0, 30.0)];
    let mut recorder = Recorder::default();
    let shrunk = buffer(Buffered::Areas(&both), -6.0, &mut recorder).unwrap();
    assert!(!shrunk.is_empty());
    assert_eq!(shrunk, geo_s_shrink(&both, -6.0));
    assert_eq!(recorder.added.len(), 2, "{:?}", recorder.added);
    let ring = [
        area(&[(0.0, 0.0), (10.0, 10.0), (0.0, 0.0), (0.0, 0.0)], &[]),
        both[1].clone(),
    ];
    assert_ne!(shrunk, geo_s_shrink(&ring, -6.0));
}

#[test]
fn a_hole_whose_area_runs_counterclockwise_is_checked_as_a_shell() {
    // Verifies: GEO-own-circle-for-buffer
    // geo turns a hole clockwise by the turn at its extreme vertex, i_overlay shrinks a path
    // whose area runs counterclockwise as a shell. This hole crosses itself, and its larger loop
    // is shrunk as a shell: the area does not vanish with its shell, and keeps geo's result.
    let crossed = [area(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)],
        &[&[
            (-100.0, 0.0),
            (-90.0, 1.0),
            (100.0, -50.0),
            (100.0, 50.0),
            (-90.0, -1.0),
            (-100.0, 0.0),
        ]],
    )];
    let shrunk = buffer(Buffered::Areas(&crossed), -2.0, &mut Recorder::default()).unwrap();
    assert!(!shrunk.is_empty());
    assert_eq!(shrunk, geo_s_shrink(&crossed, -2.0));
}

#[test]
fn a_vanishing_area_beside_a_kept_one_still_sets_the_overlay_s_grid() {
    // Verifies: GEO-own-circle-for-buffer
    // i_overlay snaps every path to one grid, set by the bounds of all of them: an area that
    // vanishes beside one that is kept is replaced by a ring of no area on its bounds, not left
    // out. The result is geo's of both areas, which differs from geo's of the kept one alone, in
    // its coordinates or in whether anything is left.
    for (both, distance) in [
        ([square(0.0, 0.0, 10.0), square(1e9, 0.0, 1.0)], -4.9),
        ([square(0.3, 0.7, 10.0), square(1e6, 1e6, 1.0)], -1.0),
        ([square(5.0, 5.0, 0.05), square(1e8, 1e8, 0.01)], -0.01),
    ] {
        let shrunk = buffer(Buffered::Areas(&both), distance, &mut Recorder::default()).unwrap();
        assert_eq!(shrunk, geo_s_shrink(&both, distance), "{distance}");
        assert_ne!(shrunk, geo_s_shrink(&both[..1], distance), "{distance}");
    }
}
