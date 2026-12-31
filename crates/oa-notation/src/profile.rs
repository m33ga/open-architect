//! Visual profiles as data (SRS chapter 5, Table VIS-T1 and Table VIS-T3).
//! The default, `EA`, is Enterprise Architect 17.2's own appearance,
//! measured from its exports; VP-A to VP-D are the profiles found in its
//! documentation's screenshots. See `docs/research/vis-calibration-notes.md`.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{Color, ElementFamily};

/// One of the measured appearance profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ProfileId {
    /// EA: Enterprise Architect 17.2's appearance out of the box (no
    /// diagram theme): cream gradient fills, black lines and names,
    /// shadows, Calibri 8 pt (FR-VIS-094).
    #[default]
    #[serde(rename = "EA")]
    Standard,
    /// VP-A Classic: cream paper and fill, black lines, Tahoma 8 pt.
    #[serde(rename = "VP-A")]
    Classic,
    /// VP-B Group style: per-type fills with gradient, Calibri 9 pt.
    #[serde(rename = "VP-B")]
    GroupStyle,
    /// VP-C Grey line: vertical gradient, grey borders, Calibri 9 pt.
    #[serde(rename = "VP-C")]
    GreyLine,
    /// VP-D Flat: solid fills, no shadow, rounded corners.
    #[serde(rename = "VP-D")]
    Flat,
}

impl ProfileId {
    /// Every profile.
    pub const ALL: [Self; 5] = [
        Self::Standard,
        Self::Classic,
        Self::GroupStyle,
        Self::GreyLine,
        Self::Flat,
    ];

    /// The short code, `EA` or `VP-A` to `VP-D`.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Standard => "EA",
            Self::Classic => "VP-A",
            Self::GroupStyle => "VP-B",
            Self::GreyLine => "VP-C",
            Self::Flat => "VP-D",
        }
    }
}

impl fmt::Display for ProfileId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for ProfileId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|p| p.code().eq_ignore_ascii_case(s))
            .ok_or_else(|| {
                format!("unknown visual profile `{s}`, expected EA, VP-A, VP-B, VP-C or VP-D")
            })
    }
}

/// Axis of an element fill gradient.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GradientDirection {
    /// Left to right.
    Horizontal,
    /// Top to bottom.
    Vertical,
}

/// The element fill gradient of a profile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gradient {
    /// Axis.
    pub direction: GradientDirection,
    /// Fraction of the extent filled flat with the start colour before the
    /// linear ramp starts.
    pub flat: f64,
    /// How the end colour follows from the start colour when no explicit
    /// end colour is known (custom fills).
    pub end: GradientEnd,
}

/// How a gradient's end colour follows from its start colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GradientEnd {
    /// Each channel multiplied by the factor.
    Scale(f64),
    /// The HSL lightness lowered by the amount (0 to 1), as Enterprise
    /// Architect does: 0.07 takes #FCF2E3 to #F9E3C3.
    Darken(f64),
}

impl Gradient {
    /// The end colour for a fill starting at `start`.
    pub fn end_of(&self, start: Color) -> Color {
        match self.end {
            GradientEnd::Scale(f) => start.scale(f),
            GradientEnd::Darken(d) => start.darken(d),
        }
    }
}

/// An element shadow (FR-VIS-068).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    /// Core shadow colour.
    pub color: Color,
    /// Offset right and down in pixels.
    pub offset: f64,
}

/// Fill colours of one element family.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FamilyFill {
    /// Colour at the gradient start (left or top).
    pub start: Color,
    /// Colour at the gradient end.
    pub end: Color,
}

/// The export frame drawn around saved images (FR-VIS-296 to FR-VIS-299).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameStyle {
    /// Frame and tab line colour.
    pub line: Color,
    /// Tab fill, if any.
    pub tab_fill: Option<Color>,
    /// Title text colour.
    pub text: Color,
}

/// All appearance values of one profile.
#[derive(Debug, Clone, PartialEq)]
pub struct VisualProfile {
    /// Which profile.
    pub id: ProfileId,
    /// Diagram paper colour (FR-VIS-032).
    pub paper: Color,
    /// Standard element fill (Table VIS-T1).
    pub element_fill: Color,
    /// Element gradient, `None` for solid fills.
    pub gradient: Option<Gradient>,
    /// Element border colour (FR-VIS-065).
    pub line: Color,
    /// Element name and label text colour.
    pub text: Color,
    /// Attribute text colour.
    pub attributes: Color,
    /// Operation text colour.
    pub methods: Color,
    /// Notes compartment text colour.
    pub notes: Color,
    /// Element shadow, `None` when the profile draws none.
    pub shadow: Option<Shadow>,
    /// Note and Constraint fill start.
    pub note_fill: Color,
    /// Note fill gradient end, `None` for a solid note fill.
    pub note_fill_end: Option<Color>,
    /// Note border.
    pub note_line: Color,
    /// Note text.
    pub note_text: Color,
    /// Note text in italics.
    pub note_italic: bool,
    /// Fill of the note's folded corner, `None` for none.
    pub note_fold: Option<Color>,
    /// Notes cast a shadow.
    pub note_shadow: bool,
    /// Where note text starts, `[left, top]` from the note's corner;
    /// `None` centres it vertically with 6 px padding.
    pub note_inset: Option<[f64; 2]>,
    /// Dash and gap of note links, `None` for the connectors' dash.
    pub note_dash: Option<[f64; 2]>,
    /// Connector line colour (FR-VIS-236).
    pub connector: Color,
    /// Connector label text colour (FR-VIS-267).
    pub label_text: Color,
    /// Diagram font family (FR-VIS-011, FR-VIS-012).
    pub font_family: &'static str,
    /// Diagram font size in points.
    pub font_size_pt: f64,
    /// Corner radius of rectangular elements, 0 for square corners.
    pub corner_radius: f64,
    /// Compartment divider colour when it differs from the border
    /// (FR-VIS-118).
    pub divider: Option<Color>,
    /// Dash pattern of dashed connectors (FR-VIS-246).
    pub dash: [f64; 2],
    /// Open arrowhead length (FR-VIS-243).
    pub arrow_length: f64,
    /// Open arrowhead half width.
    pub arrow_half_width: f64,
    /// Fill of hollow triangles and diamonds at connector ends: Enterprise
    /// Architect 17.2 fills them with its default element fill, whatever
    /// the element's own colour.
    pub marker_fill: Color,
    /// Per family fills (Element Group Style, Table VIS-T3); empty when the
    /// profile uses the standard fill for every element.
    pub family_fills: &'static [(ElementFamily, FamilyFill)],
    /// Package tab fill when it differs from the body (FR-VIS-157).
    pub package_tab: Option<FamilyFill>,
    /// Export frame style.
    pub frame: FrameStyle,
    /// Padding above the name compartment text (FR-VIS-139).
    pub name_padding: f64,
    /// Padding below the name compartment text of classifiers, down to the
    /// first compartment divider (FR-VIS-139).
    pub name_padding_below: f64,
    /// Padding above and below the name compartment text when a stereotype
    /// or keyword line stands above the name; `None` for the paddings
    /// above.
    pub stereotype_padding: Option<[f64; 2]>,
    /// A classifier without compartments keeps its name at the top instead
    /// of centring it.
    pub name_at_top: bool,
    /// Package tab height beyond one text line (FR-VIS-156).
    pub package_tab_padding: f64,
    /// Package tab width as a fraction of the body width, 0 to size the tab
    /// to the name only (FR-VIS-158).
    pub package_tab_fraction: f64,
    /// Package tab sizes and body fill (FR-VIS-156 to FR-VIS-158).
    pub package: PackageLook,
    /// Fill of Fork/Join bars (Table VIS-T4: VP-A #404040, later themes
    /// #464646 to #5A5A5A).
    pub bar: Color,
}

/// How a profile sizes Package tabs and fills Package bodies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PackageLook {
    /// Least tab width, 0 for none (FR-VIS-158).
    pub min_width: f64,
    /// Space in the tab before the name (FR-VIS-156).
    pub text_x: f64,
    /// Space in the tab after the name (FR-VIS-158).
    pub end_padding: f64,
    /// Space above and below the tab's text, without and with a stereotype
    /// line; `None` centres the text in the tab padding (FR-VIS-156).
    pub insets: Option<[[f64; 2]; 2]>,
    /// The body is filled with the plain element colour, only the tab with
    /// the gradient (FR-VIS-157).
    pub body_flat: bool,
    /// The right and bottom border lines lie one pixel outside the stored
    /// bounds, as Enterprise Architect draws Packages (FR-VIS-156).
    pub outer_edges: bool,
    /// A «subsystem» Package shows the subsystem icon in its tab instead
    /// of the keyword (FR-VIS-156).
    pub subsystem_icon: bool,
}

impl PackageLook {
    /// Enterprise Architect 17.2's default look, measured at 100 percent:
    /// tabs at least 110 px wide, else the name from 5 px with 15 px after
    /// it; 20 px tall for
    /// a name, 36 px with a stereotype line, 25 px with the «subsystem»
    /// icon; a flat body whose right and bottom lines lie a pixel outside
    /// the stored bounds (`docs/research/vis-measurements.md`, "Packages").
    pub const ENTERPRISE_ARCHITECT: Self = Self {
        min_width: 110.0,
        text_x: 5.0,
        end_padding: 15.0,
        insets: Some([[3.0, 4.0], [3.0, 7.0]]),
        body_flat: true,
        outer_edges: true,
        subsystem_icon: true,
    };

    /// The guide screenshots' look: tabs sized by the name and the tab
    /// fraction, text centred, the body filled like other elements.
    pub const SCREENSHOTS: Self = Self {
        min_width: 0.0,
        text_x: 6.0,
        end_padding: 6.0,
        insets: None,
        body_flat: false,
        outer_edges: false,
        subsystem_icon: false,
    };
}

const VP_B_FAMILIES: &[(ElementFamily, FamilyFill)] = &[
    (
        ElementFamily::Classifier,
        FamilyFill {
            start: Color::hex(0xFD_FAF7),
            end: Color::hex(0xF6_EADE),
        },
    ),
    (
        ElementFamily::Package,
        FamilyFill {
            start: Color::hex(0xFA_F3F0),
            end: Color::hex(0xFA_F3F0),
        },
    ),
    (
        ElementFamily::Component,
        FamilyFill {
            start: Color::hex(0xF9_EAEA),
            end: Color::hex(0xF2_D2D2),
        },
    ),
    (
        ElementFamily::Requirement,
        FamilyFill {
            start: Color::hex(0xF1_FBEF),
            end: Color::hex(0xDC_F5D7),
        },
    ),
    (
        ElementFamily::Other,
        FamilyFill {
            start: Color::hex(0xFD_FAF7),
            end: Color::hex(0xF6_EADE),
        },
    ),
    // `activity-decision-6260.png` row 222 (Action) and row 221 (Decision).
    (
        ElementFamily::Activity,
        FamilyFill {
            start: Color::hex(0xFD_F1D9),
            end: Color::hex(0xFB_E6BC),
        },
    ),
    (
        ElementFamily::ControlNode,
        FamilyFill {
            start: Color::hex(0xCC_E2A0),
            end: Color::hex(0xBF_DB8A),
        },
    ),
];

const VP_D_FAMILIES: &[(ElementFamily, FamilyFill)] = &[(
    ElementFamily::Requirement,
    FamilyFill {
        start: Color::hex(0xF1_FBEF),
        end: Color::hex(0xF1_FBEF),
    },
)];

impl VisualProfile {
    /// The values of a profile.
    #[expect(
        clippy::too_many_lines,
        reason = "one literal table per profile reads best"
    )]
    pub fn get(id: ProfileId) -> Self {
        match id {
            // Measured from Enterprise Architect 17.2's exports at 100 and
            // 137 percent with no diagram theme
            // (`docs/research/vis-measurements.md`, "Default appearance").
            ProfileId::Standard => Self {
                id,
                paper: Color::WHITE,
                element_fill: Color::hex(0xFC_F2E3),
                gradient: Some(Gradient {
                    direction: GradientDirection::Horizontal,
                    flat: 0.2,
                    end: GradientEnd::Darken(0.07),
                }),
                line: Color::BLACK,
                text: Color::BLACK,
                attributes: Color::hex(0x3C_3C3C),
                methods: Color::hex(0x3C_3C3C),
                notes: Color::hex(0x3C_3C3C),
                shadow: Some(Shadow {
                    color: Color::hex(0xAE_AEAE),
                    offset: 3.0,
                }),
                note_fill: Color::hex(0xF7_F3F7),
                note_fill_end: None,
                note_line: Color::hex(0xB0_B0B0),
                note_text: Color::BLACK,
                note_italic: true,
                note_fold: Some(Color::hex(0xD4_D0D4)),
                note_shadow: false,
                note_inset: Some([4.0, 14.0]),
                note_dash: Some([4.0, 3.0]),
                connector: Color::hex(0x4B_4B4B),
                label_text: Color::BLACK,
                font_family: "Calibri",
                font_size_pt: 8.0,
                corner_radius: 0.0,
                divider: None,
                dash: [7.0, 4.0],
                arrow_length: 15.0,
                arrow_half_width: 6.0,
                marker_fill: Color::hex(0xFC_F2E3),
                family_fills: &[],
                package_tab: None,
                frame: FrameStyle {
                    line: Color::BLACK,
                    tab_fill: Some(Color::WHITE),
                    text: Color::BLACK,
                },
                name_padding: 9.0,
                name_padding_below: 5.0,
                stereotype_padding: Some([3.0, 6.0]),
                name_at_top: true,
                package_tab_padding: 7.0,
                package_tab_fraction: 0.0,
                package: PackageLook::ENTERPRISE_ARCHITECT,
                bar: Color::hex(0x40_4040),
            },
            ProfileId::Classic => Self {
                id,
                paper: Color::hex(0xFF_FBF0),
                element_fill: Color::hex(0xFC_F2E3),
                gradient: Some(Gradient {
                    direction: GradientDirection::Horizontal,
                    flat: 0.5,
                    end: GradientEnd::Scale(0.91),
                }),
                line: Color::BLACK,
                text: Color::BLACK,
                // Attributes are maroon in every classic class screenshot:
                // exactly #800000 in `classemployee.png` (no ClearType),
                // core #870008 in `exampleofaclassdiagram.png`.
                attributes: Color::hex(0x80_0000),
                methods: Color::BLACK,
                notes: Color::BLACK,
                shadow: Some(Shadow {
                    color: Color::hex(0xC0_C0C0),
                    offset: 3.0,
                }),
                note_fill: Color::hex(0xF7_F3F6),
                note_fill_end: Some(Color::hex(0xE0_DCE0)),
                note_line: Color::BLACK,
                note_text: Color::BLACK,
                note_italic: false,
                note_fold: None,
                note_shadow: true,
                note_inset: None,
                note_dash: None,
                connector: Color::BLACK,
                label_text: Color::BLACK,
                font_family: "Tahoma",
                font_size_pt: 8.0,
                corner_radius: 0.0,
                divider: None,
                dash: [8.0, 3.0],
                arrow_length: 15.0,
                arrow_half_width: 5.0,
                marker_fill: Color::hex(0xFF_FBF0),
                family_fills: &[],
                package_tab: None,
                frame: FrameStyle {
                    line: Color::BLACK,
                    tab_fill: None,
                    text: Color::BLACK,
                },
                // `exampleofaclassdiagram.png` and
                // `associationclassdiagram.png`: every name compartment is
                // 27 px high, the 13 px name starting 9 px below the top.
                name_padding: 9.0,
                name_padding_below: 5.0,
                stereotype_padding: None,
                name_at_top: false,
                package_tab_padding: 2.0,
                package_tab_fraction: 0.0,
                package: PackageLook::SCREENSHOTS,
                bar: Color::hex(0x40_4040),
            },
            ProfileId::GroupStyle => Self {
                id,
                paper: Color::WHITE,
                element_fill: Color::hex(0xFD_FAF7),
                gradient: Some(Gradient {
                    direction: GradientDirection::Horizontal,
                    flat: 0.0,
                    end: GradientEnd::Scale(0.95),
                }),
                line: Color::hex(0x9A_8484),
                text: Color::hex(0x59_5959),
                attributes: Color::hex(0x59_5959),
                methods: Color::hex(0x59_5959),
                notes: Color::hex(0x69_6969),
                shadow: Some(Shadow {
                    color: Color::hex(0xD1_D1D1),
                    offset: 3.0,
                }),
                note_fill: Color::WHITE,
                note_fill_end: None,
                note_line: Color::hex(0x65_8A99),
                note_text: Color::hex(0x3C_3C3C),
                note_italic: false,
                note_fold: None,
                note_shadow: true,
                note_inset: None,
                note_dash: None,
                connector: Color::hex(0x69_738C),
                label_text: Color::hex(0x59_5959),
                font_family: "Calibri",
                font_size_pt: 9.0,
                corner_radius: 0.0,
                divider: None,
                dash: [7.0, 3.0],
                arrow_length: 15.0,
                arrow_half_width: 5.5,
                marker_fill: Color::WHITE,
                family_fills: VP_B_FAMILIES,
                package_tab: Some(FamilyFill {
                    start: Color::hex(0xFA_F3F0),
                    end: Color::hex(0xF2_E1D9),
                }),
                frame: FrameStyle {
                    line: Color::BLACK,
                    tab_fill: None,
                    text: Color::BLACK,
                },
                name_padding: 8.0,
                name_padding_below: 8.0,
                stereotype_padding: None,
                name_at_top: false,
                package_tab_padding: 6.0,
                package_tab_fraction: 0.85,
                package: PackageLook::SCREENSHOTS,
                bar: Color::hex(0x46_4646),
            },
            ProfileId::GreyLine => Self {
                id,
                paper: Color::WHITE,
                element_fill: Color::hex(0xFD_FAF7),
                gradient: Some(Gradient {
                    direction: GradientDirection::Vertical,
                    flat: 0.33,
                    end: GradientEnd::Scale(0.93),
                }),
                line: Color::hex(0x6D_6D6D),
                text: Color::hex(0x3C_3C3C),
                attributes: Color::hex(0x8C_4A2C),
                methods: Color::hex(0x37_5B1F),
                notes: Color::hex(0x69_6969),
                shadow: Some(Shadow {
                    color: Color::hex(0xCA_CACA),
                    offset: 4.0,
                }),
                note_fill: Color::WHITE,
                note_fill_end: None,
                note_line: Color::hex(0x6D_6D6D),
                note_text: Color::hex(0x3C_3C3C),
                note_italic: false,
                note_fold: None,
                note_shadow: true,
                note_inset: None,
                note_dash: None,
                connector: Color::hex(0x5A_5A5A),
                label_text: Color::hex(0x3C_3C3C),
                font_family: "Calibri",
                font_size_pt: 9.0,
                corner_radius: 0.0,
                divider: Some(Color::hex(0x5A_5A5A)),
                dash: [7.0, 3.0],
                arrow_length: 15.0,
                arrow_half_width: 5.5,
                marker_fill: Color::WHITE,
                family_fills: &[],
                package_tab: None,
                frame: FrameStyle {
                    line: Color::hex(0x6D_6D6D),
                    tab_fill: None,
                    text: Color::hex(0x3C_3C3C),
                },
                name_padding: 8.0,
                name_padding_below: 8.0,
                stereotype_padding: None,
                name_at_top: false,
                package_tab_padding: 6.0,
                package_tab_fraction: 0.85,
                package: PackageLook::SCREENSHOTS,
                bar: Color::hex(0x5A_5A5A),
            },
            ProfileId::Flat => Self {
                id,
                paper: Color::WHITE,
                element_fill: Color::hex(0xFD_FAF7),
                gradient: None,
                line: Color::hex(0x5A_5A5A),
                text: Color::hex(0x3C_3C3C),
                attributes: Color::hex(0x3C_3C3C),
                methods: Color::hex(0x3C_3C3C),
                notes: Color::hex(0x3C_3C3C),
                shadow: None,
                note_fill: Color::hex(0xF7_F3F7),
                note_fill_end: None,
                note_line: Color::BLACK,
                note_text: Color::BLACK,
                note_italic: false,
                note_fold: None,
                note_shadow: true,
                note_inset: None,
                note_dash: None,
                connector: Color::hex(0x5A_5A5A),
                label_text: Color::hex(0x3C_3C3C),
                font_family: "Calibri",
                font_size_pt: 9.0,
                corner_radius: 4.0,
                divider: None,
                dash: [7.0, 3.0],
                arrow_length: 15.0,
                arrow_half_width: 5.5,
                marker_fill: Color::WHITE,
                family_fills: VP_D_FAMILIES,
                package_tab: None,
                frame: FrameStyle {
                    line: Color::hex(0x5A_5A5A),
                    tab_fill: Some(Color::hex(0xDC_DCDC)),
                    text: Color::hex(0x3C_3C3C),
                },
                name_padding: 8.0,
                name_padding_below: 8.0,
                stereotype_padding: None,
                name_at_top: false,
                package_tab_padding: 6.0,
                package_tab_fraction: 0.85,
                package: PackageLook::SCREENSHOTS,
                bar: Color::hex(0x5A_5A5A),
            },
        }
    }

    /// The fill start and end colours of an element family under this
    /// profile, before overrides.
    pub fn family_fill(&self, family: ElementFamily) -> FamilyFill {
        if let Some((_, fill)) = self.family_fills.iter().find(|(f, _)| *f == family) {
            return *fill;
        }
        let end = self
            .gradient
            .map_or(self.element_fill, |g| g.end_of(self.element_fill));
        let end = match (self.id, family) {
            (ProfileId::Classic, _) => Color::hex(0xE5_DBCC),
            (ProfileId::GreyLine, _) => Color::hex(0xF2_E0CE),
            _ => end,
        };
        FamilyFill {
            start: self.element_fill,
            end,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ProfileId, VisualProfile};
    use crate::{Color, ElementFamily};

    #[test]
    fn fr_vis_094_default_profile_is_enterprise_architects() {
        assert_eq!(ProfileId::default(), ProfileId::Standard);
        let ea = VisualProfile::get(ProfileId::Standard);
        assert_eq!(ea.line, Color::BLACK);
        assert_eq!(ea.font_size_pt, 8.0);
        // FR-VIS-058: the fill ends at the fill with its lightness 0.07
        // lower.
        let fill = ea.family_fill(ElementFamily::Classifier);
        assert_eq!(fill.start, Color::hex(0xFC_F2E3));
        assert_eq!(fill.end, Color::hex(0xF9_E3C3));
    }

    #[test]
    fn profile_codes_parse_and_serialize() {
        for id in ProfileId::ALL {
            assert_eq!(id.code().parse::<ProfileId>().unwrap(), id);
            assert_eq!(serde_json::to_string(&id).unwrap(), format!("\"{id}\""));
        }
        assert!("VP-Z".parse::<ProfileId>().is_err());
    }

    #[test]
    fn fr_vis_065_and_fr_vis_076_standard_colours() {
        let a = VisualProfile::get(ProfileId::Classic);
        let b = VisualProfile::get(ProfileId::GroupStyle);
        let c = VisualProfile::get(ProfileId::GreyLine);
        let d = VisualProfile::get(ProfileId::Flat);
        assert_eq!(a.line, Color::BLACK);
        assert_eq!(b.line, Color::hex(0x9A_8484));
        assert_eq!(c.line, Color::hex(0x6D_6D6D));
        assert_eq!(d.line, Color::hex(0x5A_5A5A));
        // FR-VIS-032
        assert_eq!(a.paper, Color::hex(0xFF_FBF0));
        assert_eq!(b.paper, Color::WHITE);
        // FR-VIS-236
        assert_eq!(b.connector, Color::hex(0x69_738C));
        // FR-VIS-061, FR-VIS-073
        assert!(d.gradient.is_none());
        assert!(d.shadow.is_none());
        // FR-VIS-069
        assert_eq!(a.shadow.unwrap().color, Color::hex(0xC0_C0C0));
        assert_eq!(b.shadow.unwrap().color, Color::hex(0xD1_D1D1));
    }

    #[test]
    fn fr_vis_097_group_style_family_colours() {
        let b = VisualProfile::get(ProfileId::GroupStyle);
        let comp = b.family_fill(ElementFamily::Component);
        assert_eq!(comp.start, Color::hex(0xF9_EAEA));
        assert_eq!(comp.end, Color::hex(0xF2_D2D2));
        let a = VisualProfile::get(ProfileId::Classic);
        // FR-VIS-058: the classic gradient ends near 91 percent of the base.
        assert_eq!(
            a.family_fill(ElementFamily::Classifier).end,
            Color::hex(0xE5_DBCC)
        );
    }
}
