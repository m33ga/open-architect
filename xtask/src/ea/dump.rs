//! `cargo xtask ea dump`: Enterprise Architect's view of a project (read
//! through its automation interface by `xtask/ea/dump.ps1`) next to Open
//! Architect's view of the same file (read through `oa-repo`, the storage
//! layer every Open Architect front end uses), and a semantic comparison
//! of the two.
//!
//! Both views use the vocabulary of Enterprise Architect's automation
//! interface (`Element.Type`, `ConnectorEnd.Cardinality`, ...), keyed by
//! GUID, so every property Open Architect models compares directly. A
//! difference means the two tools read the same rows differently: Open
//! Architect stored a value in a form Enterprise Architect interprets
//! otherwise, or Open Architect misreads what Enterprise Architect wrote.

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::{Map, Value, json};

use oa_model::codec::Stereotype;
use oa_model::{
    Attribute, Connector, ConnectorEnd, ConstraintOwner, Diagram, Element, ElementId, Navigability,
    Operation, Package, PackageId, StereotypeOwner, TagOwner,
};
use oa_repo::{ModelRead, OpenMode, SqliteRepository};

use super::{Ea, work_copy, write_json};

fn stereotype_ex(list: &[Stereotype]) -> String {
    list.iter()
        .map(Stereotype::name)
        .collect::<Vec<_>>()
        .join(",")
}

fn tags(repo: &SqliteRepository, owner: &TagOwner) -> Result<Value> {
    Ok(Value::Array(
        repo.tagged_values(owner)?
            .into_iter()
            .map(|t| json!({ "name": t.name, "value": t.value, "notes": t.notes }))
            .collect(),
    ))
}

fn constraints(repo: &SqliteRepository, owner: ConstraintOwner) -> Result<Value> {
    Ok(Value::Array(
        repo.constraints(owner)?
            .into_iter()
            .map(
                |c| json!({ "name": c.name, "type": c.kind, "status": c.status, "notes": c.notes }),
            )
            .collect(),
    ))
}

fn navigable(end: &ConnectorEnd) -> &'static str {
    match end.navigability() {
        Navigability::Navigable => "Navigable",
        Navigability::NonNavigable => "Non-Navigable",
        Navigability::Unspecified => "Unspecified",
    }
}

/// Reads one project and turns its items into JSON shaped like
/// `dump.ps1`'s, with identifiers replaced by GUIDs.
struct View {
    repo: SqliteRepository,
    element_guid: HashMap<i64, String>,
    package_guid: HashMap<i64, String>,
    diagram_guid: HashMap<i64, String>,
    connector_guid: HashMap<i64, String>,
}

impl View {
    fn element(&self, id: Option<ElementId>) -> String {
        id.and_then(|i| self.element_guid.get(&i.0).cloned())
            .unwrap_or_default()
    }

    fn package(&self, id: Option<PackageId>) -> String {
        id.and_then(|i| self.package_guid.get(&i.0).cloned())
            .unwrap_or_default()
    }

    fn stereotypes(&self, owner: StereotypeOwner) -> Result<String> {
        Ok(stereotype_ex(&self.repo.stereotypes(owner)?))
    }

    fn package_json(&self, p: &Package, element: Option<&Element>) -> Result<Value> {
        Ok(json!({
            "guid": p.guid.to_string(), "name": p.name, "parent": self.package(p.parent),
            "notes": p.notes, "version": p.version, "treePos": p.position.unwrap_or(0),
            "flags": p.flags.to_string(), "isControlled": p.is_controlled,
            // A model root has no element to carry stereotypes.
            "stereotypeEx": self.stereotypes(StereotypeOwner::Package(p.id)).unwrap_or_default(),
            "codePath": p.code_path,
            "tags": match element {
                Some(e) => tags(&self.repo, &TagOwner::Element(e.id))?,
                None => Value::Null,
            },
        }))
    }

    fn attribute_json(&self, a: &Attribute) -> Result<Value> {
        Ok(json!({
            "guid": a.guid.to_string(), "name": a.name, "type": a.type_name,
            "classifier": self.element(a.classifier), "visibility": a.scope,
            "stereotype": a.stereotype,
            "stereotypeEx": self.stereotypes(StereotypeOwner::Attribute(a.id))?,
            "containment": a.containment, "isStatic": a.is_static,
            "isCollection": a.is_collection, "isOrdered": a.is_ordered,
            "allowDuplicates": a.allow_duplicates, "isConst": a.is_const,
            "isDerived": a.is_derived, "lowerBound": a.lower_bound, "upperBound": a.upper_bound,
            "container": a.container, "default": a.default, "notes": a.notes, "pos": a.position,
            "length": a.length, "precision": a.precision, "scale": a.scale,
            "style": a.style, "styleEx": a.style_ex.to_string(),
            "tags": tags(&self.repo, &TagOwner::Attribute(a.id))?,
            "constraints": constraints(&self.repo, ConstraintOwner::Attribute(a.id))?,
        }))
    }

    fn operation_json(&self, o: &Operation) -> Result<Value> {
        let mut params = Vec::new();
        for p in self.repo.parameters(o.id)? {
            params.push(json!({
                "guid": p.guid.to_string(), "name": p.name, "type": p.type_name,
                "classifier": self.element(p.classifier), "kind": p.kind.as_str(),
                "default": p.default, "isConst": p.is_const, "notes": p.notes,
                "position": p.position, "style": p.style, "styleEx": p.style_ex.to_string(),
                "tags": tags(&self.repo, &TagOwner::Parameter(p.guid.clone()))?,
            }));
        }
        Ok(json!({
            "guid": o.guid.to_string(), "name": o.name, "returnType": o.return_type,
            "classifier": self.element(o.classifier), "visibility": o.scope,
            "stereotype": o.stereotype,
            "stereotypeEx": self.stereotypes(StereotypeOwner::Operation(o.id))?,
            "concurrency": o.concurrency, "isStatic": o.is_static, "abstract": o.is_abstract,
            "isSynchronized": o.is_synchronized, "returnIsArray": o.return_array,
            "isConst": o.is_const, "isPure": o.is_pure, "isQuery": o.is_query,
            "isRoot": o.is_root, "isLeaf": o.is_leaf, "notes": o.notes,
            "behavior": o.behaviour, "code": o.code, "throws": o.throws,
            "pos": o.position, "style": o.style, "styleEx": o.style_ex.to_string(),
            "parameters": params,
            "tags": tags(&self.repo, &TagOwner::Operation(o.id))?,
            "preConditions": constraints(&self.repo, ConstraintOwner::OperationPre(o.id))?,
            "postConditions": constraints(&self.repo, ConstraintOwner::OperationPost(o.id))?,
        }))
    }

    fn element_json(&self, e: &Element) -> Result<Value> {
        let attributes = self
            .repo
            .attributes(e.id)?
            .iter()
            .map(|a| self.attribute_json(a))
            .collect::<Result<Vec<_>>>()?;
        let methods = self
            .repo
            .operations(e.id)?
            .iter()
            .map(|o| self.operation_json(o))
            .collect::<Result<Vec<_>>>()?;
        let partitions: Vec<Value> = oa_repo::partitions(&self.repo.cross_references(&e.guid)?)
            .into_iter()
            .map(|p| {
                json!({
                    "name": p.name, "size": p.size.map_or_default(|s| s.to_string()),
                    "operator": p.operator, "note": p.note,
                })
            })
            .collect();
        let stereotypes = self.repo.stereotypes(StereotypeOwner::Element(e.id))?;
        Ok(json!({
            "guid": e.guid.to_string(), "type": e.element_type.as_str(), "subtype": e.subtype,
            "name": e.name, "alias": e.alias, "notes": e.notes, "status": e.status,
            "stereotype": e.stereotype, "stereotypeEx": stereotype_ex(&stereotypes),
            "fqStereotype": stereotypes.first().and_then(Stereotype::fq_name).unwrap_or_default(),
            "visibility": e.scope, "abstract": if e.is_abstract { "1" } else { "0" },
            "multiplicity": e.multiplicity, "classifier": self.element(e.classifier),
            "package": self.package(Some(e.package)),
            "parent": self.element(e.parent), "treePos": e.position.unwrap_or(0),
            "phase": e.phase, "version": e.version, "author": e.author,
            "complexity": e.complexity, "persistence": e.persistence,
            "isLeaf": e.is_leaf, "isRoot": e.is_root, "isSpec": e.is_spec, "isActive": e.is_active,
            "genType": e.language, "genFile": e.gen_file, "genLinks": e.gen_links,
            "header1": e.header1, "header2": e.header2, "runState": e.run_state,
            "styleEx": e.style_ex.to_string(), "eventFlags": e.event_flags,
            "actionFlags": e.action_flags,
            "miscData": [e.pdata[0], e.pdata[1], e.pdata[2], e.pdata[3]],
            "tags": tags(&self.repo, &TagOwner::Element(e.id))?,
            "constraints": constraints(&self.repo, ConstraintOwner::Element(e.id))?,
            "attributes": attributes, "methods": methods, "partitions": partitions,
        }))
    }

    fn end_json(&self, end: &ConnectorEnd, tag: &TagOwner, st: StereotypeOwner) -> Result<Value> {
        Ok(json!({
            "role": end.role, "roleType": end.role_type, "roleNote": end.role_notes,
            "cardinality": end.multiplicity, "navigable": navigable(end),
            "aggregation": end.aggregation.code(), "containment": end.containment,
            "ordering": i64::from(end.is_ordered), "qualifier": end.qualifier,
            "constraint": end.constraint, "visibility": end.access,
            "stereotypeEx": self.stereotypes(st)?, "isChangeable": end.changeable,
            "allowDuplicates": end.allow_duplicates(), "derived": end.derived(),
            "derivedUnion": end.derived_union(), "ownedByClassifier": end.owned(),
            "tags": tags(&self.repo, tag)?,
        }))
    }

    fn connector_json(&self, c: &Connector) -> Result<Value> {
        Ok(json!({
            "guid": c.guid.to_string(), "type": c.connector_type.as_str(), "subtype": c.subtype,
            "name": c.name, "notes": c.notes, "direction": c.direction.as_str(),
            "stereotype": c.stereotype,
            "stereotypeEx": self.stereotypes(StereotypeOwner::Connector(c.id))?,
            "client": self.element(Some(c.source.element)),
            "supplier": self.element(Some(c.target.element)),
            "diagram": c.diagram.and_then(|d| self.diagram_guid.get(&d.0).cloned()).unwrap_or_default(),
            "routeStyle": c.route_style, "color": c.line_color.0,
            "isLeaf": c.is_leaf, "isRoot": c.is_root, "isSpec": c.is_spec,
            "sequenceNo": c.sequence, "stateFlags": c.state_flags, "eventFlags": c.event_flags,
            "transitionGuard": c.guard(), "styleEx": c.style_ex.to_string(),
            "virtualInheritance": c.virtual_inheritance,
            "startPointX": c.start_point.0, "startPointY": c.start_point.1,
            "endPointX": c.end_point.0, "endPointY": c.end_point.1,
            "miscData": [c.pdata[0], c.pdata[1], c.pdata[2], c.pdata[3], c.default_geometry],
            "clientEnd": self.end_json(&c.source, &TagOwner::ConnectorSource(c.id), StereotypeOwner::ConnectorSource(c.id))?,
            "supplierEnd": self.end_json(&c.target, &TagOwner::ConnectorTarget(c.id), StereotypeOwner::ConnectorTarget(c.id))?,
            "tags": tags(&self.repo, &TagOwner::Connector(c.id))?,
            "constraints": constraints(&self.repo, ConstraintOwner::Connector(c.id))?,
        }))
    }

    fn diagram_json(&self, d: &Diagram) -> Result<Value> {
        let objects: Vec<Value> = self
            .repo
            .diagram_objects(d.id)?
            .into_iter()
            .map(|o| {
                let (top, left, right, bottom) = o.rect.to_ea();
                let ap = o.style.appearance();
                json!({
                    "element": self.element_guid.get(&o.element.0).cloned()
                        .unwrap_or_else(|| format!("#{}", o.element.0)),
                    "left": left, "top": top, "right": right, "bottom": bottom,
                    "sequence": o.z_order, "style": o.style.to_string(),
                    "backgroundColor": ap.fill.map(|c| c.0),
                    "borderColor": ap.line_color.map(|c| c.0),
                    "borderLineWidth": ap.line_width,
                    "fontColor": ap.font_color.map(|c| c.0),
                    "fontBold": ap.bold, "fontItalic": ap.italic, "fontUnderline": ap.underline,
                })
            })
            .collect();
        let links: Vec<Value> = self
            .repo
            .diagram_links(d.id)?
            .into_iter()
            .map(|l| {
                json!({
                    "connector": self.connector_guid.get(&l.connector.0).cloned()
                        .unwrap_or_else(|| format!("#{}", l.connector.0)),
                    "geometry": l.geometry.to_string(), "style": l.style.to_string(),
                    "path": l.path.to_string(), "isHidden": l.hidden,
                    "lineColor": l.style.color().map_or(-1, |c| c.0),
                    "lineWidth": l.style.width().unwrap_or(1),
                })
            })
            .collect();
        Ok(json!({
            "guid": d.guid.to_string(), "name": d.name, "type": d.diagram_type.as_str(),
            "stereotype": d.stereotype, "notes": d.notes, "author": d.author,
            "version": d.version, "package": self.package(Some(d.package)),
            "parent": self.element(d.parent),
            "showDetails": i64::from(d.show_details), "showPublic": d.show_public,
            "showPrivate": d.show_private, "showProtected": d.show_protected,
            "showPackageContents": d.show_package_contents, "isLocked": d.locked,
            "orientation": d.orientation, "cx": d.page_width, "cy": d.page_height,
            "scale": d.scale, "extendedStyle": d.options.to_string(),
            "styleEx": d.style_ex.to_string(), "swimlanes": d.swimlanes.to_string(),
            "objects": objects, "links": links,
        }))
    }
}

/// Open Architect's view of a project, shaped like `dump.ps1`'s output.
pub(crate) fn open_architect_view(path: &Path) -> Result<Value> {
    let repo = SqliteRepository::open(path, OpenMode::ReadOnly)?;
    // Walk the browser tree once: every package, element, diagram and
    // connector, in browser order.
    let mut packages = Vec::new();
    let mut stack: Vec<PackageId> = repo.root_packages()?.iter().map(|p| p.id).collect();
    while let Some(id) = stack.pop() {
        stack.extend(repo.child_packages(id)?.iter().map(|c| c.id));
        packages.push(repo.package(id)?);
    }
    let mut elements = Vec::new();
    let mut diagrams = Vec::new();
    for p in &packages {
        diagrams.extend(repo.package_diagrams(p.id)?);
        // A package's own element (same GUID) carries its tags, its
        // connectors and its place on diagrams.
        if let Some(e) = repo.find_element(&p.guid)? {
            elements.push(e);
        }
        let mut queue = repo.package_elements(p.id)?;
        while let Some(e) = queue.pop() {
            queue.extend(repo.child_elements(e.id)?);
            diagrams.extend(repo.element_diagrams(e.id)?);
            elements.push(e);
        }
    }
    let mut connectors: BTreeMap<String, Connector> = BTreeMap::new();
    for e in &elements {
        for c in repo.element_connectors(e.id)? {
            connectors.entry(c.guid.to_string()).or_insert(c);
        }
    }
    let view = View {
        element_guid: elements
            .iter()
            .map(|e| (e.id.0, e.guid.to_string()))
            .collect(),
        package_guid: packages
            .iter()
            .map(|p| (p.id.0, p.guid.to_string()))
            .collect(),
        diagram_guid: diagrams
            .iter()
            .map(|d| (d.id.0, d.guid.to_string()))
            .collect(),
        connector_guid: connectors
            .values()
            .map(|c| (c.id.0, c.guid.to_string()))
            .collect(),
        repo,
    };
    let package_views = packages
        .iter()
        .map(|p| {
            let element = elements.iter().find(|e| e.guid == p.guid);
            view.package_json(p, element)
        })
        .collect::<Result<Vec<_>>>()?;
    let element_views = elements
        .iter()
        .filter(|e| e.element_type.as_str() != "Package")
        .map(|e| view.element_json(e))
        .collect::<Result<Vec<_>>>()?;
    let connector_views = connectors
        .values()
        .map(|c| view.connector_json(c))
        .collect::<Result<Vec<_>>>()?;
    let diagram_views = diagrams
        .iter()
        .map(|d| view.diagram_json(d))
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({
        "project": path.file_name().map(|f| f.to_string_lossy().into_owned()),
        "packages": package_views, "elements": element_views,
        "connectors": connector_views, "diagrams": diagram_views,
    }))
}

/// One property that differs between the two views.
#[derive(Debug)]
pub(crate) struct ViewDifference {
    pub(crate) kind: &'static str,
    pub(crate) item: String,
    pub(crate) path: String,
    pub(crate) ea: String,
    pub(crate) oa: String,
}

impl ViewDifference {
    fn to_json(&self) -> Value {
        json!({ "kind": self.kind, "item": self.item, "path": self.path, "ea": self.ea, "oa": self.oa })
    }
}

/// Fields that only one view reports, or that differ by design (the
/// diagram's stereotype list is not read by the view above).
const IGNORED: &[&str] = &["stereotypeEx@diagram"];

fn scalar(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

/// Booleans and the numbers 0 and 1 compare equal, as do null and empty
/// text: the automation interface reports some flags as numbers. GUIDs
/// compare without regard to case, as both programs look them up.
fn same(a: &Value, b: &Value) -> bool {
    let norm = |v: &Value| match v {
        Value::Bool(true) => "1".to_owned(),
        Value::Bool(false) => "0".to_owned(),
        Value::Null => String::new(),
        other => scalar(other),
    };
    let (a, b) = (norm(a), norm(b));
    let guid = |s: &str| s.starts_with('{') && s.ends_with('}');
    if guid(&a) && guid(&b) {
        a.eq_ignore_ascii_case(&b)
    } else {
        a == b
    }
}

fn compare_value(
    kind: &'static str,
    item: &str,
    path: &str,
    ea: &Value,
    oa: &Value,
    out: &mut Vec<ViewDifference>,
) {
    match (ea, oa) {
        (Value::Object(e), Value::Object(o)) => {
            for (k, ov) in o {
                if let Some(ev) = e.get(k) {
                    let p = if path.is_empty() {
                        k.clone()
                    } else {
                        format!("{path}.{k}")
                    };
                    compare_value(kind, item, &p, ev, ov, out);
                }
            }
        }
        (Value::Array(e), Value::Array(o)) => {
            if e.len() != o.len() {
                out.push(ViewDifference {
                    kind,
                    item: item.to_owned(),
                    path: format!("{path} (count)"),
                    ea: e.len().to_string(),
                    oa: o.len().to_string(),
                });
            }
            // Partitions are ordered (their order is their meaning); other
            // lists match by GUID or name, since the two tools list tags and
            // features in different orders.
            if path.ends_with("partitions") {
                for (i, (ev, ov)) in e.iter().zip(o).enumerate() {
                    compare_value(kind, item, &format!("{path}[{i}]"), ev, ov, out);
                }
                return;
            }
            let key = |v: &Value, i: usize| -> String {
                v.get("guid")
                    .and_then(Value::as_str)
                    .filter(|g| !g.is_empty())
                    .map(str::to_ascii_uppercase)
                    .or_else(|| v.get("name").and_then(Value::as_str).map(str::to_owned))
                    .unwrap_or_else(|| i.to_string())
            };
            let keyed = |list: &[Value]| -> Vec<(String, Value)> {
                let mut seen: HashMap<String, usize> = HashMap::new();
                list.iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let k = key(v, i);
                        let n = seen.entry(k.clone()).or_default();
                        *n += 1;
                        (if *n > 1 { format!("{k}#{n}") } else { k }, v.clone())
                    })
                    .collect()
            };
            let ea_items: BTreeMap<String, Value> = keyed(e).into_iter().collect();
            for (k, ov) in keyed(o) {
                match ea_items.get(&k) {
                    Some(ev) => compare_value(kind, item, &format!("{path}[{k}]"), ev, &ov, out),
                    None => out.push(ViewDifference {
                        kind,
                        item: item.to_owned(),
                        path: format!("{path}[{k}]"),
                        ea: "<not shown>".to_owned(),
                        oa: "present".to_owned(),
                    }),
                }
            }
        }
        // Open Architect does not model the value (null), or both are empty.
        (_, Value::Null) => {}
        (Value::Null, Value::Array(o)) if o.is_empty() => {}
        _ => {
            if !same(ea, oa) {
                out.push(ViewDifference {
                    kind,
                    item: item.to_owned(),
                    path: path.to_owned(),
                    ea: scalar(ea),
                    oa: scalar(oa),
                });
            }
        }
    }
}

fn index(view: &Value, key: &str) -> BTreeMap<String, Value> {
    view.get(key).and_then(Value::as_array).map_or_default(|a| {
        a.iter()
            .filter_map(|v| Some((v.get("guid")?.as_str()?.to_ascii_uppercase(), v.clone())))
            .collect()
    })
}

/// Compares Enterprise Architect's view (`ea`) with Open Architect's
/// (`oa`) item by item. When Enterprise Architect's view is a sample
/// (`dump.ps1 -MaxElements`), items it did not reach are not differences.
pub(crate) fn compare(ea: &Value, oa: &Value) -> Vec<ViewDifference> {
    let limited = ea.get("limited").and_then(Value::as_bool).unwrap_or(false);
    let mut out = Vec::new();
    for (key, kind) in [
        ("packages", "package"),
        ("elements", "element"),
        ("connectors", "connector"),
        ("diagrams", "diagram"),
    ] {
        let e = index(ea, key);
        let o = index(oa, key);
        for (guid, ov) in &o {
            let name = format!(
                "{} {}",
                ov.get("type").and_then(Value::as_str).unwrap_or(kind),
                ov.get("name").and_then(Value::as_str).unwrap_or("")
            );
            match e.get(guid) {
                None if limited => {}
                None => out.push(ViewDifference {
                    kind,
                    item: name,
                    path: String::new(),
                    ea: "<not shown>".to_owned(),
                    oa: guid.clone(),
                }),
                Some(ev) => {
                    let mut ov = ov.clone();
                    if kind == "diagram"
                        && let Some(m) = ov.as_object_mut()
                    {
                        m.retain(|k, _| !IGNORED.contains(&format!("{k}@diagram").as_str()));
                    }
                    if kind == "diagram" {
                        compare_diagram(&name, ev, &ov, &mut out);
                    } else {
                        compare_value(kind, &name, "", ev, &ov, &mut out);
                    }
                }
            }
        }
        for (guid, ev) in &e {
            if !o.contains_key(guid) {
                out.push(ViewDifference {
                    kind,
                    item: format!(
                        "{} {}",
                        ev.get("type").and_then(Value::as_str).unwrap_or(kind),
                        ev.get("name").and_then(Value::as_str).unwrap_or("")
                    ),
                    path: String::new(),
                    ea: guid.clone(),
                    oa: "<not read>".to_owned(),
                });
            }
        }
    }
    out
}

/// Diagram objects and links match by element and connector GUID, not by
/// position in the list.
fn compare_diagram(name: &str, ea: &Value, oa: &Value, out: &mut Vec<ViewDifference>) {
    let strip = |v: &Value| {
        let mut m: Map<String, Value> = v.as_object().cloned().unwrap_or_default();
        m.remove("objects");
        m.remove("links");
        Value::Object(m)
    };
    compare_value("diagram", name, "", &strip(ea), &strip(oa), out);
    for (list, key) in [("objects", "element"), ("links", "connector")] {
        let by = |v: &Value| -> BTreeMap<String, Value> {
            v.get(list).and_then(Value::as_array).map_or_default(|a| {
                a.iter()
                    .filter_map(|x| Some((x.get(key)?.as_str()?.to_ascii_uppercase(), x.clone())))
                    .collect()
            })
        };
        let (e, o) = (by(ea), by(oa));
        for (k, ov) in &o {
            match e.get(k) {
                Some(ev) => compare_value("diagram", name, &format!("{list}[{k}]"), ev, ov, out),
                None => out.push(ViewDifference {
                    kind: "diagram",
                    item: name.to_owned(),
                    path: format!("{list}[{k}]"),
                    ea: "<not shown>".to_owned(),
                    oa: "present".to_owned(),
                }),
            }
        }
        for (k, ev) in &e {
            // Enterprise Architect lists a link for every connector it draws,
            // stored or not; one without a stored row has no geometry.
            let unstored = list == "links"
                && ["geometry", "style", "path"]
                    .iter()
                    .all(|f| ev.get(*f).and_then(Value::as_str).unwrap_or("").is_empty());
            if !o.contains_key(k) && !unstored {
                out.push(ViewDifference {
                    kind: "diagram",
                    item: name.to_owned(),
                    path: format!("{list}[{k}]"),
                    ea: "present".to_owned(),
                    oa: "<not read>".to_owned(),
                });
            }
        }
    }
}

/// The differences as Markdown, grouped by property so a value that differs
/// on many items reads as one finding.
pub(crate) fn to_markdown(diffs: &[ViewDifference], project: &str) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Enterprise Architect's and Open Architect's view of {project}\n\n{} differences.\n",
        diffs.len()
    );
    let mut groups: BTreeMap<(&str, String, &str, &str), Vec<&str>> = BTreeMap::new();
    for d in diffs {
        // Collapse list indexes so the same property groups together.
        let generic: String = d
            .path
            .split('.')
            .map(|p| p.split('[').next().unwrap_or(p))
            .collect::<Vec<_>>()
            .join(".");
        groups
            .entry((d.kind, generic, d.ea.as_str(), d.oa.as_str()))
            .or_default()
            .push(d.item.as_str());
    }
    let _ = writeln!(
        out,
        "| Kind | Property | Items | Enterprise Architect | Open Architect |"
    );
    let _ = writeln!(out, "|---|---|---|---|---|");
    for ((kind, path, ea, oa), items) in groups {
        let shown = if items.len() > 5 {
            format!("{} items: {}, ...", items.len(), items[..5].join("; "))
        } else {
            items.join("; ")
        };
        let cell = |s: &str| {
            let s = s.replace('|', "\\|").replace(['\r', '\n'], " ");
            if s.chars().count() > 300 {
                format!("{}...", s.chars().take(300).collect::<String>())
            } else {
                s
            }
        };
        let _ = writeln!(
            out,
            "| {kind} | {path} | {} | {} | {} |",
            cell(&shown),
            cell(ea),
            cell(oa)
        );
    }
    out
}

/// Runs `cargo xtask ea dump`: reads a copy of `project` with Open
/// Architect and then with Enterprise Architect, and writes both views
/// (`oa.json`, `ea.json`) and their differences (`differences.md`,
/// `differences.json`) to `out`. Returns the number of differences.
pub(crate) fn run(
    ea: &Ea,
    project: &Path,
    out: &Path,
    max_elements: u32,
    timeout: Duration,
) -> Result<usize> {
    let copy = work_copy(project, &out.join("work"))?;
    // Open Architect reads the copy before Enterprise Architect opens it:
    // Enterprise Architect may write to a project it opens.
    let oa = open_architect_view(&copy)?;
    let mut args: Vec<OsString> = vec!["-Project".into(), copy.clone().into_os_string()];
    if max_elements > 0 {
        args.push("-MaxElements".into());
        args.push(max_elements.to_string().into());
    }
    let ea_view = ea.run("dump", &args, timeout)?;
    let diffs = compare(&ea_view, &oa);
    write_json(&out.join("ea.json"), &ea_view)?;
    write_json(&out.join("oa.json"), &oa)?;
    write_json(
        &out.join("differences.json"),
        &Value::Array(diffs.iter().map(ViewDifference::to_json).collect()),
    )?;
    let report = out.join("differences.md");
    std::fs::write(&report, to_markdown(&diffs, &project.to_string_lossy()))
        .with_context(|| format!("writing {}", report.display()))?;
    println!(
        "ea dump: {} differences between Enterprise Architect's and Open Architect's view of {}; \
         see {}",
        diffs.len(),
        project.display(),
        report.display()
    );
    Ok(diffs.len())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::compare;

    fn element(guid: &str, attributes: &serde_json::Value) -> serde_json::Value {
        json!({ "guid": guid, "type": "Class", "name": "Order", "abstract": false,
                "attributes": attributes })
    }

    #[test]
    fn equal_views_have_no_differences_and_flags_compare_as_numbers() {
        let ea = json!({ "elements": [element("{A}", &json!([{ "guid": "{B}", "name": "id", "isStatic": 0 }]))] });
        let oa = json!({ "elements": [element("{a}", &json!([{ "guid": "{b}", "name": "id", "isStatic": false }]))] });
        assert!(compare(&ea, &oa).is_empty(), "{:?}", compare(&ea, &oa));
    }

    #[test]
    fn a_changed_property_is_reported_with_its_path() {
        let ea = json!({ "elements": [element("{A}", &json!([{ "guid": "{B}", "name": "id", "type": "int" }]))] });
        let oa = json!({ "elements": [element("{A}", &json!([{ "guid": "{B}", "name": "id", "type": "long" }]))] });
        let diffs = compare(&ea, &oa);
        assert_eq!(diffs.len(), 1, "{diffs:?}");
        assert!(diffs[0].path.contains("type"), "{diffs:?}");
        assert_eq!(
            (diffs[0].ea.as_str(), diffs[0].oa.as_str()),
            ("int", "long")
        );
    }

    #[test]
    fn items_only_one_side_shows_are_reported_unless_the_dump_was_limited() {
        let ea = json!({ "elements": [] });
        let oa = json!({ "elements": [element("{A}", &json!([]))] });
        assert_eq!(compare(&ea, &oa).len(), 1);
        let limited = json!({ "elements": [], "limited": true });
        assert!(compare(&limited, &oa).is_empty());
    }
}
