//! Enterprise Architect's image export settings for a run.
//!
//! Enterprise Architect keeps its options under
//! `HKCU\Software\Sparx Systems\EA64\EA\OPTIONS` and reads them when it
//! starts. Two of them shape the images it saves (File > Save Image, and
//! `Project.PutDiagramImageToFile` through automation):
//!
//! - `IMG_SCALE_FACTOR3` (DWORD): "Scale Saved Bitmaps", percent; 137 out
//!   of the box.
//! - `SAVE_IMAGE_FRAME` (DWORD): whether a saved image gets the diagram
//!   frame with its title tab; 1 out of the box.
//!
//! The harness never depends on what the user has set: every script that
//! exports images sets both for its run, while it holds the heavy work
//! lock, and puts the user's values back when Enterprise Architect has
//! exited (`Invoke-EaProject -Options` in `xtask/ea/common.ps1`). The
//! values used go into every index and report.

use std::ffi::OsString;

use serde_json::{Value, json};

/// The export settings of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::Args)]
pub(crate) struct ExportSettings {
    /// Enterprise Architect's "Scale Saved Bitmaps" for the run, percent
    /// (137 out of the box).
    #[arg(long = "ea-scale", value_name = "PERCENT", default_value_t = 137,
          value_parser = clap::value_parser!(u32).range(10..=1000))]
    pub(crate) scale_percent: u32,
    /// Whether Enterprise Architect frames saved images (on out of the box).
    #[arg(long = "ea-frame", value_name = "BOOL", default_value_t = true,
          action = clap::ArgAction::Set)]
    pub(crate) frame: bool,
}

impl Default for ExportSettings {
    /// Enterprise Architect's out of the box settings.
    fn default() -> Self {
        Self {
            scale_percent: 137,
            frame: true,
        }
    }
}

impl ExportSettings {
    /// The bitmap scale as a factor (1 is 100 percent).
    pub(crate) fn scale(self) -> f64 {
        f64::from(self.scale_percent) / 100.0
    }

    /// The arguments that make a script export with these settings.
    pub(crate) fn script_args(self) -> Vec<OsString> {
        vec![
            "-ImageScale".into(),
            self.scale_percent.to_string().into(),
            "-ImageFrame".into(),
            u8::from(self.frame).to_string().into(),
        ]
    }

    /// The settings as JSON.
    pub(crate) fn to_json(self) -> Value {
        json!({
            "scalePercent": self.scale_percent,
            "frame": self.frame,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::ExportSettings;

    #[test]
    fn scripts_get_the_settings_as_arguments() {
        let settings = ExportSettings {
            scale_percent: 150,
            frame: false,
        };
        let args: Vec<String> = settings
            .script_args()
            .into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args, ["-ImageScale", "150", "-ImageFrame", "0"]);
        assert!((ExportSettings::default().scale() - 1.37).abs() < 1e-12);
    }
}
