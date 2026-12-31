//! Behavioural tests of the renderer: determinism, raster output and pixel
//! level requirements.

use oa_geom::Rect;
use oa_notation::{Color, ConnectorKind, ElementContent, ElementKind, ProfileId};
use oa_render::{
    DiagramScene, DisplayList, Item, RasterOptions, RenderError, RenderMode, Renderer,
    SceneConnector, SceneElement, SvgOptions, base64_encode, rasterize, rasterize_hinted,
    rasterize_with, to_png, to_svg,
};
use oa_text::FontDb;

fn two_classes(profile: ProfileId) -> DiagramScene {
    let mut scene = DiagramScene {
        profile: Some(profile),
        ..DiagramScene::default()
    };
    scene.options.margin = 0.0;
    scene.elements.push(
        SceneElement::new("a", 0.0, 0.0, ElementContent::new(ElementKind::Class, "A"))
            .sized(90.0, 70.0),
    );
    scene.elements.push(
        SceneElement::new(
            "b",
            200.0,
            150.0,
            ElementContent::new(ElementKind::Class, "B"),
        )
        .sized(90.0, 70.0),
    );
    scene
        .connectors
        .push(SceneConnector::new(ConnectorKind::Association, "a", "b"));
    scene
}

/// FR-VIS-003, FR-VIS-204: rendering twice gives identical bytes.
#[test]
fn rendering_is_deterministic() {
    let scene = two_classes(ProfileId::GroupStyle);
    let first = Renderer::new(FontDb::bundled())
        .render(&scene, None)
        .unwrap();
    let second = Renderer::new(FontDb::bundled())
        .render(&scene, None)
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(
        to_svg(&first, &SvgOptions::default()),
        to_svg(&second, &SvgOptions::default())
    );
    assert_eq!(
        to_png(&first, 1.37).unwrap(),
        to_png(&second, 1.37).unwrap()
    );
    assert_eq!(first.to_json().unwrap(), second.to_json().unwrap());
}

/// The display list survives a serde round trip unchanged (D-05).
#[test]
fn display_list_round_trips_through_json() {
    let list = Renderer::new(FontDb::bundled())
        .render(&two_classes(ProfileId::Classic), None)
        .unwrap();
    let back = DisplayList::from_json(&list.to_json().unwrap()).unwrap();
    assert_eq!(back, list);
}

/// Raster smoke test: the PNG decodes to the expected size at two scales.
#[test]
fn png_has_the_scaled_size() {
    let list = Renderer::new(FontDb::bundled())
        .render(&two_classes(ProfileId::Flat), None)
        .unwrap();
    for scale in [1.0, 2.0] {
        let png = to_png(&list, scale).unwrap();
        let decoder = png::Decoder::new(std::io::Cursor::new(png));
        let reader = decoder.read_info().unwrap();
        let info = reader.info();
        // FR-VIS-308: 24-bit RGB without alpha.
        assert_eq!(info.color_type, png::ColorType::Rgb);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "test sizes"
        )]
        let expected = (
            (list.width * scale).ceil() as u32,
            (list.height * scale).ceil() as u32,
        );
        assert_eq!((info.width, info.height), expected);
    }
}

/// One class at (100, 100), 100 x 70, with the frame or without.
fn one_class(frame: bool) -> DiagramScene {
    let mut scene = DiagramScene {
        name: "Probe".to_owned(),
        kind: Some("class".to_owned()),
        profile: Some(ProfileId::GroupStyle),
        ..DiagramScene::default()
    };
    scene.options.frame = frame;
    scene.elements.push(
        SceneElement::new(
            "a",
            100.0,
            100.0,
            ElementContent::new(ElementKind::Class, "A"),
        )
        .sized(100.0, 70.0),
    );
    scene
}

/// Whether a pixel is darker than a light fill.
fn dark(p: Color) -> bool {
    u32::from(p.r) + u32::from(p.g) + u32::from(p.b) < 600
}

/// FR-VIS-295, FR-VIS-303, FR-VIS-304: the page of a saved image is the
/// baseline's. With the frame, the content lies 35 pixels from the left
/// edge and 17 below the tab at 100 percent, with 35 to the right and 30
/// below. At 1.37 the image is the page scaled and rounded, the content is
/// drawn at 41/30 and the frame line is one pixel, 8 in from the edges.
#[test]
fn saved_images_have_the_baselines_page() {
    let renderer = Renderer::new(FontDb::bundled());
    let framed = one_class(true);
    let list = renderer.render_at(&framed, None, 1.0).unwrap();
    let img = rasterize(&list, 1.0).unwrap();
    assert_eq!(img.width, 170);
    let tab = img.height - 70 - 17 - 24 - 6 - 6;
    let top = 6 + tab + 17;
    let middle = top + 35;
    assert!(dark(img.pixel(35, middle)) && !dark(img.pixel(34, middle)));
    assert!(dark(img.pixel(134, middle)) && !dark(img.pixel(133, middle)));
    assert!(dark(img.pixel(60, top)) && !dark(img.pixel(60, top - 1)));
    let half = img.height / 2;
    assert!(dark(img.pixel(6, half)) && !dark(img.pixel(5, half)));
    assert!(dark(img.pixel(164, half)) && !dark(img.pixel(165, half)));

    let list = renderer.render_at(&framed, None, 1.37).unwrap();
    let img = rasterize(&list, 1.0).unwrap();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "test sizes"
    )]
    let height = (f64::from(img_height(tab)) * 1.37).round() as u32;
    assert_eq!((img.width, img.height), (233, height));
    // 35 * 41 / 30 = 47.8: the left border is centred on pixel 48, the
    // right one (135 * 41 / 30 = 184.5) on pixel 184.
    let middle = img.height - 80;
    assert!(dark(img.pixel(48, middle)) && !dark(img.pixel(46, middle)));
    assert!(dark(img.pixel(184, middle)) && !dark(img.pixel(186, middle)));
    // The frame line is one pixel wide, 8 pixels in.
    let half = img.height / 2;
    assert!(dark(img.pixel(8, half)));
    assert!(!dark(img.pixel(7, half)) && !dark(img.pixel(9, half)));

    // Without the frame, the content has a 10 pixel margin.
    let list = renderer.render_at(&one_class(false), None, 1.0).unwrap();
    assert_eq!((list.width, list.height), (120.0, 90.0));
}

/// The height of the framed page of [`one_class`] at 100 percent.
fn img_height(tab: u32) -> u32 {
    6 + tab + 17 + 70 + 24 + 6
}

/// FR-VIS-006, FR-VIS-065: a 1 px border is one fully coloured pixel column
/// in the profile line colour.
#[test]
fn border_covers_whole_pixels() {
    let list = Renderer::new(FontDb::bundled())
        .render(&two_classes(ProfileId::GroupStyle), None)
        .unwrap();
    let img = rasterize(&list, 1.0).unwrap();
    assert_eq!(img.pixel(0, 35), Color::hex(0x9A_8484));
    assert_eq!(img.pixel(89, 35), Color::hex(0x9A_8484));
    assert_eq!(img.pixel(45, 0), Color::hex(0x9A_8484));
    // FR-VIS-059: the VP-B fill runs from #FDFAF7 on the left to darker on
    // the right.
    let left = img.pixel(1, 60);
    let right = img.pixel(88, 60);
    assert_eq!(left, Color::hex(0xFD_FAF7));
    assert!(right.r < left.r && right.g < left.g && right.b < left.b);
    // FR-VIS-068: the shadow lies right of the border.
    assert_eq!(img.pixel(91, 35), Color::hex(0xD1_D1D1));
}

/// FR-VIS-002: Basic mode draws solid fills and aliased lines.
#[test]
fn basic_mode_has_no_gradient_and_no_anti_aliasing() {
    let mut scene = two_classes(ProfileId::Classic);
    scene.options.render_mode = RenderMode::Basic;
    scene.options.shapes.shadows = false;
    let list = Renderer::new(FontDb::bundled())
        .render(&scene, None)
        .unwrap();
    assert!(!list.antialias);
    let img = rasterize(&list, 1.0).unwrap();
    // Uniform fill across the lower part of the class.
    let fill = img.pixel(2, 66);
    for x in 2..88 {
        assert_eq!(img.pixel(x, 66), fill, "x = {x}");
    }
    // The diagonal association contains only line and paper colours.
    let paper = Color::hex(0xFF_FBF0);
    for y in 80..140 {
        for x in 95..195 {
            let c = img.pixel(x, y);
            assert!(c == paper || c == Color::BLACK, "({x}, {y}) is {c}");
        }
    }
}

/// FR-VIS-061, FR-VIS-073: VP-D fills are solid and cast no shadow.
#[test]
fn flat_profile_has_solid_fill_and_no_shadow() {
    let list = Renderer::new(FontDb::bundled())
        .render(&two_classes(ProfileId::Flat), None)
        .unwrap();
    let img = rasterize(&list, 1.0).unwrap();
    assert_eq!(img.pixel(5, 66), img.pixel(80, 66));
    assert_eq!(img.pixel(92, 50), Color::WHITE);
}

#[test]
fn unknown_connector_end_is_an_error() {
    let mut scene = two_classes(ProfileId::Flat);
    scene.connectors.push(SceneConnector::new(
        ConnectorKind::Dependency,
        "a",
        "missing",
    ));
    let err = Renderer::new(FontDb::bundled())
        .render(&scene, None)
        .unwrap_err();
    assert!(matches!(err, RenderError::UnknownElement { .. }));
    assert!(err.to_string().contains("missing"));
}

#[test]
fn duplicate_element_ids_are_an_error() {
    let mut scene = two_classes(ProfileId::Flat);
    scene.elements[1].id = "a".into();
    assert!(matches!(
        Renderer::new(FontDb::bundled()).render(&scene, None),
        Err(RenderError::DuplicateElement(_))
    ));
}

/// Images in the display list are drawn by both back ends.
#[test]
fn images_are_drawn() {
    // A 2 x 1 PNG: red and blue.
    let mut png_bytes = Vec::new();
    {
        let mut e = png::Encoder::new(&mut png_bytes, 2, 1);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().unwrap();
        w.write_image_data(&[255, 0, 0, 0, 0, 255]).unwrap();
    }
    let list = DisplayList {
        version: oa_render::DISPLAY_LIST_VERSION,
        width: 40.0,
        height: 20.0,
        background: Color::WHITE,
        antialias: true,
        items: vec![Item::Image {
            rect: Rect::new(0.0, 0.0, 40.0, 20.0),
            png_base64: base64_encode(&png_bytes),
        }],
        glyphs: Vec::new(),
    };
    let img = rasterize(&list, 1.0).unwrap();
    assert!(img.pixel(2, 10).r > 200);
    assert!(img.pixel(37, 10).b > 200);
    assert!(to_svg(&list, &SvgOptions::default()).contains("data:image/png;base64,"));
}

/// FR-VIS-140: content that does not fit is clipped at the border.
#[test]
fn content_is_clipped_to_the_element() {
    let mut scene = DiagramScene::default();
    let mut el = ElementContent::new(ElementKind::Class, "AVeryLongNameThatDoesNotFit");
    el.compartments.push(oa_notation::Compartment::new(
        oa_notation::CompartmentKind::Attributes,
        (0..10)
            .map(|i| oa_notation::Feature::new(None, format!("a{i}: int")))
            .collect(),
    ));
    scene
        .elements
        .push(SceneElement::new("a", 0.0, 0.0, el).sized(60.0, 40.0));
    let list = Renderer::new(FontDb::bundled())
        .render(&scene, None)
        .unwrap();
    assert!(
        list.items
            .iter()
            .any(|i| matches!(i, Item::PushClip { .. }))
    );
}

fn glyph_origin(list: &DisplayList, text: &str) -> oa_geom::Point {
    list.items
        .iter()
        .find_map(|item| match item {
            Item::Glyphs(run) if run.text == text => Some(run.origin),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no text {text}"))
}

/// FR-VIS-259: a moved label keeps its offset from the default position.
#[test]
fn fr_vis_259_moved_labels_keep_their_offset() {
    let renderer = Renderer::new(FontDb::bundled());
    let mut scene = two_classes(ProfileId::Flat);
    scene.connectors[0].name = "owns".into();
    let before = glyph_origin(&renderer.render(&scene, None).unwrap(), "owns");
    scene.connectors[0].label_offsets.insert(
        oa_layout::LabelSlot::MiddleTop,
        oa_geom::Point::new(7.0, -5.0),
    );
    let after = glyph_origin(&renderer.render(&scene, None).unwrap(), "owns");
    assert!(
        (after.x - before.x - 7.0).abs() < 1e-9,
        "{before:?} {after:?}"
    );
    assert!(
        (after.y - before.y + 5.0).abs() < 1e-9,
        "{before:?} {after:?}"
    );
}

/// FR-VIS-271: stored attach points move the connector ends.
#[test]
fn fr_vis_271_stored_anchors_move_the_line() {
    let renderer = Renderer::new(FontDb::bundled());
    let mut scene = two_classes(ProfileId::Flat);
    // Straight down from the left part of A to the left part of B's top
    // edge would need B below A; put B right below A for a vertical line.
    scene.elements[1].x = 0.0;
    scene.connectors[0].source_anchor = Some(oa_geom::Point::new(-30.0, 0.0));
    scene.connectors[0].target_anchor = Some(oa_geom::Point::new(-30.0, 0.0));
    let list = renderer.render(&scene, None).unwrap();
    let line = list
        .items
        .iter()
        .find_map(|item| match item {
            Item::Stroke { path, .. } => path.bounds().filter(|b| b.width() < 2.0),
            _ => None,
        })
        .expect("a vertical connector line");
    // Margin 0: the content starts at x = 0, the anchor is at x = 15.
    assert!((line.left() - 15.0).abs() <= 0.5, "{line:?}");
}

/// The layout reports the geometry the display list was drawn with, in
/// diagram coordinates, so hit testing agrees with the picture.
#[test]
fn layout_matches_the_drawn_scene() {
    use oa_geom::Point;
    use oa_render::{Hit, HitOptions};
    let mut scene = two_classes(ProfileId::Classic);
    scene.options.margin = 6.0;
    scene.connectors[0].name = "places".into();
    let renderer = Renderer::new(FontDb::bundled());
    let plain = renderer.render(&scene, None).unwrap();
    let (list, layout) = renderer.render_with_layout(&scene, None).unwrap();
    assert_eq!(plain, list);
    assert_eq!(layout.origin, Point::new(-6.0, -6.0));
    assert_eq!(layout.elements.len(), 2);
    assert_eq!(layout.elements[1].rect, Rect::new(200.0, 150.0, 90.0, 70.0));
    let line = &layout.connectors[0];
    assert_eq!((line.source.as_str(), line.target.as_str()), ("a", "b"));
    assert!(line.points.len() >= 2);
    assert_eq!(line.labels.len(), 1);
    let none: [String; 0] = [];
    let options = HitOptions {
        tolerance: 3.0,
        handle_size: 8.0,
        selected: &none,
    };
    let middle = line.points[0].midpoint(line.points[line.points.len() - 1]);
    assert!(matches!(
        layout.hit(middle, &options),
        Some(Hit::Connector { .. } | Hit::Label { .. })
    ));
    assert_eq!(
        layout.hit(Point::new(250.0, 200.0), &options),
        Some(Hit::Element {
            element: "b".into()
        })
    );
}

/// FR-VIS-177: flows meet a Fork/Join bar at a right angle, level with
/// the element they come from (`simpleactivitydiagram.png`).
#[test]
fn fr_vis_177_flows_meet_join_bars_at_right_angles() {
    let mut scene = DiagramScene::default();
    scene.elements.push(
        SceneElement::new(
            "a",
            0.0,
            100.0,
            ElementContent::new(ElementKind::Action, "A"),
        )
        .sized(70.0, 34.0),
    );
    scene.elements.push(
        SceneElement::new(
            "j",
            200.0,
            60.0,
            ElementContent::new(ElementKind::ForkJoin, ""),
        )
        .sized(6.0, 120.0),
    );
    scene
        .connectors
        .push(SceneConnector::new(ConnectorKind::Flow, "a", "j"));
    let (_, layout) = Renderer::new(FontDb::bundled())
        .render_with_layout(&scene, None)
        .unwrap();
    let points = &layout.connectors[0].points;
    let (first, last) = (points[0], points[points.len() - 1]);
    assert!((first.y - last.y).abs() < 1e-9, "{points:?}");
    assert!((last.x - 200.5).abs() <= 1.0, "{points:?}");
}

/// FR-VIS-008: ClearType smoothing gives black text coloured fringes, while
/// grey-scale smoothing keeps every text pixel neutral; shapes are drawn
/// the same way in both.
#[test]
fn fr_vis_008_cleartype_text_has_coloured_fringes() {
    let mut scene = DiagramScene::default();
    scene.options.background = Some(Color::WHITE);
    scene.elements.push(
        SceneElement::new("n", 0.0, 0.0, ElementContent::new(ElementKind::Text, ""))
            .sized(200.0, 40.0),
    );
    scene.elements[0].content.notes = "Illuminated limits".into();
    let list = Renderer::new(FontDb::bundled())
        .render(&scene, Some(ProfileId::Classic))
        .unwrap();
    let gray = rasterize_with(&list, 1.0, &RasterOptions::GRAYSCALE).unwrap();
    let clear = rasterize_with(&list, 1.0, &RasterOptions::default()).unwrap();
    let pixels = |img: &oa_render::RgbImage| {
        (0..img.height)
            .flat_map(|y| (0..img.width).map(move |x| (x, y)))
            .map(|(x, y)| img.pixel(x, y))
            .collect::<Vec<_>>()
    };
    let neutral = |c: &Color| c.r == c.g && c.g == c.b;
    assert!(pixels(&gray).iter().all(neutral));
    let coloured = pixels(&clear).iter().filter(|c| !neutral(c)).count();
    assert!(coloured > 20, "{coloured}");
    assert_eq!(gray.width, clear.width);
    assert_eq!(rasterize(&list, 1.0).unwrap(), gray);
}

/// FR-VIS-008: hinted ClearType text puts the baseline and the tops of
/// flat letters on whole pixels, so a row of "H" has no partly covered row
/// at its top or bottom, and every channel value of black text on white is
/// one of GDI's seven levels.
#[test]
fn fr_vis_008_hinted_text_has_sharp_horizontal_edges() {
    let mut scene = DiagramScene::default();
    scene.options.background = Some(Color::WHITE);
    scene.elements.push(
        SceneElement::new("n", 0.0, 0.0, ElementContent::new(ElementKind::Text, ""))
            .sized(200.0, 40.0),
    );
    scene.elements[0].content.notes = "HHHH".into();
    let renderer = Renderer::new(FontDb::bundled());
    // Upright text: the default profile draws text elements in italics.
    let list = renderer.render(&scene, Some(ProfileId::Classic)).unwrap();
    let img = rasterize_hinted(&list, 1.0, &RasterOptions::default(), renderer.fonts()).unwrap();
    let levels = [0x00, 0x3A, 0x66, 0x90, 0xB6, 0xDB, 0xFF];
    let mut ink_rows = Vec::new();
    for y in 0..img.height {
        let row: Vec<Color> = (0..img.width).map(|x| img.pixel(x, y)).collect();
        for c in &row {
            for v in [c.r, c.g, c.b] {
                assert!(levels.contains(&v), "{v:02X} at row {y}");
            }
        }
        // Stems run through every inked row at five sixths or more: no row
        // is lighter for being partly covered.
        if row.iter().any(|c| c.g < 0xFF) {
            ink_rows.push(row.iter().map(|c| c.g).min().unwrap_or(0xFF));
        }
    }
    assert!(ink_rows.len() >= 5, "{ink_rows:?}");
    assert!(ink_rows.iter().all(|&g| g <= 0x3A), "{ink_rows:?}");
}

/// The glyph runs of a display list: text, origin and style flags.
fn runs(list: &DisplayList) -> Vec<(String, f64, f64, bool, bool)> {
    list.items
        .iter()
        .filter_map(|i| match i {
            Item::Glyphs(r) => Some((r.text.clone(), r.origin.x, r.size, r.bold, r.italic)),
            _ => None,
        })
        .collect()
}

/// FR-VIS-189: list bullets start at the text's left edge, 11 px further
/// in per nested level, and list text starts 30 px in at every level, as
/// in Enterprise Architect 17.2.
#[test]
fn fr_vis_189_list_layout_is_enterprise_architects() {
    let mut scene = DiagramScene::default();
    let mut note = ElementContent::new(ElementKind::Note, "");
    note.notes_rich =
        oa_notation::parse_rich("Top<ul><li>One</li><li>Two<ul><li>Deep</li></ul></li></ul>");
    scene
        .elements
        .push(SceneElement::new("n", 0.0, 0.0, note).sized(200.0, 100.0));
    let list = Renderer::new(FontDb::bundled())
        .render(&scene, None)
        .unwrap();
    let runs = runs(&list);
    let x = |text: &str| {
        runs.iter()
            .find(|r| r.0.trim_end() == text)
            .map_or_else(|| panic!("{text} in {runs:?}"), |r| r.1)
    };
    let left = x("Top");
    let bullets: Vec<f64> = runs
        .iter()
        .filter(|r| r.0 == "\u{2022}")
        .map(|r| r.1)
        .collect();
    assert_eq!(bullets.len(), 3, "{runs:?}");
    assert!((bullets[0] - left).abs() < 1e-9 && (bullets[1] - left).abs() < 1e-9);
    assert!((bullets[2] - left - 11.0).abs() < 1e-9);
    for text in ["One", "Two", "Deep"] {
        assert!((x(text) - left - 30.0).abs() < 1e-9, "{text}");
    }
}

/// FR-VIS-015: an element's own font face brings its size (stored in
/// tenths of a point) and styles to the name and the features; the name
/// loses its bold when the element's font is not bold.
#[test]
fn fr_vis_015_element_font_applies_face_size_and_styles() {
    let mut scene = DiagramScene::default();
    let mut class = ElementContent::new(ElementKind::Class, "Styled");
    class.compartments.push(oa_notation::Compartment::new(
        oa_notation::CompartmentKind::Attributes,
        vec![oa_notation::Feature::new(
            Some(oa_notation::Visibility::Private),
            "name: String",
        )],
    ));
    let mut el = SceneElement::new("c", 0.0, 0.0, class).sized(160.0, 80.0);
    el.appearance = oa_notation::Appearance {
        font_family: Some("Carlito".into()),
        font_size_pt: Some(12.0),
        font_bold: Some(false),
        font_italic: Some(true),
        ..oa_notation::Appearance::default()
    };
    scene.elements.push(el);
    let list = Renderer::new(FontDb::bundled())
        .render(&scene, None)
        .unwrap();
    let runs = runs(&list);
    assert_ne!(runs.len(), 0);
    for (text, _, size, bold, italic) in &runs {
        assert!((size - 16.0).abs() < 1e-9, "{text}: {size}");
        assert!(!bold && *italic, "{text}");
    }
}

/// FR-VIS-124: an element with a font of its own widens the visibility
/// column with that font, as Enterprise Architect 17.2 does (31 px for
/// Calibri 14 pt at 100 percent); other elements keep the 17 px column.
#[test]
fn fr_vis_124_element_font_widens_the_visibility_column() {
    let class = |name: &str, x: f64, face: Option<&str>| {
        let mut c = ElementContent::new(ElementKind::Class, name);
        c.compartments.push(oa_notation::Compartment::new(
            oa_notation::CompartmentKind::Attributes,
            vec![oa_notation::Feature::new(
                Some(oa_notation::Visibility::Private),
                format!("{name}Field"),
            )],
        ));
        let mut el = SceneElement::new(name, x, 0.0, c).sized(200.0, 90.0);
        if let Some(face) = face {
            el.appearance = oa_notation::Appearance {
                font_family: Some(face.into()),
                font_size_pt: Some(14.0),
                ..oa_notation::Appearance::default()
            };
        }
        el
    };
    let mut scene = DiagramScene::default();
    scene.elements.push(class("Plain", 0.0, None));
    scene.elements.push(class("Big", 300.0, Some("Carlito")));
    let list = Renderer::new(FontDb::bundled())
        .render(&scene, None)
        .unwrap();
    let runs = runs(&list);
    let column = |name: &str| {
        let text = runs
            .iter()
            .find(|r| r.0 == format!("{name}Field"))
            .unwrap_or_else(|| panic!("no {name} feature"));
        let mark = runs
            .iter()
            .filter(|r| r.0 == "-" && r.1 < text.1)
            .map(|r| r.1)
            .fold(f64::NEG_INFINITY, f64::max);
        text.1 - mark
    };
    assert!((column("Plain") - 17.0).abs() < 1e-9, "{}", column("Plain"));
    let big = column("Big");
    assert!((29.0..=33.0).contains(&big), "{big}");
}

/// FR-VIS-083, FR-VIS-084: Enterprise Architect's communication Messages
/// are centred on the middle of their link, moved by their stored offset,
/// coloured by their group, and a reply is dashed (8 px, a 3 px gap, then
/// drawn to the head).
#[test]
fn fr_vis_083_communication_messages_are_drawn_as_enterprise_architect_draws_them() {
    let renderer = Renderer::new(FontDb::bundled());
    let mut scene = DiagramScene {
        profile: Some(ProfileId::Standard),
        ..DiagramScene::default()
    };
    scene.options.margin = 0.0;
    for (id, x) in [("p", 0.0), ("q", 300.0)] {
        scene.elements.push(
            SceneElement::new(id, x, 0.0, ElementContent::new(ElementKind::Object, id))
                .sized(90.0, 50.0),
        );
    }
    let mut link = SceneConnector::new(ConnectorKind::Association, "p", "q");
    link.messages = vec![
        oa_render::LinkMessage {
            label: "1: fwd()".into(),
            synchronous: true,
            ..oa_render::LinkMessage::default()
        },
        oa_render::LinkMessage {
            label: "2: ok()".into(),
            reverse: true,
            reply: true,
            offset: (0, 20),
            ..oa_render::LinkMessage::default()
        },
    ];
    scene.connectors.push(link);
    let list = renderer.render(&scene, None).unwrap();
    let run = |text: &str| {
        list.items
            .iter()
            .find_map(|item| match item {
                Item::Glyphs(run) if run.text == text => Some(run.clone()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no text {text}"))
    };
    let (first, second) = (run("1: fwd()"), run("2: ok()"));
    assert_eq!(first.color, Color::hex(0x00_0000));
    assert_eq!(second.color, Color::hex(0x80_0000));
    // Both are centred on the middle of the link, the second 20 px lower.
    let middle = |r: &oa_render::GlyphRun| r.origin.x + (r.width / 2.0).floor();
    assert!(
        (middle(&first) - middle(&second)).abs() <= 1.0,
        "{first:?} {second:?}"
    );
    assert!((second.origin.y - first.origin.y - 20.0).abs() < 1e-9);
    // The reply's shaft: two strokes in its colour, 8 px and then 13 px.
    let lengths: Vec<f64> = list
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Stroke { path, stroke } if stroke.color == Color::hex(0x80_0000) => {
                let b = path.bounds()?;
                (b.height() < 1e-9).then_some(b.width())
            }
            _ => None,
        })
        .collect();
    assert_eq!(lengths, [8.0, 13.0], "{lengths:?}");
}

/// The shaft of the only Message on a link from `p` to `q` placed `(dx, dy)`
/// apart, its label's left and right edges, and the link's middle and
/// direction.
fn sloping_message(
    dx: f64,
    dy: f64,
) -> (
    (oa_geom::Point, oa_geom::Point),
    (f64, f64),
    oa_geom::Point,
    oa_geom::Point,
) {
    let renderer = Renderer::new(FontDb::bundled());
    let mut scene = DiagramScene {
        profile: Some(ProfileId::Standard),
        ..DiagramScene::default()
    };
    scene.options.margin = 0.0;
    for (id, x, y) in [("p", 300.0, 300.0), ("q", 300.0 + dx, 300.0 + dy)] {
        scene.elements.push(
            SceneElement::new(id, x, y, ElementContent::new(ElementKind::Object, id))
                .sized(90.0, 50.0),
        );
    }
    let mut link = SceneConnector::new(ConnectorKind::Association, "p", "q");
    link.messages = vec![oa_render::LinkMessage {
        label: "1: fwd()".into(),
        synchronous: true,
        ..oa_render::LinkMessage::default()
    }];
    scene.connectors.push(link);
    let list = renderer.render(&scene, None).expect("renders");
    // Straight strokes: the link, then the Message's shaft.
    let lines: Vec<(oa_geom::Point, oa_geom::Point)> = list
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Stroke { path, .. } => match path.elements() {
                [oa_geom::PathEl::MoveTo(a), oa_geom::PathEl::LineTo(b)] => Some((*a, *b)),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let (link, shaft) = (lines[0], lines[1]);
    assert!(link.0.distance_to(link.1) > 100.0, "{lines:?}");
    let label = list
        .items
        .iter()
        .find_map(|item| match item {
            Item::Glyphs(run) if run.text == "1: fwd()" => {
                Some((run.origin.x, run.origin.x + run.width))
            }
            _ => None,
        })
        .expect("a label");
    let middle = link.0.midpoint(link.1);
    (shaft, label, middle, (link.1 - link.0).normalize())
}

#[test]
fn fr_vis_083_messages_on_sloping_links_are_placed_as_enterprise_architect_places_them() {
    let along = |(a, b): (oa_geom::Point, oa_geom::Point), link: oa_geom::Point| {
        let u = (b - a).normalize();
        assert!((u - link).length() < 1e-9, "{u:?} along {link:?}");
        a.distance_to(b)
    };
    // A link rising 0.2: the arrow follows the link past the label.
    let (shaft, (_, right), _, link) = sloping_message(250.0, 50.0);
    assert!((along(shaft, link) - 22.0).abs() < 1e-9);
    assert!(shaft.0.x > right, "{shaft:?} past {right}");
    // Rising 0.4 going down: the arrow points at the label's lower left
    // corner, below the link.
    let (shaft, (left, _), middle, link) = sloping_message(250.0, 100.0);
    along(shaft, link);
    assert!(
        (left - 5.0 - shaft.1.x).abs() < 1.0,
        "{shaft:?} before {left}"
    );
    assert!(shaft.1.y > middle.y.floor(), "{shaft:?} below {middle:?}");
    // Rising 2.2: the label beside the link on the left, the arrow on the
    // right, before the middle as beside an upright link.
    let (shaft, (_, right), middle, link) = sloping_message(100.0, 220.0);
    along(shaft, link);
    assert!(
        right <= middle.x.floor() + 1.0,
        "{right} left of {middle:?}"
    );
    assert!(
        (shaft.1.y - (middle.y.floor() - 11.0)).abs() < 1.0,
        "{shaft:?}"
    );
    assert!(shaft.1.x > middle.x - 11.0 * link.x / link.y, "{shaft:?}");
}

/// SRS table of connector notation, State Transition: a Transition's effect joins its trigger and guard on one line
/// up to the length Enterprise Architect 17.2 keeps there, and starts a line
/// of its own beyond it.
#[test]
fn transition_long_effects_start_a_line_of_their_own() {
    let renderer = Renderer::new(FontDb::bundled());
    let mut scene = two_classes(ProfileId::Standard);
    let c = &mut scene.connectors[0];
    c.kind = ConnectorKind::Flow;
    c.transition = true;
    c.trigger = "ev".into();
    c.guard = "g".into();
    c.effect = "x".repeat(10);
    let list = renderer.render(&scene, None).unwrap();
    let _ = glyph_origin(&list, "ev [g] /xxxxxxxxxx");
    scene.connectors[0].effect = "x".repeat(11);
    let list = renderer.render(&scene, None).unwrap();
    let first = glyph_origin(&list, "ev [g]");
    let second = glyph_origin(&list, "/xxxxxxxxxxx");
    assert!(second.y > first.y, "{first:?} {second:?}");
}
