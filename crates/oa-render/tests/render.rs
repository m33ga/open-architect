//! Behavioural tests of the renderer: determinism, raster output and pixel
//! level requirements.

use oa_geom::Rect;
use oa_notation::{Color, ConnectorKind, ElementContent, ElementKind, ProfileId};
use oa_render::{
    DiagramScene, DisplayList, Item, RasterOptions, RenderError, RenderMode, Renderer,
    SceneConnector, SceneElement, SvgOptions, base64_encode, rasterize, rasterize_with, to_png,
    to_svg,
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
