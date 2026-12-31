//! Queries for an interactive editor: the Browser tree with features, the
//! Browser filter, the ancestors of an item, what a projected diagram's
//! scene ids stand for, default names of new elements and diagram display
//! options (SRS chapter 6 and 11, UI.44).

use std::collections::HashSet;

use serde::Serialize;

use oa_model::{Diagram, Element, ElementId, Guid, Package, PackageId};
use oa_repo::{SearchKind, SearchQuery};

use crate::edit::{DiagramDisplayOptions, ParameterDisplay};
use crate::error::{AppError, AppResult};
use crate::query::Queries;
use crate::refs::{Item, Ref};
use crate::scene::DiagramProjection;

/// The kind of a Browser node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    /// A package (a model root when it has no parent).
    Package,
    /// An element.
    Element,
    /// A diagram.
    Diagram,
    /// An attribute of an element.
    Attribute,
    /// An operation of an element.
    Operation,
}

/// One node of the Browser (FR-UI-1377).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BrowserNode {
    /// What the node is.
    pub kind: NodeKind,
    /// GUID of the item.
    pub guid: Guid,
    /// Name.
    pub name: String,
    /// Element or diagram type, `Package` for packages, the feature type
    /// for features.
    #[serde(rename = "type")]
    pub item_type: String,
    /// First stereotype.
    pub stereotype: String,
    /// Scope of an element or feature (`Public`, `Private`, ...).
    pub scope: String,
    /// Number of child nodes.
    pub child_count: usize,
}

/// A Browser filter hit with the GUIDs of its ancestors, root first
/// (FR-UI-1382).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BrowserMatch {
    /// The matching node.
    pub node: BrowserNode,
    /// Its ancestors, root first.
    pub ancestors: Vec<Guid>,
}

/// What a scene element of a projected diagram stands for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IndexedObject {
    /// The scene element id.
    pub scene_id: String,
    /// GUID of the placed element.
    pub element: Guid,
    /// GUID of the package when the element is a package twin.
    pub package: Option<Guid>,
    /// Stored element type.
    #[serde(rename = "type")]
    pub element_type: String,
    /// Element name.
    pub name: String,
    /// Bounds as stored: left, top, width, height.
    pub rect: [i64; 4],
}

/// What a scene connector of a projected diagram stands for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IndexedLink {
    /// The scene connector id.
    pub scene_id: String,
    /// GUID of the connector.
    pub connector: Guid,
    /// Stored connector type.
    #[serde(rename = "type")]
    pub connector_type: String,
    /// Connector name.
    pub name: String,
    /// `true` when the scene draws the connector from its stored target to
    /// its stored source (an aggregation stored at the source end), so the
    /// scene's waypoint order is the reverse of the stored one.
    pub reversed: bool,
}

/// The scene ids of a projected diagram and the model items behind them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiagramIndex {
    /// GUID of the diagram.
    pub diagram: Guid,
    /// Placed elements.
    pub objects: Vec<IndexedObject>,
    /// Shown connectors.
    pub links: Vec<IndexedLink>,
}

impl DiagramIndex {
    /// The placed element behind a scene element id.
    pub fn object(&self, scene_id: &str) -> Option<&IndexedObject> {
        self.objects.iter().find(|o| o.scene_id == scene_id)
    }

    /// The connector behind a scene connector id.
    pub fn link(&self, scene_id: &str) -> Option<&IndexedLink> {
        self.links.iter().find(|l| l.scene_id == scene_id)
    }

    /// The scene id of a placed element.
    pub fn scene_id_of_element(&self, element: &Guid) -> Option<&str> {
        self.objects
            .iter()
            .find(|o| &o.element == element || o.package.as_ref() == Some(element))
            .map(|o| o.scene_id.as_str())
    }

    /// The scene id of a shown connector.
    pub fn scene_id_of_connector(&self, connector: &Guid) -> Option<&str> {
        self.links
            .iter()
            .find(|l| &l.connector == connector)
            .map(|l| l.scene_id.as_str())
    }
}

impl Queries<'_> {
    fn browser_package_node(&self, p: &Package) -> AppResult<BrowserNode> {
        let m = self.model();
        let stereotype = match p.element {
            Some(twin) => m.element(twin)?.stereotype,
            None => String::new(),
        };
        let child_count = m.package_child_count(p.id)?;
        Ok(BrowserNode {
            kind: NodeKind::Package,
            guid: p.guid.clone(),
            name: p.name.clone(),
            item_type: "Package".to_owned(),
            stereotype,
            scope: String::new(),
            child_count,
        })
    }

    fn browser_element_node(&self, e: &Element) -> AppResult<BrowserNode> {
        if let Some(p) = e.twin_package() {
            return self.browser_package_node(&self.model().package(p)?);
        }
        let m = self.model();
        let child_count = m.element_diagrams(e.id)?.len()
            + m.child_elements(e.id)?.len()
            + m.attributes(e.id)?.len()
            + m.operations(e.id)?.len();
        Ok(BrowserNode {
            kind: NodeKind::Element,
            guid: e.guid.clone(),
            name: e.name.clone(),
            item_type: e.element_type.to_string(),
            stereotype: e.stereotype.clone(),
            scope: e.scope.clone(),
            child_count,
        })
    }

    fn browser_diagram_node(d: &Diagram) -> BrowserNode {
        BrowserNode {
            kind: NodeKind::Diagram,
            guid: d.guid.clone(),
            name: d.name.clone(),
            item_type: d.diagram_type.to_string(),
            stereotype: d.stereotype.clone(),
            scope: String::new(),
            child_count: 0,
        }
    }

    fn feature_nodes(&self, owner: ElementId) -> AppResult<Vec<BrowserNode>> {
        let m = self.model();
        let mut out = Vec::new();
        for a in m.attributes(owner)? {
            out.push(BrowserNode {
                kind: NodeKind::Attribute,
                guid: a.guid,
                name: a.name,
                item_type: a.type_name,
                stereotype: a.stereotype,
                scope: a.scope,
                child_count: 0,
            });
        }
        for o in m.operations(owner)? {
            out.push(BrowserNode {
                kind: NodeKind::Operation,
                guid: o.guid,
                name: o.name,
                item_type: o.return_type,
                stereotype: o.stereotype,
                scope: o.scope,
                child_count: 0,
            });
        }
        Ok(out)
    }

    /// The Browser nodes under `parent`, or the model roots when `None`:
    /// for a package its packages, diagrams and elements (FR-REPO-207
    /// order), for an element its diagrams, nested elements, attributes and
    /// operations.
    ///
    /// # Errors
    ///
    /// Fails when `parent` is not a package or an element.
    pub fn browser_children(&self, parent: Option<&Ref>) -> AppResult<Vec<BrowserNode>> {
        let m = self.model();
        let Some(parent) = parent else {
            return m
                .root_packages()?
                .iter()
                .map(|p| self.browser_package_node(p))
                .collect();
        };
        match self.resolver().item(parent)? {
            Item::Package(p) => self.package_children(p.id),
            Item::Element(e) => {
                if let Some(p) = e.twin_package() {
                    return self.package_children(p);
                }
                let mut out: Vec<BrowserNode> = m
                    .element_diagrams(e.id)?
                    .iter()
                    .map(Self::browser_diagram_node)
                    .collect();
                for child in m.child_elements(e.id)? {
                    out.push(self.browser_element_node(&child)?);
                }
                out.extend(self.feature_nodes(e.id)?);
                Ok(out)
            }
            other => Err(AppError::invalid(format!(
                "a {} has no children in the Browser",
                other.kind_name()
            ))),
        }
    }

    fn package_children(&self, package: PackageId) -> AppResult<Vec<BrowserNode>> {
        let m = self.model();
        let mut out = Vec::new();
        for p in m.child_packages(package)? {
            out.push(self.browser_package_node(&p)?);
        }
        out.extend(
            m.package_diagrams(package)?
                .iter()
                .map(Self::browser_diagram_node),
        );
        // Read and counted in bulk: a package may hold tens of thousands
        // of elements (FR-UI-1377).
        let counts = m.package_element_child_counts(package)?;
        for e in m.package_element_summaries(package)? {
            out.push(BrowserNode {
                kind: NodeKind::Element,
                child_count: counts.get(&e.id).copied().unwrap_or(0),
                guid: e.guid,
                name: e.name,
                item_type: e.element_type.to_string(),
                stereotype: e.stereotype,
                scope: e.scope,
            });
        }
        Ok(out)
    }

    /// The Browser node of an item.
    ///
    /// # Errors
    ///
    /// Fails when the item does not exist or is not shown in the Browser.
    pub fn browser_node(&self, r: &Ref) -> AppResult<BrowserNode> {
        match self.resolver().item(r)? {
            Item::Package(p) => self.browser_package_node(&p),
            Item::Element(e) => self.browser_element_node(&e),
            Item::Diagram(d) => Ok(Self::browser_diagram_node(&d)),
            Item::Attribute(a) => Ok(BrowserNode {
                kind: NodeKind::Attribute,
                guid: a.guid,
                name: a.name,
                item_type: a.type_name,
                stereotype: a.stereotype,
                scope: a.scope,
                child_count: 0,
            }),
            Item::Operation(o) => Ok(BrowserNode {
                kind: NodeKind::Operation,
                guid: o.guid,
                name: o.name,
                item_type: o.return_type,
                stereotype: o.stereotype,
                scope: o.scope,
                child_count: 0,
            }),
            other => Err(AppError::invalid(format!(
                "a {} is not shown in the Browser",
                other.kind_name()
            ))),
        }
    }

    fn package_ancestors(&self, mut package: Option<PackageId>) -> AppResult<Vec<Guid>> {
        let mut out = Vec::new();
        while let Some(id) = package {
            let p = self.model().package(id)?;
            out.push(p.guid);
            package = p.parent;
        }
        out.reverse();
        Ok(out)
    }

    fn element_ancestors(&self, e: &Element) -> AppResult<Vec<Guid>> {
        let mut chain = Vec::new();
        let mut parent = e.parent;
        while let Some(id) = parent {
            let p = self.model().element(id)?;
            chain.push(p.guid.clone());
            parent = p.parent;
        }
        chain.reverse();
        let mut out = self.package_ancestors(Some(e.package))?;
        out.extend(chain);
        Ok(out)
    }

    /// The GUIDs of the Browser nodes above an item, root first, for
    /// "Locate in Browser" (FR-UI-1383).
    ///
    /// # Errors
    ///
    /// Fails when the item does not exist.
    pub fn browser_ancestors(&self, r: &Ref) -> AppResult<Vec<Guid>> {
        let m = self.model();
        match self.resolver().item(r)? {
            Item::Package(p) => self.package_ancestors(p.parent),
            Item::Element(e) => match e.twin_package() {
                Some(p) => self.package_ancestors(m.package(p)?.parent),
                None => self.element_ancestors(&e),
            },
            Item::Diagram(d) => match d.parent {
                Some(parent) => {
                    let e = m.element(parent)?;
                    let mut out = self.element_ancestors(&e)?;
                    out.push(e.guid);
                    Ok(out)
                }
                None => self.package_ancestors(Some(d.package)),
            },
            Item::Attribute(a) => {
                let e = m.element(a.owner)?;
                let mut out = self.element_ancestors(&e)?;
                out.push(e.guid);
                Ok(out)
            }
            Item::Operation(o) => {
                let e = m.element(o.owner)?;
                let mut out = self.element_ancestors(&e)?;
                out.push(e.guid);
                Ok(out)
            }
            other => Err(AppError::invalid(format!(
                "a {} is not shown in the Browser",
                other.kind_name()
            ))),
        }
    }

    /// The Browser nodes whose name contains `text` (ignoring case), each
    /// with its ancestors, at most `limit` (FR-UI-1382).
    ///
    /// # Errors
    ///
    /// Fails when the repository cannot be read.
    pub fn browser_filter(&self, text: &str, limit: usize) -> AppResult<Vec<BrowserMatch>> {
        let needle = text.trim().to_lowercase();
        if needle.is_empty() {
            return Ok(Vec::new());
        }
        let hits = self.model().search(&SearchQuery {
            text: text.trim().to_owned(),
            kinds: vec![
                SearchKind::Package,
                SearchKind::Element,
                SearchKind::Diagram,
                SearchKind::Attribute,
                SearchKind::Operation,
            ],
            // Names, aliases and notes are searched; keep name matches.
            limit: limit.saturating_mul(4).max(limit),
            ..SearchQuery::default()
        })?;
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for hit in hits {
            if out.len() >= limit {
                break;
            }
            if !hit.name.to_lowercase().contains(&needle) || !seen.insert(hit.guid.clone()) {
                continue;
            }
            let r = Ref::Guid(hit.guid.clone());
            let node = self.browser_node(&r)?;
            out.push(BrowserMatch {
                ancestors: self.browser_ancestors(&r)?,
                node,
            });
        }
        Ok(out)
    }

    /// What every scene id of `projection`, the projection of the diagram
    /// `r` by [`Queries::diagram_scene`], stands for.
    ///
    /// # Errors
    ///
    /// Fails when the reference is not a diagram.
    pub fn diagram_index(
        &self,
        diagram: &Ref,
        projection: &DiagramProjection,
    ) -> AppResult<DiagramIndex> {
        let m = self.model();
        let d = self.resolver().diagram(diagram)?;
        let objects = m.diagram_objects(d.id)?;
        let mut indexed = Vec::new();
        for o in &objects {
            let e = m.element(o.element)?;
            let package = match e.twin_package() {
                Some(p) => Some(m.package(p)?.guid),
                None => None,
            };
            indexed.push(IndexedObject {
                scene_id: format!("object-{}", o.id.0),
                element: e.guid.clone(),
                package,
                element_type: e.element_type.to_string(),
                name: e.name.clone(),
                rect: [o.rect.left, o.rect.top, o.rect.width(), o.rect.height()],
            });
        }
        let mut links = Vec::new();
        for l in m.diagram_links(d.id)? {
            let scene_id = format!("link-{}", l.id.0);
            let Some(sc) = projection
                .scene
                .connectors
                .iter()
                .find(|c| c.id == scene_id)
            else {
                continue;
            };
            let c = m.connector(l.connector)?;
            let source_scene = objects
                .iter()
                .filter(|o| o.element == c.source.element)
                .map(|o| format!("object-{}", o.id.0))
                .collect::<Vec<_>>();
            links.push(IndexedLink {
                reversed: c.source.element != c.target.element
                    && !source_scene.contains(&sc.source),
                scene_id,
                connector: c.guid,
                connector_type: c.connector_type.to_string(),
                name: c.name,
            });
        }
        // The Messages of a sequence diagram are picked like lines.
        for message in &projection.scene.messages {
            let Some(id) = message
                .id
                .strip_prefix("message-")
                .and_then(|n| n.parse::<i64>().ok())
            else {
                continue;
            };
            let c = m.connector(oa_model::ConnectorId(id))?;
            links.push(IndexedLink {
                scene_id: message.id.clone(),
                connector: c.guid,
                connector_type: c.connector_type.to_string(),
                name: c.name,
                reversed: false,
            });
        }
        Ok(DiagramIndex {
            diagram: d.guid,
            objects: indexed,
            links,
        })
    }

    /// The default name of a new element of `element_type` in `owner`:
    /// the type name followed by the next number not yet used by elements
    /// of that type directly in the same package or element (FR-DGM-262).
    ///
    /// # Errors
    ///
    /// Fails when `owner` is not a package or an element.
    pub fn default_element_name(&self, owner: &Ref, element_type: &str) -> AppResult<String> {
        let m = self.model();
        let siblings = match self.resolver().owner(owner)? {
            crate::refs::Owner::Package(p) => m.package_elements(p.id)?,
            crate::refs::Owner::Element(e) => m.child_elements(e.id)?,
        };
        let prefix = element_type;
        let used: HashSet<u64> = siblings
            .iter()
            .filter(|e| e.element_type.as_str() == element_type)
            .filter_map(|e| e.name.strip_prefix(prefix)?.parse().ok())
            .collect();
        let n = (1..=used.len() as u64 + 1)
            .find(|n| !used.contains(n))
            .unwrap_or(1);
        Ok(format!("{prefix}{n}"))
    }

    /// The display options of a diagram (FR-DGM-084 to FR-DGM-122).
    ///
    /// # Errors
    ///
    /// Fails when the reference is not a diagram.
    pub fn diagram_display_options(&self, r: &Ref) -> AppResult<DiagramDisplayOptions> {
        let d = self.resolver().diagram(r)?;
        let (p, s) = (&d.options, &d.style_ex);
        Ok(DiagramDisplayOptions {
            use_alias: p.get_bool("UseAlias").unwrap_or(false),
            show_element_stereotypes: !p.get_bool("HideEStereo").unwrap_or(false),
            show_attributes: !p.get_bool("HideAtts").unwrap_or(false),
            show_operations: !p.get_bool("HideOps").unwrap_or(false),
            show_notes: s.get_bool("ShowNotes").unwrap_or(false),
            show_tags: p.get_bool("ShowTags").unwrap_or(false),
            show_constraints: p.get_bool("ShowCons").unwrap_or(false),
            show_package_contents: d.show_package_contents,
            show_foreign: d.show_foreign,
            show_qualifiers: !s.get_bool("HideQuals").unwrap_or(false),
            show_feature_stereotypes: !p.get_bool("HideStereo").unwrap_or(false),
            show_return_type: s.get_bool("ShowOpRetType").unwrap_or(true),
            show_property_string: !p.get_bool("HideProps").unwrap_or(false),
            suppress_brackets: s.get_bool("SuppressBrackets").unwrap_or(false),
            show_public: d.show_public,
            show_protected: d.show_protected,
            show_private: d.show_private,
            show_package: s.get_bool("AttPkg").unwrap_or(true),
            attribute_types: s.get_int("VisibleAttributeDetail") != Some(1),
            parameters: p
                .get_int("OpParams")
                .map_or(ParameterDisplay::TypeOnly, ParameterDisplay::from_code),
            suppress_connector_labels: s.get_bool("SuppConnectorLabels").unwrap_or(false),
        })
    }
}
