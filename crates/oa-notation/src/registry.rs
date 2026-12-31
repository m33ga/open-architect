//! The notation registry (D-07): the metamodel (element, connector and
//! diagram types and their rules), the drawing definitions with default and
//! minimum sizes, and the shapes that draw them.

use std::collections::BTreeMap;

use crate::toolbox::Toolboxes;

use oa_geom::{Outline, Rect, Size};

use crate::shapes::{
    ActorShape, BoundaryShape, ClassifierShape, Icon, InterfaceCircleShape, NativeShape, NoteShape,
    PackageShape, TextShape, UseCaseShape,
};
use crate::{
    ConnectorKind, ConnectorTypeDef, DrawOp, ElementContent, ElementKind, Metamodel, ShapeContext,
};

/// The built-in definition of an element type.
#[derive(Debug, Clone, PartialEq)]
pub struct ElementTypeDef {
    /// Kind.
    pub kind: ElementKind,
    /// Display name.
    pub name: &'static str,
    /// Keyword shown in the name compartment, for example `interface`.
    pub keyword: Option<&'static str>,
    /// Size of a new element at 100 percent zoom (Table VIS-T4,
    /// FR-VIS-148).
    pub default_size: Size,
    /// Smallest size the element may be resized to (FR-VIS-151).
    pub min_size: Size,
    /// Registered shape that draws the element.
    pub shape: &'static str,
}

/// Shape id of the Interface circle notation.
pub const INTERFACE_CIRCLE_SHAPE: &str = "interface-circle";
/// Default size of an Interface in circle notation (Table VIS-T4).
pub const INTERFACE_CIRCLE_SIZE: Size = Size::new(20.0, 20.0);

/// The registry of the metamodel, the drawing definitions and the shapes.
#[derive(Debug)]
pub struct NotationRegistry {
    metamodel: Metamodel,
    toolboxes: Toolboxes,
    elements: BTreeMap<ElementKind, ElementTypeDef>,
    connectors: BTreeMap<ConnectorKind, ConnectorTypeDef>,
    shapes: BTreeMap<String, Box<dyn NativeShape>>,
}

impl Default for NotationRegistry {
    fn default() -> Self {
        Self::builtin()
    }
}

const fn def(
    kind: ElementKind,
    name: &'static str,
    keyword: Option<&'static str>,
    size: (f64, f64),
    min: (f64, f64),
    shape: &'static str,
) -> ElementTypeDef {
    ElementTypeDef {
        kind,
        name,
        keyword,
        default_size: Size::new(size.0, size.1),
        min_size: Size::new(min.0, min.1),
        shape,
    }
}

impl NotationRegistry {
    /// An empty registry, to which data and shapes are added.
    pub fn empty() -> Self {
        Self {
            metamodel: Metamodel::default(),
            toolboxes: Toolboxes::default(),
            elements: BTreeMap::new(),
            connectors: BTreeMap::new(),
            shapes: BTreeMap::new(),
        }
    }

    /// The built-in UML notation.
    #[expect(clippy::too_many_lines, reason = "the built-in table is data")]
    pub fn builtin() -> Self {
        use ElementKind as K;
        let mut r = Self::empty();
        r.metamodel = Metamodel::uml();
        r.toolboxes = Toolboxes::uml();
        let classifier = |keyword, icon, node| ClassifierShape {
            keyword,
            icon,
            node,
            name_top: false,
        };
        r.register_shape("class", classifier(None, Icon::None, false));
        r.register_shape(
            "object",
            ClassifierShape {
                name_top: true,
                ..classifier(None, Icon::None, false)
            },
        );
        r.register_shape("classifier", classifier(None, Icon::None, false));
        r.register_shape("placeholder", classifier(None, Icon::None, false));
        for (id, kw) in [
            ("interface", "interface"),
            ("enumeration", "enumeration"),
            ("data-type", "dataType"),
            ("primitive-type", "primitive"),
            ("signal", "signal"),
            ("device", "device"),
            ("execution-environment", "executionEnvironment"),
            ("requirement", "requirement"),
            ("deployment-specification", "deployment spec"),
        ] {
            let node = matches!(id, "device" | "execution-environment");
            r.register_shape(id, classifier(Some(kw), Icon::None, node));
        }
        r.register_shape("component", classifier(None, Icon::Component, false));
        r.register_shape("artifact", classifier(None, Icon::Artifact, false));
        r.register_shape("node", classifier(None, Icon::None, true));
        r.register_shape("package", PackageShape);
        r.register_shape("note", NoteShape);
        r.register_shape("text", TextShape);
        r.register_shape("boundary", BoundaryShape);
        r.register_shape("actor", ActorShape);
        r.register_shape("use-case", UseCaseShape);
        r.register_shape(INTERFACE_CIRCLE_SHAPE, InterfaceCircleShape);

        // Table VIS-T4. Values marked [unverified] in the SRS are provisional.
        let rect_min = (20.0, 20.0);
        for d in [
            def(K::Class, "Class", None, (90.0, 70.0), rect_min, "class"),
            def(
                K::Interface,
                "Interface",
                Some("interface"),
                (90.0, 70.0),
                rect_min,
                "interface",
            ),
            def(
                K::Enumeration,
                "Enumeration",
                Some("enumeration"),
                (90.0, 70.0),
                rect_min,
                "enumeration",
            ),
            def(
                K::DataType,
                "Data Type",
                Some("dataType"),
                (90.0, 70.0),
                rect_min,
                "data-type",
            ),
            def(
                K::PrimitiveType,
                "Primitive",
                Some("primitive"),
                (90.0, 70.0),
                rect_min,
                "primitive-type",
            ),
            def(
                K::Signal,
                "Signal",
                Some("signal"),
                (90.0, 70.0),
                rect_min,
                "signal",
            ),
            def(K::Object, "Object", None, (90.0, 50.0), rect_min, "object"),
            def(
                K::Package,
                "Package",
                None,
                (90.0, 70.0),
                (30.0, 30.0),
                "package",
            ),
            def(K::Note, "Note", None, (120.0, 60.0), (20.0, 20.0), "note"),
            def(K::Text, "Text", None, (90.0, 20.0), (10.0, 10.0), "text"),
            def(
                K::Boundary,
                "Boundary",
                None,
                (200.0, 200.0),
                (30.0, 30.0),
                "boundary",
            ),
            def(
                K::Constraint,
                "Constraint",
                None,
                (120.0, 60.0),
                (20.0, 20.0),
                "note",
            ),
            def(K::Actor, "Actor", None, (30.0, 60.0), (10.0, 20.0), "actor"),
            def(
                K::UseCase,
                "Use Case",
                None,
                (90.0, 50.0),
                (20.0, 10.0),
                "use-case",
            ),
            def(
                K::Component,
                "Component",
                None,
                (90.0, 60.0),
                rect_min,
                "component",
            ),
            def(K::Node, "Node", None, (90.0, 90.0), (30.0, 30.0), "node"),
            def(
                K::Device,
                "Device",
                Some("device"),
                (90.0, 90.0),
                (30.0, 30.0),
                "device",
            ),
            def(
                K::ExecutionEnvironment,
                "Execution Environment",
                Some("executionEnvironment"),
                (90.0, 90.0),
                (30.0, 30.0),
                "execution-environment",
            ),
            def(
                K::Artifact,
                "Artifact",
                None,
                (90.0, 60.0),
                rect_min,
                "artifact",
            ),
            def(
                K::DeploymentSpecification,
                "Deployment Specification",
                Some("deployment spec"),
                (90.0, 60.0),
                rect_min,
                "deployment-specification",
            ),
            def(
                K::Requirement,
                "Requirement",
                None,
                (90.0, 60.0),
                rect_min,
                "classifier",
            ),
            def(
                K::Placeholder,
                "Element",
                None,
                (90.0, 70.0),
                rect_min,
                "placeholder",
            ),
        ] {
            r.elements.insert(d.kind, d);
        }
        crate::uml_shapes::register(&mut r);
        for kind in ConnectorKind::ALL {
            r.connectors.insert(kind, ConnectorTypeDef::of(kind));
        }
        r
    }

    /// The metamodel: element, connector and diagram types by stored name,
    /// with the connection and nesting rules.
    pub fn metamodel(&self) -> &Metamodel {
        &self.metamodel
    }

    /// The metamodel, for adding types and rules.
    pub fn metamodel_mut(&mut self) -> &mut Metamodel {
        &mut self.metamodel
    }

    /// The Toolbox pages of every diagram type (FR-DGM-217).
    pub fn toolboxes(&self) -> &Toolboxes {
        &self.toolboxes
    }

    /// The Toolbox pages, for adding pages.
    pub fn toolboxes_mut(&mut self) -> &mut Toolboxes {
        &mut self.toolboxes
    }

    /// The default size of a new diagram object of a stored element type
    /// (FR-VIS-148, Table VIS-T4).
    pub fn type_default_size(&self, element_type: &str) -> Size {
        self.metamodel.default_size(element_type, |kind| {
            self.element(kind)
                .map_or(Size::new(90.0, 70.0), |d| d.default_size)
        })
    }

    /// Registers or replaces a shape under `id`.
    pub fn register_shape(&mut self, id: &str, shape: impl NativeShape + 'static) {
        self.shapes.insert(id.to_owned(), Box::new(shape));
    }

    /// Registers or replaces an element type.
    pub fn register_element(&mut self, def: ElementTypeDef) {
        self.elements.insert(def.kind, def);
    }

    /// The definition of an element kind.
    pub fn element(&self, kind: ElementKind) -> Option<&ElementTypeDef> {
        self.elements.get(&kind)
    }

    /// The definition of a connector kind.
    pub fn connector(&self, kind: ConnectorKind) -> Option<&ConnectorTypeDef> {
        self.connectors.get(&kind)
    }

    /// Every element type definition.
    pub fn element_types(&self) -> impl Iterator<Item = &ElementTypeDef> {
        self.elements.values()
    }

    /// A registered shape.
    pub fn shape(&self, id: &str) -> Option<&dyn NativeShape> {
        self.shapes.get(id).map(AsRef::as_ref)
    }

    fn shape_for(&self, el: &ElementContent) -> Option<&dyn NativeShape> {
        if el.frames_diagram {
            return self.shape(crate::uml_shapes::OWNER_FRAME_SHAPE);
        }
        if el.kind == ElementKind::Interface && el.circle_notation {
            return self.shape(INTERFACE_CIRCLE_SHAPE);
        }
        if el.kind == ElementKind::UseCase && el.rectangle_notation {
            return self.shape(crate::uml_shapes::USE_CASE_RECTANGLE_SHAPE);
        }
        self.shape(self.element(el.kind)?.shape)
    }

    /// The default size of a new element (FR-VIS-148).
    pub fn default_size(&self, el: &ElementContent) -> Size {
        if el.kind == ElementKind::Interface && el.circle_notation {
            return INTERFACE_CIRCLE_SIZE;
        }
        self.element(el.kind)
            .map_or(Size::new(90.0, 70.0), |d| d.default_size)
    }

    /// Draws an element in `rect`.
    pub fn draw(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Vec<DrawOp> {
        let mut ops = self
            .shape_for(el)
            .map_or_else(Vec::new, |s| s.draw(ctx, el, rect));
        ops.extend(crate::shapes::from_label(ctx, el, rect));
        ops
    }

    /// The attachment outline of an element in `rect`.
    pub fn outline(&self, ctx: &ShapeContext<'_>, el: &ElementContent, rect: Rect) -> Outline {
        self.shape_for(el)
            .map_or(Outline::Rect(rect), |s| s.outline(ctx, el, rect))
    }

    /// The smallest size showing all content, never below the minimum size
    /// (FR-VIS-151).
    pub fn content_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let min = self.element(el.kind).map_or(Size::ZERO, |d| d.min_size);
        self.shape_for(el)
            .map_or(min, |s| s.content_size(ctx, el).max(min))
    }

    /// The size an element stored at `stored` is drawn at: Enterprise
    /// Architect draws a Package no narrower than its tab and contents.
    pub fn drawn_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent, stored: Size) -> Size {
        self.shape_for(el)
            .map_or(stored, |s| s.drawn_size(ctx, el, stored))
    }

    /// The area Enterprise Architect counts for the label of an element in
    /// `rect` when it sizes a saved image, if not the drawn text.
    pub fn page_label(
        &self,
        ctx: &ShapeContext<'_>,
        el: &ElementContent,
        rect: Rect,
    ) -> Option<Rect> {
        self.shape_for(el)?.page_label(ctx, el, rect)
    }

    /// Autosize (FR-VIS-149): the default size, or the content size where
    /// that is larger. Fixed-proportion icon shapes keep their default.
    pub fn auto_size(&self, ctx: &ShapeContext<'_>, el: &ElementContent) -> Size {
        let default = self.default_size(el);
        if matches!(el.kind, ElementKind::Actor)
            || el.circle_notation
            || crate::uml_shapes::fixed_size(el.kind)
        {
            return default;
        }
        let content = self.content_size(ctx, el);
        if el.kind == ElementKind::UseCase && !el.rectangle_notation {
            // Use Cases grow proportionally (FR-VIS-152).
            let scale = (content.width / default.width)
                .max(content.height / default.height)
                .max(1.0);
            return Size::new(
                (default.width * scale).ceil(),
                (default.height * scale).ceil(),
            );
        }
        default.max(content)
    }
}

#[cfg(test)]
mod tests {
    use oa_geom::{Outline, Rect, Size};
    use oa_text::FontDb;

    use super::NotationRegistry;
    use crate::{
        Appearance, Compartment, CompartmentKind, ConnectorKind, DrawOp, ElementContent,
        ElementKind, ElementStyle, Feature, NoteStyle, ProfileId, ShapeContext, ShapeOptions,
        Visibility, VisualProfile,
    };

    fn ctx<'a>(
        fonts: &'a FontDb,
        profile: &'a VisualProfile,
        options: &'a ShapeOptions,
        kind: ElementKind,
    ) -> ShapeContext<'a> {
        ShapeContext {
            fonts,
            profile,
            options,
            style: ElementStyle::resolve(profile, kind, options, &Appearance::default(), false),
        }
    }

    #[test]
    fn every_kind_has_a_definition_and_a_shape() {
        let r = NotationRegistry::builtin();
        for kind in ElementKind::ALL {
            let d = r.element(kind).unwrap();
            assert!(r.shape(d.shape).is_some(), "{kind:?}");
        }
        for kind in ConnectorKind::ALL {
            assert!(r.connector(kind).is_some());
        }
    }

    #[test]
    fn fr_vis_148_class_default_is_90_by_70() {
        let r = NotationRegistry::builtin();
        assert_eq!(
            r.element(ElementKind::Class).unwrap().default_size,
            Size::new(90.0, 70.0)
        );
    }

    #[test]
    fn fr_vis_149_autosize_grows_for_long_names() {
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::GroupStyle);
        let o = ShapeOptions::default();
        let c = ctx(&fonts, &p, &o, ElementKind::Class);
        let short = ElementContent::new(ElementKind::Class, "A");
        assert_eq!(r.auto_size(&c, &short), Size::new(90.0, 70.0));
        let mut long = ElementContent::new(ElementKind::Class, "AVeryLongClassNameIndeed");
        long.compartments.push(Compartment::new(
            CompartmentKind::Attributes,
            (0..5)
                .map(|i| Feature::new(Some(Visibility::Private), format!("attribute{i}: String")))
                .collect(),
        ));
        let size = r.auto_size(&c, &long);
        assert!(size.width > 90.0 && size.height > 70.0, "{size:?}");
    }

    #[test]
    fn fr_vis_021_static_features_are_underlined() {
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Classic);
        let o = ShapeOptions::default();
        let c = ctx(&fonts, &p, &o, ElementKind::Class);
        let mut el = ElementContent::new(ElementKind::Class, "Counter");
        let mut f = Feature::new(Some(Visibility::Public), "count: int");
        f.is_static = true;
        el.compartments
            .push(Compartment::new(CompartmentKind::Attributes, vec![f]));
        let ops = r.draw(&c, &el, Rect::new(0.0, 0.0, 120.0, 80.0));
        assert!(ops.iter().any(|op| matches!(
            op,
            DrawOp::Text { text, style, .. } if text == "count: int" && style.underline
        )));
    }

    /// FR-VIS-203: a stored label offset moves the outside label of an
    /// embedded element; a hidden label is not drawn.
    #[test]
    fn fr_vis_203_stored_labels_move_or_hide() {
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Classic);
        let o = ShapeOptions::default();
        let c = ctx(&fonts, &p, &o, ElementKind::Port);
        let rect = Rect::new(100.0, 100.0, 15.0, 15.0);
        let origin = |el: &ElementContent| {
            r.draw(&c, el, rect).into_iter().find_map(|op| match op {
                DrawOp::Text { origin, .. } => Some(origin),
                _ => None,
            })
        };
        let mut el = ElementContent::new(ElementKind::Port, "p1");
        el.side = Some(crate::Side::Left);
        let at = origin(&el).unwrap();
        el.label_offset = Some(oa_geom::Point::new(7.0, -3.0));
        let moved = origin(&el).unwrap();
        assert!((moved.x - at.x - 7.0).abs() < 1e-9 && (moved.y - at.y + 3.0).abs() < 1e-9);
        el.label_hidden = true;
        assert_eq!(origin(&el), None);
    }

    /// FR-VIS-303: the page counts a Port's label as its stored box near
    /// the Port (probe5, Enterprise Architect 17.2 at 100 percent).
    #[test]
    fn fr_vis_303_a_port_label_counts_as_its_stored_box() {
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Standard);
        let o = ShapeOptions::default();
        let c = ctx(&fonts, &p, &o, ElementKind::Port);
        let rect = Rect::new(92.0, 150.0, 15.0, 15.0);
        let mut el = ElementContent::new(ElementKind::Port, "averyveryverylongname");
        el.label_size = Some(Size::new(100.0, 14.0));
        el.side = Some(crate::Side::Left);
        assert_eq!(r.page_label(&c, &el, rect).map(|b| b.left()), Some(5.0));
        el.side = Some(crate::Side::Right);
        assert_eq!(r.page_label(&c, &el, rect).map(|b| b.right()), Some(197.0));
        el.side = Some(crate::Side::Top);
        assert_eq!(r.page_label(&c, &el, rect).map(|b| b.top()), Some(148.0));
        el.side = Some(crate::Side::Bottom);
        assert_eq!(r.page_label(&c, &el, rect).map(|b| b.bottom()), Some(177.0));
        el.label_hidden = true;
        assert_eq!(r.page_label(&c, &el, rect), None);
    }

    /// FR-VIS-182: classic sequence heads (`exampleofasequencediagram.png`):
    /// Lifelines and Actors regular and plain, analysis icon instances bold
    /// and underlined.
    #[test]
    fn fr_vis_182_sequence_head_name_styles() {
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Classic);
        let o = ShapeOptions::default();
        let style_of = |kind: ElementKind| {
            let c = ctx(&fonts, &p, &o, kind);
            let mut el = ElementContent::new(kind, ":Order");
            el.head = true;
            r.draw(&c, &el, Rect::new(0.0, 0.0, 90.0, 50.0))
                .into_iter()
                .find_map(|op| match op {
                    DrawOp::Text { text, style, .. } if text == ":Order" => Some(style),
                    _ => None,
                })
                .unwrap()
        };
        for kind in [ElementKind::Lifeline, ElementKind::Actor] {
            let s = style_of(kind);
            assert!(!s.bold && !s.underline, "{kind:?}");
        }
        for kind in [ElementKind::AnalysisBoundary, ElementKind::AnalysisEntity] {
            let s = style_of(kind);
            assert!(s.bold && s.underline, "{kind:?}");
        }
    }

    /// FR-VIS-182 in Enterprise Architect's look (`sequence-storage.md`,
    /// section 5): rectangle heads read `name: Classifier` in regular
    /// type, an instance of an Actor too; analysis icons heading an Object
    /// are bold and underlined, heading a Lifeline (`participant`) bold
    /// only.
    #[test]
    fn fr_vis_182_enterprise_architect_head_names() {
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Standard);
        let o = ShapeOptions::default();
        let label = |kind: ElementKind, participant: bool| {
            let c = ctx(&fonts, &p, &o, kind);
            let mut el = ElementContent::new(kind, "acc");
            el.classifier = Some("Account".into());
            el.head = true;
            el.participant = participant;
            r.draw(&c, &el, Rect::new(0.0, 0.0, 90.0, 50.0))
                .into_iter()
                .find_map(|op| match op {
                    DrawOp::Text { text, style, .. } if text.contains("acc") => {
                        Some((text, style.bold, style.underline))
                    }
                    _ => None,
                })
                .unwrap()
        };
        let plain = ("acc: Account".to_owned(), false, false);
        assert_eq!(label(ElementKind::Lifeline, true), plain);
        assert_eq!(label(ElementKind::Object, false), plain);
        assert_eq!(label(ElementKind::Actor, true), plain);
        let icon = label(ElementKind::AnalysisBoundary, false);
        assert!(icon.1 && icon.2, "{icon:?}");
        let icon = label(ElementKind::AnalysisBoundary, true);
        assert!(icon.1 && !icon.2, "{icon:?}");
    }

    /// Enterprise Architect 17.2 draws an analysis icon heading a lifeline
    /// as a circle 5/6 of the head's smaller side, centred at its top.
    #[test]
    fn enterprise_architect_icon_heads_sit_at_the_top() {
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Standard);
        let o = ShapeOptions::default();
        let c = ctx(&fonts, &p, &o, ElementKind::AnalysisEntity);
        let mut el = ElementContent::new(ElementKind::AnalysisEntity, "e");
        el.head = true;
        let b = r.outline(&c, &el, Rect::new(0.0, 0.0, 50.0, 50.0)).bounds();
        assert_eq!((b.left(), b.top(), b.width()), (4.0, 0.0, 42.0));
    }

    /// The Note styles Enterprise Architect stores as `StyleEx` `NS`:
    /// only the default one has a folded corner.
    #[test]
    fn note_styles_drop_the_folded_corner() {
        assert_eq!(NoteStyle::from_stored(0), NoteStyle::Folded);
        assert_eq!(NoteStyle::from_stored(2), NoteStyle::Folded);
        assert_eq!(NoteStyle::from_stored(3), NoteStyle::Pinned);
        assert_eq!(NoteStyle::from_stored(4), NoteStyle::Banded);
        assert_eq!(NoteStyle::from_stored(5), NoteStyle::Clipped);
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Standard);
        let o = ShapeOptions::default();
        let c = ctx(&fonts, &p, &o, ElementKind::Note);
        let mut el = ElementContent::new(ElementKind::Note, "n");
        let rect = Rect::new(0.0, 0.0, 100.0, 60.0);
        let corners = |el: &ElementContent| match r.outline(&c, el, rect) {
            Outline::Polygon(p) => p.len(),
            other => panic!("{other:?}"),
        };
        assert_eq!(corners(&el), 5);
        el.note_style = NoteStyle::Pinned;
        assert_eq!(corners(&el), 4);
    }

    #[test]
    fn fr_vis_019_abstract_names_are_bold_italic() {
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Flat);
        let o = ShapeOptions::default();
        let c = ctx(&fonts, &p, &o, ElementKind::Class);
        let mut el = ElementContent::new(ElementKind::Class, "Shape");
        el.is_abstract = true;
        let ops = r.draw(&c, &el, Rect::new(0.0, 0.0, 90.0, 70.0));
        assert!(ops.iter().any(|op| matches!(
            op,
            DrawOp::Text { text, style, .. } if text == "Shape" && style.bold && style.italic
        )));
    }

    /// FR-VIS-142, FR-VIS-144: a foreign element shows `(from Namespace)`;
    /// with Show Namespace, Classes take a `Namespace::` prefix instead.
    #[test]
    fn fr_vis_144_from_label_and_namespace_prefix() {
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Flat);
        let mut el = ElementContent::new(ElementKind::Class, "Order");
        el.namespace = Some("Sales".into());
        let texts = |o: &ShapeOptions| -> Vec<String> {
            let c = ctx(&fonts, &p, o, ElementKind::Class);
            r.draw(&c, &el, Rect::new(0.0, 0.0, 90.0, 70.0))
                .into_iter()
                .filter_map(|op| match op {
                    DrawOp::Text { text, .. } => Some(text),
                    _ => None,
                })
                .collect()
        };
        let plain = texts(&ShapeOptions::default());
        assert!(plain.contains(&"(from Sales)".to_owned()), "{plain:?}");
        assert!(plain.contains(&"Order".to_owned()));
        let shown = texts(&ShapeOptions {
            show_namespace: true,
            ..ShapeOptions::default()
        });
        assert!(shown.contains(&"Sales::Order".to_owned()), "{shown:?}");
        assert!(!shown.iter().any(|t| t.starts_with("(from")));
    }

    #[test]
    fn fr_vis_122_element_overrides_diagram_compartment_visibility() {
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Flat);
        let o = ShapeOptions {
            show_attributes: false,
            ..ShapeOptions::default()
        };
        let c = ctx(&fonts, &p, &o, ElementKind::Class);
        let mut el = ElementContent::new(ElementKind::Class, "A");
        el.compartments.push(Compartment::new(
            CompartmentKind::Attributes,
            vec![Feature::new(None, "x: int")],
        ));
        let has_x = |el: &ElementContent| {
            r.draw(&c, el, Rect::new(0.0, 0.0, 90.0, 70.0))
                .iter()
                .any(|op| matches!(op, DrawOp::Text { text, .. } if text == "x: int"))
        };
        assert!(!has_x(&el));
        el.show_attributes = Some(true);
        assert!(has_x(&el));
    }

    /// FR-VIS-183: Enterprise Architect's fragments: a 21 px tab, dividers
    /// dashed 4 on 3 off, the first guard 2 px below the tab and a thin
    /// dark shadow; Interaction Uses filled flat with the element shadow.
    #[test]
    fn fr_vis_183_enterprise_architect_fragments_and_refs() {
        use crate::{Color, Paint, Region};
        let r = NotationRegistry::builtin();
        let fonts = FontDb::bundled();
        let p = VisualProfile::get(ProfileId::Standard);
        let o = ShapeOptions::default();
        let rect = Rect::new(0.0, 0.0, 200.0, 120.0);
        let c = ctx(&fonts, &p, &o, ElementKind::CombinedFragment);
        let mut el = ElementContent::new(ElementKind::CombinedFragment, "");
        el.keyword = Some("alt".into());
        el.regions = vec![Region::new("ok"), Region::new("else")];
        let ops = r.draw(&c, &el, rect);
        let tab = ops
            .iter()
            .find_map(|op| match op {
                DrawOp::Fill { path, .. } => path.bounds(),
                _ => None,
            })
            .expect("tab fill");
        assert!((tab.height() - 21.0).abs() < 1e-9, "{tab:?}");
        let strokes: Vec<_> = ops
            .iter()
            .filter_map(|op| match op {
                DrawOp::Stroke { stroke, .. } => Some(stroke),
                _ => None,
            })
            .collect();
        assert!(strokes.iter().any(|s| s.color == Color::hex(0x5D_5D5D)));
        assert!(strokes.iter().any(|s| s.dash == vec![4.0, 3.0]));
        let guard_top = ops
            .iter()
            .find_map(|op| match op {
                DrawOp::Text { text, origin, .. } if text == "[ok]" => Some(origin.y),
                _ => None,
            })
            .expect("guard");
        let m = fonts.line_metrics(&c.style.font);
        assert!((guard_top - m.ascent - 23.0).abs() < 1.0, "{guard_top}");

        let c = ctx(&fonts, &p, &o, ElementKind::InteractionUse);
        let el = ElementContent::new(ElementKind::InteractionUse, "Login");
        let ops = r.draw(&c, &el, Rect::new(0.0, 0.0, 200.0, 50.0));
        let fills: Vec<_> = ops
            .iter()
            .filter_map(|op| match op {
                DrawOp::Fill { paint, .. } => Some(paint),
                _ => None,
            })
            .collect();
        assert_eq!(
            fills[0],
            &Paint::Solid(Color::hex(0xAE_AEAE)),
            "shadow first"
        );
        assert_eq!(fills[1], &Paint::Solid(Color::hex(0xFC_F2E3)), "flat body");
    }
}
