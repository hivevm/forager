use std::collections::BTreeMap;

use forager_style_ir::{Diagnostic, Extent, Layer, LayerStatus, Map};

use super::{Case, Category, Entry, Tally, Verdict, directives, list, unlisted, verdict};

fn case(mapfile: &str, result: &str, command: &str) -> Case {
    Case {
        mapfile: mapfile.to_owned(),
        result: result.to_owned(),
        command: command.to_owned(),
    }
}

#[test]
fn each_run_parms_line_is_a_case_of_its_result_and_command() {
    let text = "# RUN_PARMS: a.png [MAP2IMG] -m [MAPFILE] -i png -o [RESULT]\n\
                #RUN_PARMS: a.pdf [MAP2IMG] -m [MAPFILE] -i pdf -o [RESULT]  \n\
                MAP END\n";
    assert_eq!(
        directives("renderers/a.map", text),
        [
            case(
                "renderers/a.map",
                "a.png",
                "[MAP2IMG] -m [MAPFILE] -i png -o [RESULT]"
            ),
            case(
                "renderers/a.map",
                "a.pdf",
                "[MAP2IMG] -m [MAPFILE] -i pdf -o [RESULT]"
            ),
        ]
    );
}

#[test]
fn a_result_is_cut_to_its_file_name_as_the_test_library_cuts_it() {
    assert_eq!(
        directives(
            "misc/d.map",
            "# RUN_PARMS: sub/d.png [MAP2IMG] -m [MAPFILE] -o [RESULT]\n"
        )[0]
        .result,
        "d.png"
    );
}

#[test]
fn a_mapfile_without_a_line_is_the_plain_case_of_its_name_unless_it_skips_itself() {
    assert_eq!(
        directives("misc/autostyle.map", "MAP END\n"),
        [case(
            "misc/autostyle.map",
            "autostyle.png",
            "[MAP2IMG] [RENDERER] -m [MAPFILE] -o [RESULT]"
        )]
    );
    assert_eq!(
        directives("misc/b.map", "# SKIP_WHOLE_FILE: needs a server\nMAP END\n"),
        []
    );
    assert_eq!(
        directives("misc/c.map", "# RUN_PARMS: c.png\n"),
        [case(
            "misc/c.map",
            "c.png",
            "[MAP2IMG] [RENDERER] -m [MAPFILE] -o [RESULT]"
        )]
    );
}

#[test]
fn only_a_plain_map2img_line_of_a_png_is_renderable() {
    let renderable = |result: &str, command: &str| case("m.map", result, command).renderable();
    assert_eq!(
        renderable("a.png", "[MAP2IMG] -m [MAPFILE] -i png -o [RESULT]"),
        Ok(())
    );
    assert_eq!(
        renderable("a.png", "[MAP2IMG] [RENDERER] -m [MAPFILE] -o [RESULT]"),
        Ok(())
    );
    assert_eq!(
        renderable(
            "a.png",
            "[MAP2IMG] -e 0 0 1 1 -s 10 20 -m [MAPFILE] -l lines -o [RESULT]"
        ),
        Ok(())
    );
    assert_eq!(
        renderable("a.png", "[MAP2IMG] -m [MAPFILE] -c 2 -o [RESULT]"),
        Err("the options -c 2".to_owned())
    );
    assert_eq!(
        renderable("a.png", "[MAP2IMG] -m [MAPFILE] -i cairopng -o [RESULT]"),
        Err("the output format cairopng".to_owned())
    );
    assert_eq!(
        renderable("a.png", "[MAP2IMG] -m other.map -o [RESULT]"),
        Err("the options -m other.map".to_owned()),
        "an option that does not name the placeholder keeps its argument"
    );
    assert!(renderable("a.svg", "[MAP2IMG] -m [MAPFILE] -i svg -o [RESULT]").is_err());
    assert!(renderable("a.png", "[MAPSERV] QUERY_STRING=\"map=[MAPFILE]\"").is_err());
}

#[test]
fn a_case_that_cannot_be_rendered_is_broken_whatever_outcome_the_list_expects() {
    let case = case("m/a.map", "a.png", "[MAP2IMG] -m [MAPFILE] -o [RESULT]");
    let missing = || Err("its reference m/expected/a.png: no such file".to_owned());
    for passes in [true, false] {
        assert_eq!(
            verdict(&case, passes, missing()),
            Some(Verdict::Broken(
                "m/a.map a.png: its reference m/expected/a.png: no such file".to_owned()
            ))
        );
    }
}

#[test]
fn a_rendered_case_differs_only_when_its_outcome_is_not_the_listed_one() {
    let case = case("m/a.map", "a.png", "[MAP2IMG] -m [MAPFILE] -o [RESULT]");
    let failed = || Ok((false, "9 of 100 pixels differ (0.0900)".to_owned()));
    assert_eq!(verdict(&case, false, failed()), None);
    assert_eq!(
        verdict(&case, true, failed()),
        Some(Verdict::Differs(
            "m/a.map a.png: 9 of 100 pixels differ (0.0900); the list expects it to pass"
                .to_owned()
        ))
    );
    let passed = Ok((true, "0 of 100 pixels differ (0.0000)".to_owned()));
    assert!(matches!(
        verdict(&case, false, passed),
        Some(Verdict::Differs(message)) if message.ends_with("the list expects it to fail")
    ));
}

#[test]
fn the_list_reads_cases_in_scope_and_out_of_scope() {
    let entries = list(
        "# provisional\n\
         renderers/a.map a.png geometry passes\n\
         renderers/a.map a.pdf out: another output format, pdf # a comment\n\
         \n\
         renderers/b.map b.png geometry fails\n\
         renderers/labels.map labels.png text fails\n\
         renderers/baseline_text.map baseline_text.png text passes\n",
    )
    .unwrap();
    let get = |m: &str, r: &str| {
        let listed = entries.get(&(m.to_owned(), r.to_owned())).cloned();
        assert!(
            !listed.as_ref().is_some_and(|l| l.blank),
            "{m} {r} is not marked blank"
        );
        listed.map(|l| l.entry)
    };
    assert_eq!(
        get("renderers/a.map", "a.png"),
        Some(Entry::InScope {
            category: Category::Geometry,
            passes: true
        })
    );
    assert_eq!(
        get("renderers/a.map", "a.pdf"),
        Some(Entry::Out("another output format, pdf".to_owned()))
    );
    assert_eq!(
        get("renderers/b.map", "b.png"),
        Some(Entry::InScope {
            category: Category::Geometry,
            passes: false
        })
    );
    assert_eq!(
        get("renderers/labels.map", "labels.png"),
        Some(Entry::InScope {
            category: Category::Text,
            passes: false
        })
    );
    assert_eq!(
        get("renderers/baseline_text.map", "baseline_text.png"),
        Some(Entry::InScope {
            category: Category::Text,
            passes: true
        })
    );
}

#[test]
fn the_list_marks_a_case_in_scope_or_out_of_it_blank() {
    let entries = list(
        "renderers/empty.map empty.png blank geometry passes
         misc/contour.map contour.png blank out: a raster source, CONTOUR
         misc/blankets.map blankets.png geometry fails
",
    )
    .unwrap();
    let get = |m: &str, r: &str| entries[&(m.to_owned(), r.to_owned())].clone();
    let empty = get("renderers/empty.map", "empty.png");
    assert!(empty.blank);
    assert_eq!(
        empty.entry,
        Entry::InScope {
            category: Category::Geometry,
            passes: true
        }
    );
    let contour = get("misc/contour.map", "contour.png");
    assert!(contour.blank);
    assert_eq!(
        contour.entry,
        Entry::Out("a raster source, CONTOUR".to_owned())
    );
    assert!(!get("misc/blankets.map", "blankets.png").blank);
    assert!(
        list("m.map m.png blank\n").is_err(),
        "a marker is no outcome"
    );
}

#[test]
fn a_malformed_list_is_an_error_naming_its_line() {
    for (text, line) in [
        ("a.map a.png\n", "line 1"),
        ("a.map a.png out:\n", "line 1"),
        ("\na.map a.png raster passes\n", "line 2"),
        ("a.map a.png text\n", "line 1"),
        ("a.map a.png geometry maybe\n", "line 1"),
        ("a.map a.png geometry passes blank\n", "line 1"),
        (
            "a.map a.png out: x\na.map a.png geometry passes\n",
            "line 2",
        ),
    ] {
        let error = list(text).unwrap_err();
        assert!(error.starts_with(line), "{text:?}: {error}");
    }
}

#[test]
fn a_case_the_list_does_not_name_is_named() {
    let cases = [
        case("m/a.map", "a.png", "[MAP2IMG] -m [MAPFILE] -o [RESULT]"),
        case("m/b.map", "b.png", "[MAP2IMG] -m [MAPFILE] -o [RESULT]"),
    ];
    let entries = list("m/a.map a.png geometry passes\n").unwrap();
    let problems = unlisted(&cases, &entries);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("m/b.map b.png is not in the list"));
}

#[test]
fn a_listed_case_the_suite_does_not_hold_or_cannot_render_is_named() {
    let cases = [case(
        "m/a.map",
        "a.png",
        "[MAP2IMG] -m [MAPFILE] -d a b.shp -o [RESULT]",
    )];
    let entries = list("m/a.map a.png geometry passes\nm/gone.map gone.png out: x\n").unwrap();
    let problems = unlisted(&cases, &entries);
    assert_eq!(
        problems,
        [
            "m/a.map a.png is in scope but cannot be rendered: the options -d a b.shp",
            "m/gone.map gone.png is in the list but is no case of the suite",
        ]
    );
    assert_eq!(unlisted(&[], &BTreeMap::new()), Vec::<String>::new());
}

fn layer(name: &str, status: Option<LayerStatus>) -> Layer {
    Layer {
        name: Some(name.to_owned()),
        status,
        ..Layer::default()
    }
}

fn statuses(map: &Map) -> Vec<Option<LayerStatus>> {
    map.layers.iter().map(|l| l.status).collect()
}

/// The command is split into words as the shell `os.system` hands it to splits it, quotes and
/// all, so that `-l "a b"` is one argument naming two layers.
#[test]
fn a_quoted_argument_is_one_word_as_the_shell_reads_it() {
    let options = case(
        "m.map",
        "a.png",
        "[MAP2IMG] -m [MAPFILE] -i png -l \"centroid vertex1\" -o [RESULT]",
    )
    .options()
    .unwrap();
    assert_eq!(options.len(), 2);
    assert_eq!(super::image_type(&options), Some("png"));
    let mut map = Map {
        layers: vec![
            layer("vertex1", Some(LayerStatus::On)),
            layer("vertex2", Some(LayerStatus::On)),
            layer("centroid", Some(LayerStatus::On)),
        ],
        ..Map::default()
    };
    super::apply(&options, &mut map, &[]).unwrap();
    assert_eq!(
        statuses(&map),
        [
            Some(LayerStatus::On),
            Some(LayerStatus::Off),
            Some(LayerStatus::On)
        ]
    );
}

/// map2img.c at the pin: `-l` turns every layer off that is not DEFAULT, then on each whose name
/// is one of the list's, compared without regard to case; a DEFAULT layer stays drawn.
#[test]
fn the_layers_option_turns_on_the_named_layers_and_off_the_others_but_default_ones() {
    let mut map = Map {
        layers: vec![
            layer("base", Some(LayerStatus::Default)),
            layer("Outlines1", Some(LayerStatus::Off)),
            layer("outlines3", Some(LayerStatus::On)),
            layer("unset", None),
            Layer {
                status: Some(LayerStatus::On),
                ..Layer::default()
            },
        ],
        ..Map::default()
    };
    let options = case(
        "m.map",
        "a.png",
        "[MAP2IMG] -m [MAPFILE] -o [RESULT] -l outlines1",
    )
    .options()
    .unwrap();
    super::apply(&options, &mut map, &[]).unwrap();
    assert_eq!(
        statuses(&map),
        [
            Some(LayerStatus::Default),
            Some(LayerStatus::On),
            Some(LayerStatus::Off),
            Some(LayerStatus::Off),
            Some(LayerStatus::Off),
        ],
        "a layer without a name is turned off, as map2img skips a NULL name"
    );
}

/// The style IR holds no `GROUP`, so `-l` on a mapfile whose load did not carry a group over is
/// an error rather than a drawing that leaves out the layers of the group.
#[test]
fn a_layers_option_on_a_mapfile_with_a_group_is_an_error() {
    let mut map = Map {
        layers: vec![layer("a", Some(LayerStatus::On))],
        ..Map::default()
    };
    let options = case("m.map", "a.png", "[MAP2IMG] -m [MAPFILE] -l a -o [RESULT]")
        .options()
        .unwrap();
    let group = Diagnostic::warning(
        "unsupported-keyword",
        "GROUP is not yet supported and is ignored",
        None,
    );
    let error = super::apply(&options, &mut map, &[group]).unwrap_err();
    assert!(error.contains("GROUP"), "{error}");
    let size = case(
        "m.map",
        "a.png",
        "[MAP2IMG] -m [MAPFILE] -s 10 10 -o [RESULT]",
    )
    .options()
    .unwrap();
    let group = Diagnostic::warning(
        "unsupported-keyword",
        "GROUP is not yet supported and is ignored",
        None,
    );
    super::apply(&size, &mut map, &[group]).expect("without -l a group changes nothing");
}

/// map2img exits without an image when a name of `-l` is no layer's or group's; the style IR
/// holds no group, so a name that is no layer's is an error the harness reports.
#[test]
fn a_layers_option_naming_no_layer_is_an_error() {
    let mut map = Map {
        layers: vec![layer("a", Some(LayerStatus::On))],
        ..Map::default()
    };
    let options = case(
        "m.map",
        "a.png",
        "[MAP2IMG] -m [MAPFILE] -l \"a  grp\" -o [RESULT]",
    )
    .options()
    .unwrap();
    let error = super::apply(&options, &mut map, &[]).unwrap_err();
    assert!(error.contains("`grp`"), "{error}");
}

/// The names of `-l` are split at spaces as `msStringSplit` splits them: a run of spaces is one
/// separator, a space at either end leaves an empty name.
#[test]
fn the_layer_names_are_split_as_mapserver_splits_them() {
    assert_eq!(super::split_names("a  b"), ["a", "b"]);
    assert_eq!(super::split_names("a"), ["a"]);
    assert_eq!(super::split_names(" a"), ["", "a"]);
    assert_eq!(super::split_names("a "), ["a", ""]);
}

#[test]
fn the_extent_and_the_size_options_set_those_of_the_map() {
    let mut map = Map {
        extent: Some(Extent {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 1.0,
            max_y: 1.0,
        }),
        size: Some([400, 300]),
        ..Map::default()
    };
    let options = case(
        "m.map",
        "a.png",
        "[MAP2IMG] -m [MAPFILE] -i png -e -7 -17.5 -4 -14 -s 50 60 -o [RESULT]",
    )
    .options()
    .unwrap();
    super::apply(&options, &mut map, &[]).unwrap();
    assert_eq!(
        map.extent,
        Some(Extent {
            min_x: -7.0,
            min_y: -17.5,
            max_x: -4.0,
            max_y: -14.0
        })
    );
    assert_eq!(map.size, Some([50, 60]));
}

#[test]
fn an_option_short_of_its_arguments_is_not_renderable() {
    for (command, reason) in [
        (
            "[MAP2IMG] -m [MAPFILE] -o [RESULT] -e 0 1",
            "-e takes four numbers",
        ),
        (
            "[MAP2IMG] -m [MAPFILE] -s 640 -o [RESULT]",
            "-s takes two sizes",
        ),
        (
            "[MAP2IMG] -m [MAPFILE] -o [RESULT] -l",
            "-l takes a list of layers",
        ),
    ] {
        let error = case("m.map", "a.png", command).renderable().unwrap_err();
        assert!(error.contains(reason), "{command}: {error}");
    }
}

#[test]
fn the_words_of_a_line_are_split_as_the_shell_splits_them() {
    assert_eq!(
        super::shell_words(r#"a "b c" 'd "e"' f\ g "h\"i" x>y"#).unwrap(),
        ["a", "b c", "d \"e\"", "f g", "h\"i", "x>y"]
    );
    assert_eq!(
        super::shell_words(r#"-l "a b"#).unwrap_err(),
        "the line leaves a quote open"
    );
    assert_eq!(super::shell_words("  ").unwrap(), Vec::<String>::new());
    assert_eq!(super::shell_words(r#"-l """#).unwrap(), ["-l", ""]);
}

/// MapServer is run as the test library runs it: in the mapfile's directory, without a renderer,
/// and writing where the measurement asks.
#[test]
fn map2img_is_handed_the_line_as_the_test_library_hands_it_over() {
    let case = case(
        "renderers/sub/m.map",
        "a.png",
        "[MAP2IMG] [RENDERER] -m [MAPFILE] -l \"a b\" -o [RESULT]",
    );
    assert_eq!(
        case.map2img_arguments(std::path::Path::new("/out/a.png"))
            .unwrap(),
        ["-m", "m.map", "-l", "a b", "-o", "/out/a.png"]
    );
    let other = super::Case {
        command: "[MAP2IMG] -m [MAPFILE] -c 2 -o [RESULT]".to_owned(),
        ..case
    };
    assert!(
        other
            .map2img_arguments(std::path::Path::new("/out/a.png"))
            .is_err(),
        "a case the harness does not render is not run either"
    );
}

#[test]
fn the_imagetype_of_i_goes_before_the_end_of_the_map() {
    let text = "MAP\n  IMAGETYPE png24\n  LAYER NAME 'end' END\nEND # the END of MAP\n# END\n";
    assert_eq!(
        super::with_image_type(text, "png").unwrap(),
        "MAP\n  IMAGETYPE png24\n  LAYER NAME 'end' END\nIMAGETYPE \"png\" END # the END of MAP\n# END\n"
    );
    assert_eq!(
        super::with_image_type("map end", "png").unwrap(),
        "map IMAGETYPE \"png\" end\n"
    );
    assert!(super::with_image_type("MAP # END", "png").is_err());
}

#[test]
fn the_tally_counts_the_blank_cases_apart_as_the_fidelity_check_reads_them() {
    // Verifies: Q-4
    let mut tally = Tally::default();
    tally.count(false, true);
    tally.count(false, false);
    tally.count(true, true);
    tally.count(true, false);
    tally.count(false, true);
    assert_eq!(
        tally.to_string(),
        "in-scope 5\npassing 3\nblank 2\nblank-passing 1\n"
    );
}

#[test]
fn the_list_marks_a_text_case_whose_labels_hold() {
    let entries = list(
        "renderers/a.map a.png text passes labels-hold
         renderers/b.map b.png text fails
",
    )
    .unwrap();
    assert!(entries[&("renderers/a.map".to_owned(), "a.png".to_owned())].labels_hold);
    assert!(!entries[&("renderers/b.map".to_owned(), "b.png".to_owned())].labels_hold);
    let geometry = list("renderers/c.map c.png geometry passes labels-hold\n").unwrap_err();
    assert!(
        geometry.contains("line 1: `labels-hold` is no mark of a geometry case"),
        "{geometry}"
    );
    let other = list("renderers/c.map c.png text passes hold\n").unwrap_err();
    assert!(
        other.contains("`hold` is no mark of a text case"),
        "{other}"
    );
}

#[test]
fn the_readers_labels_are_read_with_their_escapes() {
    let read = super::labels::read(
        "2\t0\tplaces\t1\t1\t1.5 2 30.25 14\tFen\\tby\\\\the sea\n1\t0\tplaces\t0\t0\t\tForager\n",
    )
    .unwrap();
    assert_eq!(read.len(), 2);
    assert_eq!(read[0].priority, 2);
    assert_eq!(read[0].layer_name, "places");
    assert_eq!(read[0].class, 1);
    assert_eq!(read[0].drawn, Some([1.5, 2.0, 30.25, 14.0]));
    assert_eq!(read[0].texts, ["Fen\tby\\the sea"]);
    assert_eq!(read[1].drawn, None);
    assert!(
        super::labels::read("1\t0\tplaces\t0\t1\t\tFen\n")
            .unwrap_err()
            .contains("line 1")
    );
    assert!(
        super::labels::read("1\t0\tplaces\n")
            .unwrap_err()
            .contains("too few fields")
    );
}

#[test]
fn labels_match_when_both_are_drawn_within_a_pixel_or_both_discarded() {
    // Verifies: G-10
    use forager_engine::CachedLabel;
    let recorded = super::labels::read(
        "1\t0\tp\t0\t1\t10 10 40 20\tFen\n1\t0\tp\t0\t0\t\tForager\n1\t0\tp\t0\t1\t50 10 60 20\tMoor\n1\t0\tp\t0\t1\t0 30 9 40\tLea\n",
    )
    .unwrap();
    let ours = |text: &str, drawn: Option<[f64; 4]>| CachedLabel {
        priority: 1,
        layer: 0,
        class: 0,
        text: text.into(),
        drawn,
    };
    let matching = [
        ours("Fen", Some([10.9, 9.1, 41.0, 20.5])),
        ours("Forager", None),
        ours("Moor", Some([50.0, 10.0, 60.0, 20.0])),
        ours("Lea", Some([0.0, 30.0, 9.0, 40.0])),
    ];
    assert_eq!(
        super::labels::compare(&matching, &recorded),
        Vec::<String>::new()
    );
    let differing = [
        ours("Fen", Some([11.5, 10.0, 40.0, 20.0])),
        ours("Forager", Some([0.0, 0.0, 5.0, 5.0])),
        ours("Moor", None),
        ours("Heath", None),
    ];
    let differences = super::labels::compare(&differing, &recorded);
    assert_eq!(
        differences,
        [
            "label \"Fen\" of layer 0, class 0, priority 1: MapServer draws it at \
             [10.00 10.00 40.00 20.00], Forager 1.50 px off",
            "label \"Forager\" of layer 0, class 0, priority 1: Forager draws it at \
             [0.00 0.00 5.00 5.00], MapServer discards it",
            "label \"Heath\" of layer 0, class 0, priority 1: only Forager caches it",
            "label \"Lea\" of layer 0, class 0, priority 1: only MapServer caches it",
            "label \"Moor\" of layer 0, class 0, priority 1: MapServer draws it at \
             [50.00 10.00 60.00 20.00], Forager discards it",
        ]
    );
}

#[test]
fn labels_of_another_priority_at_the_same_box_do_not_match() {
    // Verifies: G-10
    // Verifies: TST-noise-measured-on-mapserver-build
    use forager_engine::CachedLabel;
    let recorded = super::labels::read("3\t0\tp\t0\t1\t10 10 40 20\tFen\n").unwrap();
    let ours = CachedLabel {
        priority: 2,
        layer: 0,
        class: 0,
        text: "Fen".into(),
        drawn: Some([10.0, 10.0, 40.0, 20.0]),
    };
    assert_eq!(
        super::labels::compare(&[ours], &recorded),
        [
            "label \"Fen\" of layer 0, class 0, priority 2: only Forager caches it",
            "label \"Fen\" of layer 0, class 0, priority 3: only MapServer caches it",
        ]
    );
}

/// A record of two labels, the second discarded.
const RECORD: &str = "2\t0\tplaces\t1\t1\t1.5 2 30.25 14\tFen\n1\t1\troads\t0\t0\t\tMoor\n";

#[test]
fn the_readers_labels_hold_the_record_within_a_millionth_of_a_pixel() {
    // Verifies: TST-noise-measured-on-mapserver-build
    let read = |text: &str| super::labels::read(text).unwrap();
    let record = read(RECORD);
    let nudged = |by: f64| {
        read(&format!(
            "2\t0\tplaces\t1\t1\t1.5 2 {} 14\tFen\n1\t1\troads\t0\t0\t\tMoor\n",
            30.25 + by
        ))
    };
    assert_eq!(
        super::labels::beyond_noise(&record, &record),
        Vec::<String>::new()
    );
    assert_eq!(
        super::labels::beyond_noise(&record, &nudged(1e-7)),
        Vec::<String>::new()
    );
    let moved = super::labels::beyond_noise(&record, &nudged(1e-5));
    assert_eq!(moved.len(), 1, "{moved:?}");
    assert!(moved[0].starts_with("line 1: "), "{moved:?}");
}

#[test]
fn the_readers_labels_differ_from_the_record_in_any_field_but_the_box() {
    // Verifies: TST-noise-measured-on-mapserver-build
    let record = super::labels::read(RECORD).unwrap();
    let changed = [
        // The priority, the layer's index and name, the class, the drawn state, the texts.
        "2\t0\tplaces\t1\t1\t1.5 2 30.25 14\tFen\n2\t1\troads\t0\t0\t\tMoor\n",
        "2\t0\tplaces\t1\t1\t1.5 2 30.25 14\tFen\n1\t2\troads\t0\t0\t\tMoor\n",
        "2\t0\tplaces\t1\t1\t1.5 2 30.25 14\tFen\n1\t1\tlanes\t0\t0\t\tMoor\n",
        "2\t0\tplaces\t1\t1\t1.5 2 30.25 14\tFen\n1\t1\troads\t1\t0\t\tMoor\n",
        "2\t0\tplaces\t1\t1\t1.5 2 30.25 14\tFen\n1\t1\troads\t0\t1\t1.5 2 30.25 14\tMoor\n",
        "2\t0\tplaces\t1\t1\t1.5 2 30.25 14\tFen\n1\t1\troads\t0\t0\t\tMoors\n",
        "2\t0\tplaces\t1\t1\t1.5 2 30.25 14\tFen\n1\t1\troads\t0\t0\t\tMoor\tLea\n",
    ];
    for output in changed {
        let differences =
            super::labels::beyond_noise(&record, &super::labels::read(output).unwrap());
        assert_eq!(differences.len(), 1, "{output:?}: {differences:?}");
        assert!(
            differences[0].starts_with("line 2: "),
            "{output:?}: {differences:?}"
        );
    }
    // The order: the same two labels swapped differ on both lines.
    let swapped =
        super::labels::read("1\t1\troads\t0\t0\t\tMoor\n2\t0\tplaces\t1\t1\t1.5 2 30.25 14\tFen\n")
            .unwrap();
    let differences = super::labels::beyond_noise(&record, &swapped);
    assert_eq!(differences.len(), 2, "{differences:?}");
    assert!(differences[0].starts_with("line 1: "), "{differences:?}");
    assert!(differences[1].starts_with("line 2: "), "{differences:?}");
    // A line the record has and the output has not, and the reverse.
    let shorter = super::labels::beyond_noise(&record, &record[..1]);
    assert_eq!(shorter.len(), 1, "{shorter:?}");
    assert!(shorter[0].starts_with("line 2: "), "{shorter:?}");
    let longer = super::labels::beyond_noise(&record[..1], &record);
    assert_eq!(longer.len(), 1, "{longer:?}");
    assert!(longer[0].starts_with("line 2: "), "{longer:?}");
}

#[test]
fn the_labels_of_a_layer_of_labelcache_off_or_postlabelcache_are_named_as_not_compared() {
    use forager_style_ir::{Class, Label};
    let labelled = |name: &str, label_cache: bool| Layer {
        label_cache,
        classes: vec![Class {
            labels: vec![Label::default()],
            ..Class::default()
        }],
        ..layer(name, None)
    };
    let map = Map {
        layers: vec![
            labelled("cached", true),
            labelled("at once", false),
            Layer {
                label_cache: false,
                ..layer("unlabelled", None)
            },
            Layer {
                post_label_cache: true,
                ..labelled("after", true)
            },
        ],
        ..Map::default()
    };
    assert_eq!(
        super::labels::uncompared(&map),
        [
            "the labels of layer 1 (at once) are not compared: LABELCACHE OFF draws them at once, \
             outside the label cache",
            "the labels of layer 3 (after) are not compared: POSTLABELCACHE TRUE draws them at \
             once, outside the label cache"
        ]
    );
}

#[test]
fn a_record_no_text_case_in_scope_reads_is_named() {
    use std::path::PathBuf;
    let entries = list(
        "renderers/a.map a.png text passes labels-hold
         renderers/b.map b.png out: a raster source
         renderers/c.map c.png geometry passes
",
    )
    .unwrap();
    let found: Vec<PathBuf> = [
        "renderers/a/a.tsv",
        "renderers/b/b.tsv",
        "renderers/c/c.tsv",
        "renderers/d/d.tsv",
    ]
    .into_iter()
    .map(PathBuf::from)
    .collect();
    assert_eq!(
        super::labels::unmatched(&entries, &found),
        [
            "labels/renderers/b/b.tsv is the record of no text case in scope of the list",
            "labels/renderers/c/c.tsv is the record of no text case in scope of the list",
            "labels/renderers/d/d.tsv is the record of no text case in scope of the list",
        ]
    );
}

#[test]
fn a_text_case_in_scope_without_its_record_is_named() {
    use std::path::PathBuf;
    let entries = list(
        "renderers/a.map a.png text passes labels-hold
         renderers/b.map b.png text fails
         renderers/b.map b2.png text passes
",
    )
    .unwrap();
    let found = vec![PathBuf::from("renderers/b/b2.tsv")];
    assert_eq!(
        super::labels::unmatched(&entries, &found),
        [
            "renderers/a.map a.png is a text case in scope without its record labels/renderers/a/a.tsv",
            "renderers/b.map b.png is a text case in scope without its record labels/renderers/b/b.tsv",
        ]
    );
}

#[test]
fn the_records_are_the_files_under_their_directory_relative_to_it() {
    use std::path::PathBuf;
    let dir = std::env::temp_dir().join(format!("forager-records-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("renderers/b")).unwrap();
    std::fs::create_dir_all(dir.join("misc/a")).unwrap();
    std::fs::write(dir.join("renderers/b/b.tsv"), "").unwrap();
    std::fs::write(dir.join("misc/a/a.tsv"), "").unwrap();
    std::fs::write(dir.join("misc/stray"), "").unwrap();
    let found = super::labels::records(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        found,
        ["misc/a/a.tsv", "misc/stray", "renderers/b/b.tsv"]
            .into_iter()
            .map(PathBuf::from)
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_difference_between_the_native_and_the_wasm32_image_names_the_first_differing_pixel() {
    // Verifies: TST-wasm-renders-in-wasmi
    use super::wasm::difference;
    let image = |pixels: &[u8]| Ok((2, 2, pixels.to_vec()));
    let native = [0; 16];
    let mut changed = native;
    changed[13] = 7;
    changed[5] = 1;
    assert_eq!(difference(&image(&native), &image(&native)), None);
    assert_eq!(
        difference(&image(&native), &image(&changed)).as_deref(),
        Some("pixel (1, 0) is [0, 0, 0, 0] natively and [0, 1, 0, 0] in the module")
    );
    assert_eq!(
        difference(&image(&native), &Ok((4, 1, native.to_vec()))).as_deref(),
        Some("the native image is 2x2, the module's 4x1")
    );
    assert_eq!(
        difference(&image(&native), &Err("a trap".to_owned())).as_deref(),
        Some("the module renders no image: a trap")
    );
}

/// A loader that holds no file.
struct Empty;

impl forager_ports::ResourceLoader for Empty {
    async fn load(
        &self,
        path: &forager_ports::ResourcePath,
    ) -> Result<Vec<u8>, forager_ports::SourceError> {
        Err(forager_ports::SourceError::new(format!(
            "{} is not held",
            path.as_str()
        )))
    }
}

#[test]
fn a_shapefile_the_loader_does_not_hold_is_an_error_naming_it_rather_than_an_empty_layer() {
    // Verifies: TST-wasm-renders-in-wasmi
    let mut map = Map {
        layers: vec![Layer {
            render_mode: Some(forager_style_ir::RenderMode::Polygon),
            source: Some(forager_style_ir::SourceRef {
                kind: "local".to_owned(),
                props: BTreeMap::from([("data".to_owned(), "data/gone.shp".to_owned())]),
                span: None,
            }),
            ..layer("gone", Some(LayerStatus::On))
        }],
        ..Map::default()
    };
    let why = super::wasm::inline(&mut map, &Empty).unwrap_err();
    assert!(why.contains("data/gone.shp"), "{why}");
}

#[test]
fn a_case_that_renders_no_image_natively_differs_whatever_the_module_renders() {
    // Verifies: TST-wasm-renders-in-wasmi
    use super::wasm::difference;
    let none = || Err::<(u32, u32, Vec<u8>), _>("no map".to_owned());
    for wasm in [none(), Err("a trap".to_owned()), Ok((1, 1, vec![0; 4]))] {
        assert_eq!(
            difference(&none(), &wasm).as_deref(),
            Some("the native render gives no image: no map"),
            "{wasm:?}"
        );
    }
}

#[test]
fn a_label_box_with_an_edge_that_is_no_number_never_matches() {
    // Verifies: G-10
    // Verifies: TST-noise-measured-on-mapserver-build
    use forager_engine::CachedLabel;
    let recorded = |bbox: &str| super::labels::read(&format!("1\t0\tp\t0\t1\t{bbox}\tFen\n"));
    let ours = |drawn: [f64; 4]| CachedLabel {
        priority: 1,
        layer: 0,
        class: 0,
        text: "Fen".into(),
        drawn: Some(drawn),
    };
    let name = "label \"Fen\" of layer 0, class 0, priority 1";
    assert_eq!(
        super::labels::compare(
            &[ours([10.0, f64::NAN, 40.0, 20.0])],
            &recorded("10 10 40 20").unwrap()
        ),
        [format!(
            "{name}: Forager's box is not finite in its min y: NaN"
        )]
    );
    assert_eq!(
        super::labels::compare(
            &[ours([10.0, 10.0, 40.0, 20.0])],
            &recorded("10 10 nan 20").unwrap()
        ),
        [format!(
            "{name}: MapServer's box is not finite in its max x: NaN"
        )]
    );
    assert_eq!(
        super::labels::compare(
            &[ours([10.0, 10.0, 40.0, f64::INFINITY])],
            &recorded("10 10 40 inf").unwrap()
        ),
        [format!(
            "{name}: MapServer's box is not finite in its max y: inf"
        )]
    );
}

#[test]
fn a_reader_box_with_an_edge_that_is_no_number_never_holds_the_record() {
    // Verifies: TST-noise-measured-on-mapserver-build
    let read = |bbox: &str| super::labels::read(&format!("1\t0\tp\t0\t1\t{bbox}\tFen\n")).unwrap();
    let finite = read("10 10 40 20");
    for (record, output, says) in [
        (
            "10 10 40 20",
            "nan 10 40 20",
            "the reader's box is not finite in its min x: NaN",
        ),
        (
            "10 nan 40 20",
            "10 10 40 20",
            "the record's box is not finite in its min y: NaN",
        ),
        (
            "10 10 inf 20",
            "10 10 inf 20",
            "the record's box is not finite in its max x: inf",
        ),
        (
            "10 10 40 20",
            "10 10 40 -inf",
            "the reader's box is not finite in its max y: -inf",
        ),
    ] {
        let (record, output) = (read(record), read(output));
        assert_eq!(
            super::labels::beyond_noise(&record, &output),
            [format!("line 1: {says}")],
            "{record:?} {output:?}"
        );
    }
    assert_eq!(
        super::labels::beyond_noise(&finite, &finite),
        Vec::<String>::new()
    );
}
