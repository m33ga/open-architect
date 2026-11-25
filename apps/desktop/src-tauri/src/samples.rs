//! The sample diagrams bundled with the application: the scenes of the
//! fidelity reference set under `tests/fidelity/scenes/`, embedded at
//! compile time so that the shell shows real diagrams before a project can
//! be opened.

/// One bundled scene.
pub(crate) struct Sample {
    /// Stable identifier: the scene file name without extension.
    pub(crate) id: &'static str,
    /// The scene as JSON.
    pub(crate) json: &'static str,
}

macro_rules! sample {
    ($id:literal) => {
        Sample {
            id: $id,
            json: include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../tests/fidelity/scenes/",
                $id,
                ".json"
            )),
        }
    };
}

/// Every scene of `tests/fidelity/scenes/`, in the order the shell lists
/// them. A test keeps this table in step with the directory.
pub(crate) const SAMPLES: &[Sample] = &[
    sample!("domain-model"),
    sample!("use-case"),
    sample!("package-diagram"),
    sample!("component-deployment"),
    sample!("notes-boundary"),
    sample!("line-styles"),
    sample!("profile-vp-a"),
    sample!("profile-vp-b"),
    sample!("profile-vp-c"),
    sample!("profile-vp-d"),
];

/// The sample with the given id.
pub(crate) fn find(id: &str) -> Option<&'static Sample> {
    SAMPLES.iter().find(|sample| sample.id == id)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{SAMPLES, find};

    #[test]
    fn every_scene_file_is_bundled_exactly_once() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fidelity/scenes");
        let on_disk: BTreeSet<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
            .collect();
        let bundled: BTreeSet<String> = SAMPLES.iter().map(|s| s.id.to_owned()).collect();
        assert_eq!(bundled.len(), SAMPLES.len(), "a sample is listed twice");
        assert_eq!(bundled, on_disk);
    }

    #[test]
    fn samples_are_found_by_id() {
        assert_eq!(find("use-case").map(|s| s.id), Some("use-case"));
        assert!(find("missing").is_none());
    }
}
