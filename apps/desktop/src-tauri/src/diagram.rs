//! The diagram bridge: lists the diagrams the shell can open and renders one
//! of them into the display list that the canvas painter replays (D-05).
//!
//! A diagram is named by a [`DiagramRef`], which says where its scene comes
//! from: a bundled sample scene, or a stored diagram of the open project,
//! whose scene `oa-app` projects (`Queries::diagram_scene`). The painter
//! only ever sees the display list.

use std::sync::{Arc, OnceLock};

use oa_notation::ProfileId;
use oa_render::{DiagramScene, Renderer};
use oa_text::FontDb;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::canvas::RenderedDiagram;
use crate::samples;
use crate::wire::DisplayList;

/// Which diagram to show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "source", rename_all = "camelCase")]
pub enum DiagramRef {
    /// A sample scene bundled with the application.
    Sample {
        /// The sample's identifier.
        id: String,
    },
    /// A diagram of the open project.
    Project {
        /// The diagram GUID.
        id: String,
    },
}

/// A visual profile of the diagram renderer (SRS chapter 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub enum VisualProfile {
    /// Enterprise Architect's appearance out of the box.
    #[serde(rename = "EA")]
    Standard,
    /// Classic: cream paper and fill, black lines.
    #[serde(rename = "VP-A")]
    Classic,
    /// Group style: per-type fills with gradient.
    #[serde(rename = "VP-B")]
    GroupStyle,
    /// Grey line: vertical gradient, grey borders.
    #[serde(rename = "VP-C")]
    GreyLine,
    /// Flat: solid fills, no shadow, rounded corners.
    #[serde(rename = "VP-D")]
    Flat,
}

impl From<VisualProfile> for ProfileId {
    fn from(profile: VisualProfile) -> Self {
        match profile {
            VisualProfile::Standard => Self::Standard,
            VisualProfile::Classic => Self::Classic,
            VisualProfile::GroupStyle => Self::GroupStyle,
            VisualProfile::GreyLine => Self::GreyLine,
            VisualProfile::Flat => Self::Flat,
        }
    }
}

impl From<ProfileId> for VisualProfile {
    fn from(profile: ProfileId) -> Self {
        match profile {
            ProfileId::Standard => Self::Standard,
            ProfileId::Classic => Self::Classic,
            ProfileId::GroupStyle => Self::GroupStyle,
            ProfileId::GreyLine => Self::GreyLine,
            ProfileId::Flat => Self::Flat,
        }
    }
}

/// A diagram the shell can open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiagramSummary {
    /// How to ask for the diagram.
    pub reference: DiagramRef,
    /// Diagram name.
    pub name: String,
    /// Diagram kind abbreviation such as `class`, when known.
    pub kind: Option<String>,
    /// The visual profile the diagram is drawn with by default.
    pub profile: VisualProfile,
    /// Number of elements.
    pub elements: u32,
    /// Number of connectors.
    pub connectors: u32,
}

/// Options of one rendering.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RenderOptions {
    /// Visual profile overriding the diagram's own; `null` keeps it.
    pub profile: Option<VisualProfile>,
}

/// Why a diagram command failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum DiagramErrorKind {
    /// The referenced diagram does not exist.
    UnknownDiagram,
    /// The diagram's scene could not be read.
    InvalidScene,
    /// The renderer rejected the scene.
    RenderFailed,
}

/// A failed diagram command, with a message that says what happened and
/// what to do next (NFR-104).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct DiagramError {
    /// The failure class.
    pub kind: DiagramErrorKind,
    /// Message for the user.
    pub message: String,
}

impl DiagramError {
    fn new(kind: DiagramErrorKind, message: String) -> Self {
        Self { kind, message }
    }
}

/// Lists and renders diagrams. The renderer loads the installed and
/// bundled fonts (D-06) once, on first use.
#[derive(Debug, Default)]
pub struct DiagramService {
    renderer: OnceLock<Arc<Renderer>>,
    fonts: FontSelection,
}

/// Which fonts the renderer of a [`DiagramService`] uses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FontSelection {
    /// Installed originals first, then the bundled substitutes (D-06).
    #[default]
    Installed,
    /// Only the bundled fonts, so output is identical on every machine.
    Bundled,
}

impl DiagramService {
    /// A service whose renderer uses the given fonts.
    pub fn new(fonts: FontSelection) -> Self {
        Self {
            renderer: OnceLock::new(),
            fonts,
        }
    }

    /// The renderer, created on first use.
    pub fn renderer(&self) -> &Renderer {
        self.shared()
    }

    /// The renderer, shared with project sessions so that they size new
    /// objects and automatic layouts by their content (FR-VIS-149).
    pub fn shared(&self) -> &Arc<Renderer> {
        self.renderer.get_or_init(|| {
            Arc::new(Renderer::new(match self.fonts {
                FontSelection::Installed => FontDb::with_installed_fonts(),
                FontSelection::Bundled => FontDb::bundled(),
            }))
        })
    }

    /// Every diagram the shell can open, in display order.
    ///
    /// # Errors
    ///
    /// Fails when a bundled scene cannot be parsed.
    pub fn list() -> Result<Vec<DiagramSummary>, DiagramError> {
        samples::SAMPLES
            .iter()
            .map(|sample| {
                let reference = DiagramRef::Sample {
                    id: sample.id.to_owned(),
                };
                let scene = scene(&reference)?;
                Ok(DiagramSummary {
                    reference,
                    name: scene.name,
                    kind: scene.kind,
                    profile: scene.profile.unwrap_or_default().into(),
                    elements: count(scene.elements.len()),
                    connectors: count(scene.connectors.len()),
                })
            })
            .collect()
    }

    /// Renders a diagram into the display list of the canvas painter.
    ///
    /// # Errors
    ///
    /// Fails when the diagram does not exist or cannot be rendered.
    pub fn render(
        &self,
        diagram: &DiagramRef,
        options: &RenderOptions,
    ) -> Result<DisplayList, DiagramError> {
        Ok(DisplayList::from(&self.display_list(diagram, options)?))
    }

    /// Renders a diagram into the renderer's own display list, which every
    /// other back end (SVG, raster) consumes.
    ///
    /// # Errors
    ///
    /// Fails when the diagram does not exist or cannot be rendered.
    pub fn display_list(
        &self,
        diagram: &DiagramRef,
        options: &RenderOptions,
    ) -> Result<oa_render::DisplayList, DiagramError> {
        let scene = scene(diagram)?;
        self.renderer()
            .render(&scene, options.profile.map(ProfileId::from))
            .map_err(|error| {
                DiagramError::new(
                    DiagramErrorKind::RenderFailed,
                    format!(
                        "The diagram \"{}\" cannot be drawn: {error}. Correct the diagram and open it again.",
                        scene.name
                    ),
                )
            })
    }

    /// Renders a sample diagram for the canvas, with the diagram point its
    /// display list starts at. Samples are read only.
    ///
    /// # Errors
    ///
    /// Fails when the diagram does not exist or cannot be rendered.
    pub fn render_view(
        &self,
        diagram: &DiagramRef,
        options: &RenderOptions,
    ) -> Result<RenderedDiagram, DiagramError> {
        let scene = scene(diagram)?;
        let (list, layout) = self
            .renderer()
            .render_with_layout(&scene, options.profile.map(ProfileId::from))
            .map_err(|error| {
                DiagramError::new(
                    DiagramErrorKind::RenderFailed,
                    format!(
                        "The diagram \"{}\" cannot be drawn: {error}. Correct the diagram and open it again.",
                        scene.name
                    ),
                )
            })?;
        Ok(RenderedDiagram {
            list: DisplayList::from(&list),
            patch: None,
            origin_x: layout.origin.x,
            origin_y: layout.origin.y,
            revision: 0,
            editable: false,
            diagram_type: None,
            owner: None,
            name: scene.name,
            approximations: Vec::new(),
        })
    }
}

/// The scene of a diagram, from whichever source the reference names.
fn scene(diagram: &DiagramRef) -> Result<DiagramScene, DiagramError> {
    match diagram {
        DiagramRef::Project { id } => Err(DiagramError::new(
            DiagramErrorKind::UnknownDiagram,
            format!(
                "The project diagram {id} is drawn from the open project, not from the samples."
            ),
        )),
        DiagramRef::Sample { id } => {
            let sample = samples::find(id).ok_or_else(|| {
                DiagramError::new(
                    DiagramErrorKind::UnknownDiagram,
                    format!(
                        "There is no sample diagram \"{id}\". Choose a diagram from the Browser."
                    ),
                )
            })?;
            DiagramScene::from_json(sample.json).map_err(|error| {
                DiagramError::new(
                    DiagramErrorKind::InvalidScene,
                    format!(
                        "The sample diagram \"{id}\" cannot be read: {error}. Reinstall the application."
                    ),
                )
            })
        }
    }
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use oa_render::{DiagramScene, Renderer};
    use oa_text::FontDb;

    use super::{
        DiagramErrorKind, DiagramRef, DiagramService, FontSelection, RenderOptions, VisualProfile,
    };
    use crate::samples::SAMPLES;
    use crate::wire::{DisplayItem, DisplayList};

    fn sample(id: &str) -> DiagramRef {
        DiagramRef::Sample { id: id.into() }
    }

    #[test]
    fn lists_every_sample_with_its_scene_facts() {
        let list = DiagramService::list().unwrap();
        assert_eq!(list.len(), SAMPLES.len());
        let domain = &list[0];
        assert_eq!(domain.reference, sample("domain-model"));
        assert_eq!(domain.name, "Order Domain Model");
        assert_eq!(domain.kind.as_deref(), Some("class"));
        assert_eq!(domain.profile, VisualProfile::Classic);
        assert!(domain.elements > 0 && domain.connectors > 0);
    }

    /// NFR-044: the canvas receives exactly the display list the Rust
    /// renderer produces for every other output.
    #[test]
    fn renders_the_same_display_list_as_the_renderer() {
        let service = DiagramService::new(FontSelection::Bundled);
        for s in SAMPLES {
            let wire = service
                .render(&sample(s.id), &RenderOptions::default())
                .unwrap();
            let scene = DiagramScene::from_json(s.json).unwrap();
            let direct = Renderer::new(FontDb::bundled())
                .render(&scene, None)
                .unwrap();
            assert_eq!(wire, DisplayList::from(&direct), "{}", s.id);
        }
    }

    #[test]
    fn the_profile_option_overrides_the_scene_profile() {
        let service = DiagramService::new(FontSelection::Bundled);
        let classic = service
            .render(
                &sample("profile-vp-d"),
                &RenderOptions {
                    profile: Some(VisualProfile::Classic),
                },
            )
            .unwrap();
        let flat = service
            .render(&sample("profile-vp-d"), &RenderOptions::default())
            .unwrap();
        assert_eq!(classic.background, "#FFFBF0");
        assert_eq!(flat.background, "#FFFFFF");
        assert!(
            classic
                .items
                .iter()
                .any(|i| matches!(i, DisplayItem::Glyphs { .. }))
        );
    }

    #[test]
    fn an_unknown_diagram_is_reported_with_a_next_step() {
        let service = DiagramService::new(FontSelection::Bundled);
        let error = service
            .render(&sample("nope"), &RenderOptions::default())
            .unwrap_err();
        assert_eq!(error.kind, DiagramErrorKind::UnknownDiagram);
        assert!(
            error.message.contains("Choose a diagram"),
            "{}",
            error.message
        );
    }

    #[test]
    fn requests_parse_from_the_front_end_json() {
        let reference: DiagramRef =
            serde_json::from_str(r#"{"source":"sample","id":"use-case"}"#).unwrap();
        assert_eq!(reference, sample("use-case"));
        let options: RenderOptions = serde_json::from_str(r#"{"profile":"VP-B"}"#).unwrap();
        assert_eq!(options.profile, Some(VisualProfile::GroupStyle));
    }
}
