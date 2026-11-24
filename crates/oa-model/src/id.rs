//! Identifiers: per file integer keys and EA style GUIDs.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A GUID in EA's `{8-4-4-4-12}` form.
///
/// The text is kept exactly as read, so writing an unchanged reference back
/// produces the same bytes. Comparison and hashing ignore case, because EA
/// compares GUIDs case-insensitively (every TEXT column is `COLLATE NOCASE`,
/// FR-REPO-145).
#[derive(Clone, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Guid(Box<str>);

/// The text is not a braced `{8-4-4-4-12}` hexadecimal GUID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidGuid(pub String);

impl fmt::Display for InvalidGuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not a GUID of the form {{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}}",
            self.0
        )
    }
}

impl std::error::Error for InvalidGuid {}

impl Guid {
    /// A new random (version 4) GUID written the way EA writes them: upper
    /// case hexadecimal except the third group, which is lower case
    /// (research section 5.1, 749 of 749 sampled GUIDs).
    pub fn new_random() -> Self {
        Self::from_u128(uuid::Uuid::new_v4().as_u128())
    }

    /// The GUID with the given 128 bit value, in EA's format.
    pub fn from_u128(value: u128) -> Self {
        let hex = format!("{value:032X}");
        let text = format!(
            "{{{}-{}-{}-{}-{}}}",
            &hex[0..8],
            &hex[8..12],
            hex[12..16].to_ascii_lowercase(),
            &hex[16..20],
            &hex[20..32]
        );
        Self(text.into_boxed_str())
    }

    /// Parses a GUID in any case. White space around it is not accepted.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidGuid`] when the text is not a braced GUID.
    pub fn parse(text: &str) -> Result<Self, InvalidGuid> {
        if is_guid(text) {
            Ok(Self(text.into()))
        } else {
            Err(InvalidGuid(text.to_owned()))
        }
    }

    /// Wraps text read from a GUID column without validating it, so that
    /// rows with malformed GUIDs can still be read and written back
    /// unchanged. [`Guid::is_well_formed`] tells whether the text is valid;
    /// the integrity check reports the ones that are not.
    pub fn from_stored(text: &str) -> Self {
        Self(text.into())
    }

    /// `true` when the text is a braced `{8-4-4-4-12}` GUID.
    pub fn is_well_formed(&self) -> bool {
        is_guid(&self.0)
    }

    /// The text as stored.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The text in EA's canonical case (see [`Guid::new_random`]).
    pub fn canonical(&self) -> String {
        if !self.is_well_formed() {
            return self.0.to_string();
        }
        let upper = self.0.to_ascii_uppercase();
        format!(
            "{}{}{}",
            &upper[..15],
            upper[15..19].to_ascii_lowercase(),
            &upper[19..]
        )
    }
}

fn is_guid(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 38 || bytes[0] != b'{' || bytes[37] != b'}' {
        return false;
    }
    bytes[1..37].iter().enumerate().all(|(i, b)| match i {
        8 | 13 | 18 | 23 => *b == b'-',
        _ => b.is_ascii_hexdigit(),
    })
}

impl PartialEq for Guid {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl Eq for Guid {}

impl Hash for Guid {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for b in self.0.bytes() {
            state.write_u8(b.to_ascii_uppercase());
        }
    }
}

impl PartialOrd for Guid {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Guid {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0
            .to_ascii_uppercase()
            .cmp(&other.0.to_ascii_uppercase())
    }
}

impl fmt::Debug for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Guid({})", self.0)
    }
}

impl fmt::Display for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Guid {
    type Err = InvalidGuid;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<String> for Guid {
    type Error = InvalidGuid;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<Guid> for String {
    fn from(value: Guid) -> Self {
        value.0.into()
    }
}

/// A new diagram unique id (`DUID`): eight upper case hexadecimal digits.
pub fn new_duid() -> String {
    let value = uuid::Uuid::new_v4().as_u128();
    format!("{:08X}", value & 0xFFFF_FFFF)
}

macro_rules! integer_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub i64);

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

integer_id!(
    /// `t_package.Package_ID`.
    PackageId
);
integer_id!(
    /// `t_object.Object_ID`.
    ElementId
);
integer_id!(
    /// `t_attribute.ID`.
    AttributeId
);
integer_id!(
    /// `t_operation.OperationID`.
    OperationId
);
integer_id!(
    /// `t_connector.Connector_ID`.
    ConnectorId
);
integer_id!(
    /// `t_diagram.Diagram_ID`.
    DiagramId
);
integer_id!(
    /// `t_diagramobjects.Instance_ID`.
    DiagramObjectId
);
integer_id!(
    /// `t_diagramlinks.Instance_ID`.
    DiagramLinkId
);

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use proptest::prelude::*;

    use super::{Guid, new_duid};

    /// FR-REPO-145: generated GUIDs follow EA's observed format.
    #[test]
    fn random_guids_use_eas_case_pattern() {
        let mut seen = HashSet::new();
        for _ in 0..1000 {
            let guid = Guid::new_random();
            let text = guid.as_str();
            assert_eq!(text.len(), 38);
            assert!(Guid::parse(text).is_ok());
            let groups: Vec<&str> = text[1..37].split('-').collect();
            assert_eq!(groups[2], groups[2].to_ascii_lowercase());
            for i in [0, 1, 3, 4] {
                assert_eq!(groups[i], groups[i].to_ascii_uppercase());
            }
            assert!(seen.insert(guid));
        }
    }

    /// FR-REPO-145: GUIDs in any case are accepted and compare equal.
    #[test]
    fn comparison_ignores_case() {
        let a = Guid::parse("{BED570BB-2030-4b03-8781-9E3872DF269A}").unwrap();
        let b = Guid::parse("{bed570bb-2030-4B03-8781-9e3872df269a}").unwrap();
        assert_eq!(a, b);
        assert_eq!(b.as_str(), "{bed570bb-2030-4B03-8781-9e3872df269a}");
        assert_eq!(b.canonical(), a.as_str());
    }

    #[test]
    fn rejects_malformed_text() {
        for bad in [
            "",
            "<none>",
            "BED570BB-2030-4b03-8781-9E3872DF269A",
            "{BED570BB-2030-4b03-8781-9E3872DF269}",
            "{BED570BB_2030-4b03-8781-9E3872DF269A}",
            "{GED570BB-2030-4b03-8781-9E3872DF269A}",
        ] {
            assert!(Guid::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn stored_text_is_kept_even_when_malformed() {
        let g = Guid::from_stored("{not-a-guid}");
        assert!(!g.is_well_formed());
        assert_eq!(g.canonical(), "{not-a-guid}");
        assert!(Guid::new_random().is_well_formed());
    }

    #[test]
    fn duids_are_eight_upper_hex_digits() {
        let duid = new_duid();
        assert_eq!(duid.len(), 8);
        assert!(
            duid.chars()
                .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase())
        );
    }

    proptest! {
        #[test]
        fn format_parses_back(value in any::<u128>()) {
            let guid = Guid::from_u128(value);
            prop_assert_eq!(Guid::parse(guid.as_str()), Ok(guid.clone()));
            prop_assert_eq!(guid.canonical(), guid.as_str().to_owned());
        }
    }
}
