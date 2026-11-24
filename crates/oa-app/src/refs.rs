//! References to model items and their resolution (SRS 12.2).
//!
//! Every item is addressed by its GUID, by a human readable path
//! (`Model/Package/Element`, also reaching nested elements and diagrams) or,
//! inside a batch, by a local alias (`$name`) given to an item created
//! earlier in the same batch (FR-MCP-048).

use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use oa_model::{
    Attribute, Connector, Diagram, Element, ElementId, Guid, Operation, Package, PackageId,
    Parameter,
};
use oa_repo::ModelRead;

use crate::error::{AppError, AppResult};

/// A reference to a model item.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum Ref {
    /// `{XXXXXXXX-...}`: the item's GUID.
    Guid(Guid),
    /// `$name`: an item created earlier in the same batch.
    Alias(String),
    /// `Root/Package/Element`: a browser path.
    Path(String),
}

impl Ref {
    /// Parses `{GUID}`, `$alias` or a path.
    pub fn parse(text: &str) -> Self {
        let text = text.trim();
        if let Some(alias) = text.strip_prefix('$') {
            return Self::Alias(alias.to_owned());
        }
        if text.starts_with('{')
            && let Ok(guid) = Guid::parse(text)
        {
            return Self::Guid(guid);
        }
        Self::Path(text.to_owned())
    }
}

impl From<String> for Ref {
    fn from(value: String) -> Self {
        Self::parse(&value)
    }
}

impl From<&str> for Ref {
    fn from(value: &str) -> Self {
        Self::parse(value)
    }
}

impl From<&Guid> for Ref {
    fn from(value: &Guid) -> Self {
        Self::Guid(value.clone())
    }
}

impl From<Ref> for String {
    fn from(value: Ref) -> Self {
        value.to_string()
    }
}

impl fmt::Display for Ref {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Guid(g) => g.fmt(f),
            Self::Alias(a) => write!(f, "${a}"),
            Self::Path(p) => f.write_str(p),
        }
    }
}

/// A resolved item.
#[derive(Debug, Clone)]
#[expect(clippy::large_enum_variant, reason = "short lived resolution results")]
pub enum Item {
    /// A package.
    Package(Package),
    /// An element.
    Element(Element),
    /// A diagram.
    Diagram(Diagram),
    /// A connector.
    Connector(Connector),
    /// An attribute.
    Attribute(Attribute),
    /// An operation.
    Operation(Operation),
    /// A parameter.
    Parameter(Parameter),
}

impl Item {
    /// A word for the item kind.
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Package(_) => "package",
            Self::Element(_) => "element",
            Self::Diagram(_) => "diagram",
            Self::Connector(_) => "connector",
            Self::Attribute(_) => "attribute",
            Self::Operation(_) => "operation",
            Self::Parameter(_) => "parameter",
        }
    }
}

/// An owner of elements and diagrams: a package or an element.
#[derive(Debug, Clone)]
#[expect(clippy::large_enum_variant, reason = "short lived resolution results")]
pub enum Owner {
    /// A package.
    Package(Package),
    /// An element.
    Element(Element),
}

impl Owner {
    /// The package that holds the owner's contents.
    pub fn package(&self) -> PackageId {
        match self {
            Self::Package(p) => p.id,
            Self::Element(e) => e.package,
        }
    }

    /// The owning element, if the owner is one.
    pub fn element(&self) -> Option<ElementId> {
        match self {
            Self::Package(_) => None,
            Self::Element(e) => Some(e.id),
        }
    }
}

/// Resolves references against a model and the aliases of a batch.
pub struct Resolver<'a> {
    model: &'a dyn ModelRead,
    aliases: Option<&'a HashMap<String, Guid>>,
}

fn eq_name(a: &str, b: &str) -> bool {
    a == b
}

impl<'a> Resolver<'a> {
    /// A resolver over `model` with optional batch aliases.
    pub fn new(model: &'a dyn ModelRead, aliases: Option<&'a HashMap<String, Guid>>) -> Self {
        Self { model, aliases }
    }

    fn by_guid(&self, guid: &Guid) -> AppResult<Option<Item>> {
        let m = self.model;
        if let Some(p) = m.find_package(guid)? {
            return Ok(Some(Item::Package(p)));
        }
        if let Some(e) = m.find_element(guid)? {
            return Ok(Some(Item::Element(e)));
        }
        if let Some(d) = m.find_diagram(guid)? {
            return Ok(Some(Item::Diagram(d)));
        }
        if let Some(c) = m.find_connector(guid)? {
            return Ok(Some(Item::Connector(c)));
        }
        if let Some(a) = m.find_attribute(guid)? {
            return Ok(Some(Item::Attribute(a)));
        }
        if let Some(o) = m.find_operation(guid)? {
            return Ok(Some(Item::Operation(o)));
        }
        Ok(m.find_parameter(guid)?.map(Item::Parameter))
    }

    fn by_path(&self, path: &str) -> AppResult<Item> {
        let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let Some((first, rest)) = segments.split_first() else {
            return Err(AppError::NotFound(format!("empty path `{path}`")));
        };
        let unique = |mut found: Vec<Item>, segment: &str| -> AppResult<Item> {
            match found.len() {
                0 => Err(AppError::NotFound(format!("`{segment}` in path `{path}`"))),
                1 => Ok(found.remove(0)),
                n => Err(AppError::invalid(format!(
                    "path `{path}` is ambiguous: {n} items are named `{segment}`; use the GUID"
                ))),
            }
        };
        let roots: Vec<Item> = self
            .model
            .root_packages()?
            .into_iter()
            .filter(|p| eq_name(&p.name, first))
            .map(Item::Package)
            .collect();
        let mut current = unique(roots, first)?;
        for segment in rest {
            let mut found = Vec::new();
            match &current {
                Item::Package(p) => {
                    for child in self.model.child_packages(p.id)? {
                        if eq_name(&child.name, segment) {
                            found.push(Item::Package(child));
                        }
                    }
                    for e in self.model.package_elements(p.id)? {
                        if eq_name(&e.name, segment) {
                            found.push(Item::Element(e));
                        }
                    }
                    for d in self.model.package_diagrams(p.id)? {
                        if eq_name(&d.name, segment) {
                            found.push(Item::Diagram(d));
                        }
                    }
                }
                Item::Element(e) => {
                    for child in self.model.child_elements(e.id)? {
                        if eq_name(&child.name, segment) {
                            found.push(Item::Element(child));
                        }
                    }
                    for d in self.model.element_diagrams(e.id)? {
                        if eq_name(&d.name, segment) {
                            found.push(Item::Diagram(d));
                        }
                    }
                }
                other => {
                    return Err(AppError::NotFound(format!(
                        "`{segment}` in path `{path}`: a {} has no children",
                        other.kind_name()
                    )));
                }
            }
            current = unique(found, segment)?;
        }
        Ok(current)
    }

    /// Resolves any reference.
    ///
    /// # Errors
    ///
    /// Fails when nothing matches or a path is ambiguous.
    pub fn item(&self, r: &Ref) -> AppResult<Item> {
        match r {
            Ref::Guid(guid) => self
                .by_guid(guid)?
                .ok_or_else(|| AppError::NotFound(format!("no item with GUID {guid}"))),
            Ref::Alias(alias) => {
                let guid = self.aliases.and_then(|a| a.get(alias)).ok_or_else(|| {
                    AppError::NotFound(format!(
                        "alias ${alias} is not defined earlier in this batch"
                    ))
                })?;
                self.item(&Ref::Guid(guid.clone()))
            }
            Ref::Path(path) => self.by_path(path),
        }
    }

    fn wrong(r: &Ref, expected: &str, found: &Item) -> AppError {
        AppError::invalid(format!(
            "{r} is a {}, but a {expected} is required here",
            found.kind_name()
        ))
    }

    /// Resolves a package (an element twin of a package also resolves).
    ///
    /// # Errors
    ///
    /// Fails when the reference is not a package.
    pub fn package(&self, r: &Ref) -> AppResult<Package> {
        match self.item(r)? {
            Item::Package(p) => Ok(p),
            Item::Element(e) => match e.twin_package() {
                Some(id) => Ok(self.model.package(id)?),
                None => Err(Self::wrong(r, "package", &Item::Element(e))),
            },
            other => Err(Self::wrong(r, "package", &other)),
        }
    }

    /// Resolves an element (a non root package resolves to its twin).
    ///
    /// # Errors
    ///
    /// Fails when the reference is not an element.
    pub fn element(&self, r: &Ref) -> AppResult<Element> {
        match self.item(r)? {
            Item::Element(e) => Ok(e),
            Item::Package(p) => match p.element {
                Some(twin) => Ok(self.model.element(twin)?),
                None => Err(AppError::invalid(format!(
                    "{r} is a model root, which is not an element"
                ))),
            },
            other => Err(Self::wrong(r, "element", &other)),
        }
    }

    /// Resolves a package or element owner.
    ///
    /// # Errors
    ///
    /// Fails for other kinds of item.
    pub fn owner(&self, r: &Ref) -> AppResult<Owner> {
        match self.item(r)? {
            Item::Package(p) => Ok(Owner::Package(p)),
            Item::Element(e) => match e.twin_package() {
                Some(id) => Ok(Owner::Package(self.model.package(id)?)),
                None => Ok(Owner::Element(e)),
            },
            other => Err(Self::wrong(r, "package or element", &other)),
        }
    }

    /// Resolves a diagram.
    ///
    /// # Errors
    ///
    /// Fails when the reference is not a diagram.
    pub fn diagram(&self, r: &Ref) -> AppResult<Diagram> {
        match self.item(r)? {
            Item::Diagram(d) => Ok(d),
            other => Err(Self::wrong(r, "diagram", &other)),
        }
    }

    /// Resolves a connector.
    ///
    /// # Errors
    ///
    /// Fails when the reference is not a connector.
    pub fn connector(&self, r: &Ref) -> AppResult<Connector> {
        match self.item(r)? {
            Item::Connector(c) => Ok(c),
            other => Err(Self::wrong(r, "connector", &other)),
        }
    }

    /// Resolves an attribute.
    ///
    /// # Errors
    ///
    /// Fails when the reference is not an attribute.
    pub fn attribute(&self, r: &Ref) -> AppResult<Attribute> {
        match self.item(r)? {
            Item::Attribute(a) => Ok(a),
            other => Err(Self::wrong(r, "attribute", &other)),
        }
    }

    /// Resolves an operation.
    ///
    /// # Errors
    ///
    /// Fails when the reference is not an operation.
    pub fn operation(&self, r: &Ref) -> AppResult<Operation> {
        match self.item(r)? {
            Item::Operation(o) => Ok(o),
            other => Err(Self::wrong(r, "operation", &other)),
        }
    }

    /// Resolves a parameter.
    ///
    /// # Errors
    ///
    /// Fails when the reference is not a parameter.
    pub fn parameter(&self, r: &Ref) -> AppResult<Parameter> {
        match self.item(r)? {
            Item::Parameter(p) => Ok(p),
            other => Err(Self::wrong(r, "parameter", &other)),
        }
    }

    /// The browser path of a package.
    ///
    /// # Errors
    ///
    /// Fails when a package on the way is missing.
    pub fn package_path(&self, id: PackageId) -> AppResult<String> {
        let mut names = Vec::new();
        let mut at = Some(id);
        let mut guard = 0;
        while let Some(current) = at {
            let p = self.model.package(current)?;
            names.push(p.name);
            at = p.parent;
            guard += 1;
            if guard > 10_000 {
                return Err(AppError::invalid("package tree contains a cycle"));
            }
        }
        names.reverse();
        Ok(names.join("/"))
    }

    /// The browser path of an element.
    ///
    /// # Errors
    ///
    /// Fails when an owner on the way is missing.
    pub fn element_path(&self, element: &Element) -> AppResult<String> {
        if let Some(package) = element.twin_package() {
            return self.package_path(package);
        }
        let mut names = vec![element.name.clone()];
        let mut parent = element.parent;
        let mut guard = 0;
        while let Some(id) = parent {
            let e = self.model.element(id)?;
            names.push(e.name);
            parent = e.parent;
            guard += 1;
            if guard > 10_000 {
                return Err(AppError::invalid("element nesting contains a cycle"));
            }
        }
        names.reverse();
        Ok(format!(
            "{}/{}",
            self.package_path(element.package)?,
            names.join("/")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::Ref;

    #[test]
    fn parses_the_three_forms() {
        assert!(matches!(
            Ref::parse("{BED570BB-2030-4b03-8781-9E3872DF269A}"),
            Ref::Guid(_)
        ));
        assert_eq!(Ref::parse("$order"), Ref::Alias("order".into()));
        assert_eq!(
            Ref::parse("Model/Sales/Order"),
            Ref::Path("Model/Sales/Order".into())
        );
        assert_eq!(Ref::parse("{not a guid}"), Ref::Path("{not a guid}".into()));
        assert_eq!(Ref::parse("$order").to_string(), "$order");
    }
}
