//! Toolbox pages per diagram type (FR-DGM-217, FR-DGM-236, FR-DGM-237,
//! FR-UI-1391): which element and connector tools a diagram offers, as
//! data in the registry (decision D-07), so the desktop Toolbox, the
//! Toolbox shortcut menu and MCP `metamodel_describe` read the same pages.
//!
//! Items name stored types (`t_object.Object_Type`,
//! `t_connector.Connector_Type`) like the rest of the metamodel. A page
//! lists only types with a native notation; types still drawn as
//! placeholders are left out until their shapes exist.

use serde::Serialize;

/// The aggregation an association tool sets on its target end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EndAggregation {
    /// Shared aggregation (hollow diamond).
    Shared,
    /// Composite aggregation (filled diamond).
    Composite,
}

/// What a tool creates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToolKind {
    /// An element of a stored type, optionally stereotyped.
    Element {
        /// Stored element type.
        element_type: String,
        /// Stereotype applied on creation.
        #[serde(skip_serializing_if = "Option::is_none")]
        stereotype: Option<String>,
    },
    /// A connector of a stored type, drawn between two elements.
    Connector {
        /// Stored connector type.
        connector_type: String,
        /// Stereotype applied on creation.
        #[serde(skip_serializing_if = "Option::is_none")]
        stereotype: Option<String>,
        /// Aggregation set on the target end.
        #[serde(skip_serializing_if = "Option::is_none")]
        aggregation: Option<EndAggregation>,
        /// Connector direction `Source -> Destination` on creation.
        directed: bool,
    },
}

/// One tool of a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolboxItem {
    /// Stable identifier, unique within the registry.
    pub id: String,
    /// Label shown in the Toolbox.
    pub label: String,
    /// Key of the tool's icon in the front end's own artwork.
    pub icon: String,
    /// What the tool creates.
    pub tool: ToolKind,
}

/// A Toolbox page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolboxPage {
    /// Stable identifier.
    pub id: String,
    /// Page title.
    pub name: String,
    /// The tools, in display order.
    pub items: Vec<ToolboxItem>,
}

/// The Toolbox pages of every diagram type.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Toolboxes {
    pages: Vec<ToolboxPage>,
    /// Stored diagram type to the ids of its own pages.
    diagrams: Vec<(String, Vec<String>)>,
    /// Pages shown for every diagram type, after the type's own pages
    /// (FR-DGM-228).
    common: Vec<String>,
}

fn element(id: &str, label: &str, element_type: &str) -> ToolboxItem {
    ToolboxItem {
        id: id.to_owned(),
        label: label.to_owned(),
        icon: id.to_owned(),
        tool: ToolKind::Element {
            element_type: element_type.to_owned(),
            stereotype: None,
        },
    }
}

fn connector(id: &str, label: &str, connector_type: &str) -> ToolboxItem {
    ToolboxItem {
        id: id.to_owned(),
        label: label.to_owned(),
        icon: id.to_owned(),
        tool: ToolKind::Connector {
            connector_type: connector_type.to_owned(),
            stereotype: None,
            aggregation: None,
            directed: false,
        },
    }
}

fn stereotyped(mut item: ToolboxItem, stereotype: &str) -> ToolboxItem {
    match &mut item.tool {
        ToolKind::Element { stereotype: s, .. } | ToolKind::Connector { stereotype: s, .. } => {
            *s = Some(stereotype.to_owned());
        }
    }
    item
}

fn directed(mut item: ToolboxItem) -> ToolboxItem {
    if let ToolKind::Connector { directed: d, .. } = &mut item.tool {
        *d = true;
    }
    item
}

fn aggregated(mut item: ToolboxItem, kind: EndAggregation) -> ToolboxItem {
    if let ToolKind::Connector { aggregation, .. } = &mut item.tool {
        *aggregation = Some(kind);
    }
    item
}

fn page(id: &str, name: &str, items: Vec<ToolboxItem>) -> ToolboxPage {
    ToolboxPage {
        id: id.to_owned(),
        name: name.to_owned(),
        items,
    }
}

impl Toolboxes {
    /// The pages for a stored diagram type: its own pages, then the
    /// common pages (FR-DGM-217). Unknown types get the common pages.
    pub fn for_diagram(&self, diagram_type: &str) -> Vec<&ToolboxPage> {
        let own = self
            .diagrams
            .iter()
            .find(|(t, _)| t == diagram_type)
            .map_or(&[][..], |(_, ids)| ids.as_slice());
        own.iter()
            .chain(self.common.iter())
            .filter_map(|id| self.page(id))
            .collect()
    }

    /// Every page, in registration order.
    pub fn pages(&self) -> &[ToolboxPage] {
        &self.pages
    }

    /// A page by id.
    pub fn page(&self, id: &str) -> Option<&ToolboxPage> {
        self.pages.iter().find(|p| p.id == id)
    }

    /// A tool by id, from any page.
    pub fn item(&self, id: &str) -> Option<&ToolboxItem> {
        self.pages
            .iter()
            .flat_map(|p| p.items.iter())
            .find(|i| i.id == id)
    }

    /// Registers or replaces a page.
    pub fn register_page(&mut self, page: ToolboxPage) {
        match self.pages.iter_mut().find(|p| p.id == page.id) {
            Some(existing) => *existing = page,
            None => self.pages.push(page),
        }
    }

    /// Sets the pages of a stored diagram type.
    pub fn set_diagram_pages(&mut self, diagram_type: &str, pages: &[&str]) {
        let ids = pages.iter().map(|p| (*p).to_owned()).collect();
        match self.diagrams.iter_mut().find(|(t, _)| t == diagram_type) {
            Some(entry) => entry.1 = ids,
            None => self.diagrams.push((diagram_type.to_owned(), ids)),
        }
    }

    /// Adds a page shown on every diagram.
    pub fn add_common_page(&mut self, page: &str) {
        if !self.common.iter().any(|p| p == page) {
            self.common.push(page.to_owned());
        }
    }

    /// The built-in UML pages for the diagram types whose shapes exist.
    #[expect(clippy::too_many_lines, reason = "the built-in pages are data")]
    pub fn uml() -> Self {
        let mut t = Self::default();
        let association = || connector("association", "Associate", "Association");
        let aggregation = || {
            aggregated(
                connector("aggregation", "Aggregate", "Association"),
                EndAggregation::Shared,
            )
        };
        let composition = || {
            aggregated(
                connector("composition", "Compose", "Association"),
                EndAggregation::Composite,
            )
        };
        let generalization = || connector("generalization", "Generalize", "Generalization");
        let realization = || connector("realization", "Realize", "Realisation");
        let dependency = || connector("dependency", "Dependency", "Dependency");
        let usage = || connector("usage", "Usage", "Usage");
        let package = || element("package", "Package", "Package");
        let interface = || element("interface", "Interface", "Interface");
        let component = || element("component", "Component", "Component");
        let artifact = || element("artifact", "Artifact", "Artifact");

        t.register_page(page(
            "class.elements",
            "Class",
            vec![
                package(),
                element("class", "Class", "Class"),
                interface(),
                element("enumeration", "Enumeration", "Enumeration"),
                element("primitive", "Primitive", "PrimitiveType"),
                element("data_type", "DataType", "DataType"),
                element("signal", "Signal", "Signal"),
            ],
        ));
        t.register_page(page(
            "class.relationships",
            "Class Relationships",
            vec![
                association(),
                directed(connector(
                    "directed_association",
                    "Associate (directed)",
                    "Association",
                )),
                aggregation(),
                composition(),
                generalization(),
                realization(),
                connector("nesting", "Nesting", "Nesting"),
                dependency(),
                usage(),
            ],
        ));
        t.register_page(page(
            "package.elements",
            "Package",
            vec![package(), element("class", "Class", "Class"), interface()],
        ));
        t.register_page(page(
            "package.relationships",
            "Package Relationships",
            vec![
                stereotyped(
                    connector("package_import", "Package Import", "Package"),
                    "import",
                ),
                stereotyped(
                    connector("package_merge", "Package Merge", "Package"),
                    "merge",
                ),
                connector("nesting", "Nesting", "Nesting"),
                dependency(),
            ],
        ));
        t.register_page(page(
            "object.elements",
            "Object",
            vec![element("object", "Object", "Object"), package()],
        ));
        t.register_page(page(
            "object.relationships",
            "Object Relationships",
            vec![association(), dependency()],
        ));
        t.register_page(page(
            "usecase.elements",
            "Use Case",
            vec![
                element("actor", "Actor", "Actor"),
                element("use_case", "Use Case", "UseCase"),
                element("boundary", "System Boundary", "Boundary"),
                package(),
            ],
        ));
        t.register_page(page(
            "usecase.relationships",
            "Use Case Relationships",
            vec![
                connector("use", "Use", "UseCase"),
                stereotyped(connector("include", "Include", "UseCase"), "include"),
                stereotyped(connector("extend", "Extend", "UseCase"), "extend"),
                generalization(),
                association(),
                realization(),
            ],
        ));
        t.register_page(page(
            "component.elements",
            "Component",
            vec![component(), interface(), artifact(), package()],
        ));
        t.register_page(page(
            "component.relationships",
            "Component Relationships",
            vec![
                dependency(),
                realization(),
                usage(),
                connector("delegate", "Delegate", "Delegate"),
                association(),
                generalization(),
            ],
        ));
        t.register_page(page(
            "deployment.elements",
            "Deployment",
            vec![
                element("node", "Node", "Node"),
                element("device", "Device", "Device"),
                element(
                    "execution_environment",
                    "Execution Environment",
                    "ExecutionEnvironment",
                ),
                artifact(),
                component(),
                package(),
            ],
        ));
        t.register_page(page(
            "deployment.relationships",
            "Deployment Relationships",
            vec![
                connector(
                    "communication_path",
                    "Communication Path",
                    "CommunicationPath",
                ),
                connector("deploy", "Deploy", "Deployment"),
                connector("manifest", "Manifest", "Manifest"),
                association(),
                dependency(),
            ],
        ));
        t.register_page(page(
            "common.elements",
            "Common Elements",
            vec![
                element("note", "Note", "Note"),
                element("constraint", "Constraint", "Constraint"),
                element("text", "Text", "Text"),
                element("boundary", "System Boundary", "Boundary"),
                artifact(),
                element("requirement", "Requirement", "Requirement"),
            ],
        ));
        t.register_page(page(
            "common.relationships",
            "Common Relationships",
            vec![
                dependency(),
                realization(),
                stereotyped(connector("trace", "Trace", "Abstraction"), "trace"),
                connector("information_flow", "Information Flow", "InformationFlow"),
                connector("abstraction", "Abstraction", "Abstraction"),
                connector("substitution", "Substitution", "Substitution"),
                usage(),
                connector("note_link", "Notelink", "NoteLink"),
            ],
        ));
        for (diagram, own) in [
            ("Logical", ["class.elements", "class.relationships"]),
            ("Package", ["package.elements", "package.relationships"]),
            ("Object", ["object.elements", "object.relationships"]),
            ("Use Case", ["usecase.elements", "usecase.relationships"]),
            (
                "Component",
                ["component.elements", "component.relationships"],
            ),
            (
                "Deployment",
                ["deployment.elements", "deployment.relationships"],
            ),
        ] {
            t.set_diagram_pages(diagram, &own);
        }
        t.add_common_page("common.elements");
        t.add_common_page("common.relationships");
        t
    }
}

#[cfg(test)]
mod tests {
    use super::{ToolKind, Toolboxes};
    use crate::NotationRegistry;

    /// FR-DGM-217, FR-DGM-228: a diagram type's own pages come first, the
    /// common pages follow on every diagram.
    #[test]
    fn fr_dgm_217_pages_per_diagram_type() {
        let t = Toolboxes::uml();
        let names: Vec<&str> = t
            .for_diagram("Logical")
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        assert_eq!(
            names,
            [
                "Class",
                "Class Relationships",
                "Common Elements",
                "Common Relationships"
            ]
        );
        let unknown: Vec<&str> = t
            .for_diagram("Timing")
            .iter()
            .map(|p| p.id.as_str())
            .collect();
        assert_eq!(unknown, ["common.elements", "common.relationships"]);
    }

    /// Every tool names a type of the metamodel, and element tools only
    /// types that have a native shape.
    #[test]
    fn tools_name_metamodel_types_with_notation() {
        let registry = NotationRegistry::builtin();
        let m = registry.metamodel();
        for page in Toolboxes::uml().pages() {
            for item in &page.items {
                match &item.tool {
                    ToolKind::Element { element_type, .. } => {
                        let t = m.element_type(element_type).unwrap();
                        assert!(t.kind.is_some(), "{} has no shape", item.id);
                    }
                    ToolKind::Connector {
                        connector_type,
                        stereotype,
                        ..
                    } => {
                        let t = m.connector_type(connector_type).unwrap();
                        assert!(
                            t.kind_for(stereotype.as_deref().unwrap_or("")).is_some(),
                            "{} has no notation",
                            item.id
                        );
                    }
                }
            }
        }
    }

    /// Tools with the same id are the same tool on every page.
    #[test]
    fn tool_ids_are_consistent() {
        let t = Toolboxes::uml();
        for page in t.pages() {
            for item in &page.items {
                assert_eq!(t.item(&item.id), Some(item), "{}", item.id);
            }
        }
    }
}
