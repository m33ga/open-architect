//! Packages, elements and features.

use oa_model::codec::Stereotype;
use oa_model::{
    Attribute, Element, ElementType, Operation, Package, Parameter, ParameterKind, StereotypeOwner,
    TagOwner,
};

use super::Exec;
use crate::command::{
    AttributePatch, AttributeSpec, Command, ElementPatch, ElementSpec, OperationPatch,
    OperationSpec, ParameterPatch, ParameterSpec,
};
use crate::error::{AppError, AppResult};
use crate::refs::{Item, Owner, Ref};

/// Height Enterprise Architect gives a Loop or Conditional Node section.
const SECTION_SIZE: f64 = 40.0;

fn stereotypes(names: &[String]) -> Vec<Stereotype> {
    names.iter().map(|n| Stereotype::new(n)).collect()
}

fn require_name(name: &str, what: &str) -> AppResult<()> {
    if name.trim().is_empty() {
        return Err(AppError::invalid(format!(
            "a {what} needs a non-empty name"
        )));
    }
    Ok(())
}

/// Splits `lower..upper` or a single bound.
fn bounds(multiplicity: &str) -> (String, String) {
    match multiplicity.split_once("..") {
        Some((lower, upper)) => (lower.trim().to_owned(), upper.trim().to_owned()),
        None => (
            multiplicity.trim().to_owned(),
            multiplicity.trim().to_owned(),
        ),
    }
}

fn set<T: Clone>(target: &mut T, value: Option<&T>) {
    if let Some(v) = value {
        target.clone_from(v);
    }
}

#[expect(clippy::too_many_lines, reason = "one match arm per command")]
pub(super) fn run(x: &mut Exec<'_>, command: &Command) -> AppResult<()> {
    match command {
        Command::CreateRoot { name, local } => {
            require_name(name, "model root")?;
            let package = Package::new(name.clone(), None);
            x.w.insert_package(&package)?;
            x.created(local.as_ref(), "package", &package.guid, name)
        }
        Command::CreatePackage {
            parent,
            name,
            notes,
            local,
        } => {
            require_name(name, "package")?;
            let parent = x.resolver().package(parent)?;
            let mut package = Package::new(name.clone(), Some(parent.id));
            package.notes.clone_from(notes);
            x.w.insert_package(&package)?;
            x.created(local.as_ref(), "package", &package.guid, name)
        }
        Command::UpdatePackage { package, patch } => {
            let mut p = x.resolver().package(package)?;
            if let Some(name) = &patch.name {
                require_name(name, "package")?;
            }
            set(&mut p.name, patch.name.as_ref());
            set(&mut p.notes, patch.notes.as_ref());
            set(&mut p.version, patch.version.as_ref());
            Ok(x.w.update_package(&p)?)
        }
        Command::MovePackage { package, parent } => {
            let mut p = x.resolver().package(package)?;
            let target = x.resolver().package(parent)?;
            if x.package_is_within(target.id, p.id)? {
                return Err(AppError::invalid(format!(
                    "cannot move package {} into itself or one of its sub-packages",
                    p.name
                )));
            }
            p.parent = Some(target.id);
            p.position = None;
            let siblings = x.model().child_packages(target.id)?;
            p.position = Some(oa_model::next_position(
                siblings.iter().filter_map(|s| s.position),
            ));
            Ok(x.w.update_package(&p)?)
        }
        Command::DeletePackage { package } => {
            let p = x.resolver().package(package)?;
            if p.is_root() {
                let m = x.model();
                if !m.child_packages(p.id)?.is_empty()
                    || !m.package_elements(p.id)?.is_empty()
                    || !m.package_diagrams(p.id)?.is_empty()
                {
                    return Err(AppError::invalid(format!(
                        "model root {} can only be deleted when it is empty (FR-REPO-174)",
                        p.name
                    )));
                }
            }
            Ok(x.w.delete_package(p.id)?)
        }
        Command::CreateElement { owner, spec, local } => {
            create_element(x, owner, spec, local.as_ref())
        }
        Command::UpdateElement { element, patch } => update_element(x, element, patch),
        Command::MoveElement { element, owner } => move_element(x, element, owner),
        Command::ReorderElement { element, position } => reorder_element(x, element, *position),
        Command::DeleteElement { element } => {
            let e = x.resolver().element(element)?;
            Ok(x.w.delete_element(e.id)?)
        }
        Command::ChangeElementType {
            element,
            element_type,
        } => {
            let mut e = x.resolver().element(element)?;
            Exec::not_twin(&e, "change its type")?;
            if *element_type == ElementType::Package {
                return Err(AppError::invalid(
                    "an element cannot become a Package; create a package instead",
                ));
            }
            e.element_type = element_type.clone();
            Ok(x.w.update_element(&e)?)
        }
        Command::AddAttribute {
            owner,
            spec,
            position,
        } => {
            let owner = x.resolver().element(owner)?;
            add_attribute(x, &owner, spec, *position)
        }
        Command::UpdateAttribute { attribute, patch } => update_attribute(x, attribute, patch),
        Command::AddOperation {
            owner,
            spec,
            position,
        } => {
            let owner = x.resolver().element(owner)?;
            add_operation(x, &owner, spec, *position)
        }
        Command::UpdateOperation { operation, patch } => update_operation(x, operation, patch),
        Command::AddParameter {
            operation,
            spec,
            position,
        } => {
            let operation = x.resolver().operation(operation)?;
            let at = position.unwrap_or(i64::MAX);
            add_parameter(x, &operation, spec, at)
        }
        Command::UpdateParameter { parameter, patch } => update_parameter(x, parameter, patch),
        Command::RemoveFeature { feature } => match x.resolver().item(feature)? {
            Item::Attribute(a) => Ok(x.w.delete_attribute(a.id)?),
            Item::Operation(o) => Ok(x.w.delete_operation(o.id)?),
            Item::Parameter(p) => Ok(x.w.delete_parameter(&p.guid)?),
            other => Err(AppError::invalid(format!(
                "{feature} is a {}, not an attribute, operation or parameter",
                other.kind_name()
            ))),
        },
        Command::ReorderFeature { feature, position } => match x.resolver().item(feature)? {
            Item::Attribute(mut a) => {
                a.position = *position;
                Ok(x.w.update_attribute(&a)?)
            }
            Item::Operation(mut o) => {
                o.position = *position;
                Ok(x.w.update_operation(&o)?)
            }
            Item::Parameter(mut p) => {
                p.position = *position;
                Ok(x.w.update_parameter(&p)?)
            }
            other => Err(AppError::invalid(format!(
                "{feature} is a {}, not a feature",
                other.kind_name()
            ))),
        },
        Command::MoveFeature { feature, owner } => {
            let target = x.resolver().element(owner)?;
            match x.resolver().item(feature)? {
                Item::Attribute(mut a) => {
                    a.owner = target.id;
                    a.position = i64::MAX;
                    Ok(x.w.update_attribute(&a)?)
                }
                Item::Operation(mut o) => {
                    o.owner = target.id;
                    o.position = i64::MAX;
                    Ok(x.w.update_operation(&o)?)
                }
                other => Err(AppError::invalid(format!(
                    "{feature} is a {}; only attributes and operations move between elements",
                    other.kind_name()
                ))),
            }
        }
        _ => Err(AppError::invalid("command routed to the wrong executor")),
    }
}

/// The type a new element is stored with. Enterprise Architect's activity
/// toolbox stores an object node as an `Object`, and it does not draw an
/// `ObjectNode` row that is not embedded in an Activity.
fn created_type(element_type: &ElementType) -> ElementType {
    if *element_type == ElementType::ObjectNode {
        ElementType::Object
    } else {
        element_type.clone()
    }
}

fn create_element(
    x: &mut Exec<'_>,
    owner: &Ref,
    spec: &ElementSpec,
    local: Option<&String>,
) -> AppResult<()> {
    if spec.element_type == ElementType::Package {
        return Err(AppError::invalid("use create_package to create a Package"));
    }
    let owner = x.resolver().owner(owner)?;
    let mut element = Element::new(
        created_type(&spec.element_type),
        spec.name.clone(),
        owner.package(),
    );
    match &owner {
        Owner::Element(parent) => {
            if !x
                .notation
                .metamodel()
                .can_nest(parent.element_type.as_str(), spec.element_type.as_str())
            {
                return Err(AppError::invalid(format!(
                    "a {} cannot be nested in a {} ({})",
                    spec.element_type, parent.element_type, parent.name
                )));
            }
            element.parent = Some(parent.id);
        }
        Owner::Package(_) => {
            if x.notation
                .metamodel()
                .needs_owner(spec.element_type.as_str())
            {
                return Err(AppError::invalid(format!(
                    "a {} must be owned by an element, not placed directly in a package",
                    spec.element_type
                )));
            }
        }
    }
    element.alias.clone_from(&spec.alias);
    element.notes.clone_from(&spec.notes);
    if let Some(status) = &spec.status {
        element.set_status(status);
    }
    set(&mut element.scope, spec.scope.as_ref());
    // Interfaces and deployment specifications are always abstract.
    element.is_abstract |= spec.is_abstract;
    element.author.clone_from(&x.options.author);
    if let Some(first) = spec.stereotypes.first() {
        Stereotype::new(first)
            .name()
            .clone_into(&mut element.stereotype);
    }
    if let Some(subtype) = spec.subtype {
        element.subtype = subtype;
    }
    if let Some(classifier) = &spec.classifier {
        let c = x.resolver().element(classifier)?;
        element.classifier = Some(c.id);
        element.classifier_guid = c.guid.to_string();
    }
    let id = x.w.insert_element(&element)?;
    if !spec.partitions.is_empty() {
        // Enterprise Architect gives a Loop or Conditional Node section 40 px
        // when it has no height (it writes `Size=40` when it saves one
        // without); a State region keeps `Size=0` and shares the State
        // evenly (docs/research/sequence-storage.md).
        let default_size = matches!(
            element.element_type.as_str(),
            "LoopNode" | "ConditionalNode"
        )
        .then_some(SECTION_SIZE);
        let parts: Vec<oa_repo::StoredPartition> = spec
            .partitions
            .iter()
            .map(|p| oa_repo::StoredPartition {
                name: p.name.clone(),
                #[expect(clippy::cast_precision_loss, reason = "pixel sizes are small")]
                size: p.size.filter(|s| *s > 0).map(|s| s as f64).or(default_size),
                ..oa_repo::StoredPartition::default()
            })
            .collect();
        x.w.set_partitions(id, &parts)?;
    }
    if let Some(t) = &spec.timeline {
        store_timeline(x, id, t)?;
    }
    // A type that comes with its stereotype (a `DataStore` is an Object
    // with `datastore`) lists it the way Enterprise Architect does.
    let list = if spec.stereotypes.is_empty() && !element.stereotype.is_empty() {
        vec![Stereotype::new(&element.stereotype)]
    } else {
        stereotypes(&spec.stereotypes)
    };
    if !list.is_empty() {
        x.w.set_stereotypes(StereotypeOwner::Element(id), &list)?;
    }
    x.created(local, "element", &element.guid, &element.name)?;
    let stored = x.model().element(id)?;
    for attribute in &spec.attributes {
        add_attribute(x, &stored, attribute, None)?;
    }
    for operation in &spec.operations {
        add_operation(x, &stored, operation, None)?;
    }
    for tag in &spec.tags {
        x.w.set_tagged_value(&TagOwner::Element(id), &tag.name, &tag.value)?;
    }
    Ok(())
}

fn update_element(x: &mut Exec<'_>, element: &Ref, patch: &ElementPatch) -> AppResult<()> {
    let mut e = x.resolver().element(element)?;
    set(&mut e.name, patch.name.as_ref());
    set(&mut e.alias, patch.alias.as_ref());
    set(&mut e.notes, patch.notes.as_ref());
    if let Some(status) = &patch.status {
        e.set_status(status);
    }
    set(&mut e.version, patch.version.as_ref());
    set(&mut e.phase, patch.phase.as_ref());
    set(&mut e.author, patch.author.as_ref());
    set(&mut e.scope, patch.scope.as_ref());
    set(&mut e.keywords, patch.keywords.as_ref());
    set(&mut e.multiplicity, patch.multiplicity.as_ref());
    set(&mut e.complexity, patch.complexity.as_ref());
    set(&mut e.is_abstract, patch.is_abstract.as_ref());
    set(&mut e.is_leaf, patch.is_leaf.as_ref());
    set(&mut e.is_root, patch.is_root.as_ref());
    set(&mut e.is_active, patch.is_active.as_ref());
    set(&mut e.is_spec, patch.is_spec.as_ref());
    if let Some(classifier) = &patch.classifier {
        if matches!(classifier, Ref::Path(p) if p.is_empty()) {
            e.classifier = None;
            e.classifier_guid.clear();
        } else {
            let c = x.resolver().element(classifier)?;
            e.classifier = Some(c.id);
        }
    }
    if e.twin_package().is_some() && e.name.trim().is_empty() {
        return Err(AppError::invalid("a package needs a non-empty name"));
    }
    Ok(x.w.update_element(&e)?)
}

fn move_element(x: &mut Exec<'_>, element: &Ref, owner: &Ref) -> AppResult<()> {
    let mut e = x.resolver().element(element)?;
    if let Some(package) = e.twin_package() {
        let target = x.resolver().package(owner)?;
        return run(
            x,
            &Command::MovePackage {
                package: Ref::Guid(x.model().package(package)?.guid),
                parent: Ref::Guid(target.guid),
            },
        );
    }
    match x.resolver().owner(owner)? {
        Owner::Package(p) => {
            if x.notation.metamodel().needs_owner(e.element_type.as_str()) {
                return Err(AppError::invalid(format!(
                    "a {} must stay owned by an element",
                    e.element_type
                )));
            }
            e.package = p.id;
            e.parent = None;
        }
        Owner::Element(parent) => {
            if x.element_is_within(parent.id, e.id)? {
                return Err(AppError::invalid(format!(
                    "cannot nest {} inside itself or one of its nested elements",
                    e.name
                )));
            }
            if !x
                .notation
                .metamodel()
                .can_nest(parent.element_type.as_str(), e.element_type.as_str())
            {
                return Err(AppError::invalid(format!(
                    "a {} cannot be nested in a {}",
                    e.element_type, parent.element_type
                )));
            }
            e.package = parent.package;
            e.parent = Some(parent.id);
        }
    }
    e.position = None;
    let siblings = match e.parent {
        Some(parent) => x.model().child_elements(parent)?,
        None => x.model().package_elements(e.package)?,
    };
    e.position = Some(oa_model::next_position(
        siblings
            .iter()
            .filter(|s| s.id != e.id)
            .filter_map(|s| s.position),
    ));
    Ok(x.w.update_element(&e)?)
}

fn reorder_element(x: &mut Exec<'_>, element: &Ref, position: i64) -> AppResult<()> {
    let e = x.resolver().element(element)?;
    let mut siblings = match e.parent {
        Some(parent) => x.model().child_elements(parent)?,
        None => x.model().package_elements(e.package)?,
    };
    siblings.retain(|s| s.id != e.id);
    let at = usize::try_from(position.max(0))
        .unwrap_or(usize::MAX)
        .min(siblings.len());
    siblings.insert(at, e);
    for (index, mut sibling) in siblings.into_iter().enumerate() {
        let wanted = Some(i64::try_from(index).unwrap_or(i64::MAX));
        if sibling.position != wanted {
            sibling.position = wanted;
            x.w.update_element(&sibling)?;
        }
    }
    Ok(())
}

fn add_attribute(
    x: &mut Exec<'_>,
    owner: &Element,
    spec: &AttributeSpec,
    position: Option<i64>,
) -> AppResult<()> {
    require_name(&spec.name, "attribute")?;
    let mut a = Attribute::new(owner.id, spec.name.clone());
    // An untyped attribute of an Enumeration is one of its literals, as
    // EA's enumeration literal dialog creates them (name only, stereotype
    // `enum`, `IsLiteral=1`); a typed one stays an attribute.
    let is_literal = spec.is_literal
        || (owner.element_type == ElementType::Enumeration
            && spec.type_name.is_empty()
            && spec.classifier.is_none()
            && spec.default.is_empty());
    a.type_name = if spec.type_name.is_empty() && !is_literal {
        // FR-UML-289: new attributes default to `int`.
        "int".to_owned()
    } else {
        spec.type_name.clone()
    };
    if let Some(classifier) = &spec.classifier {
        let c = x.resolver().element(classifier)?;
        a.classifier = Some(c.id);
        if a.type_name == "int" && spec.type_name.is_empty() {
            a.type_name.clone_from(&c.name);
        }
    }
    set(&mut a.scope, spec.scope.as_ref());
    if owner.element_type == ElementType::Interface {
        // FR-ELM-211: interface attributes are public.
        "Public".clone_into(&mut a.scope);
    }
    if let Some(first) = spec.stereotypes.first() {
        Stereotype::new(first).name().clone_into(&mut a.stereotype);
    }
    a.default.clone_from(&spec.default);
    a.is_static = spec.is_static;
    if is_literal {
        a.set_literal(true);
        "enum".clone_into(&mut a.stereotype);
        if spec.scope.is_none() {
            // Enterprise Architect makes enumeration literals public.
            "Public".clone_into(&mut a.scope);
        }
    }
    if let Some(m) = &spec.multiplicity {
        (a.lower_bound, a.upper_bound) = bounds(m);
    }
    a.notes.clone_from(&spec.notes);
    a.position = position.unwrap_or(i64::MAX);
    let id = x.w.insert_attribute(&a)?;
    if !spec.stereotypes.is_empty() {
        x.w.set_stereotypes(
            StereotypeOwner::Attribute(id),
            &stereotypes(&spec.stereotypes),
        )?;
    } else if is_literal {
        // A literal lists its `enum` stereotype the way Enterprise
        // Architect does.
        x.w.set_stereotypes(StereotypeOwner::Attribute(id), &[Stereotype::new("enum")])?;
    }
    x.created(spec.local.as_ref(), "attribute", &a.guid, &a.name)
}

fn update_attribute(x: &mut Exec<'_>, attribute: &Ref, patch: &AttributePatch) -> AppResult<()> {
    let mut a = x.resolver().attribute(attribute)?;
    if let Some(name) = &patch.name {
        require_name(name, "attribute")?;
    }
    set(&mut a.name, patch.name.as_ref());
    set(&mut a.type_name, patch.type_name.as_ref());
    set(&mut a.scope, patch.scope.as_ref());
    set(&mut a.default, patch.default.as_ref());
    set(&mut a.is_static, patch.is_static.as_ref());
    set(&mut a.is_const, patch.is_const.as_ref());
    set(&mut a.is_derived, patch.is_derived.as_ref());
    set(&mut a.containment, patch.containment.as_ref());
    set(&mut a.notes, patch.notes.as_ref());
    if let Some(literal) = patch.is_literal {
        a.set_literal(literal);
    }
    if let Some(m) = &patch.multiplicity {
        (a.lower_bound, a.upper_bound) = bounds(m);
    }
    Ok(x.w.update_attribute(&a)?)
}

fn add_operation(
    x: &mut Exec<'_>,
    owner: &Element,
    spec: &OperationSpec,
    position: Option<i64>,
) -> AppResult<()> {
    require_name(&spec.name, "operation")?;
    let mut o = Operation::new(owner.id, spec.name.clone());
    set(&mut o.return_type, spec.return_type.as_ref());
    set(&mut o.scope, spec.scope.as_ref());
    o.is_static = spec.is_static;
    o.is_abstract = spec.is_abstract;
    o.notes.clone_from(&spec.notes);
    if let Some(first) = spec.stereotypes.first() {
        Stereotype::new(first).name().clone_into(&mut o.stereotype);
    }
    o.position = position.unwrap_or(i64::MAX);
    let id = x.w.insert_operation(&o)?;
    if !spec.stereotypes.is_empty() {
        x.w.set_stereotypes(
            StereotypeOwner::Operation(id),
            &stereotypes(&spec.stereotypes),
        )?;
    }
    x.created(spec.local.as_ref(), "operation", &o.guid, &o.name)?;
    let stored = x.model().operation(id)?;
    for parameter in &spec.parameters {
        add_parameter(x, &stored, parameter, i64::MAX)?;
    }
    Ok(())
}

fn update_operation(x: &mut Exec<'_>, operation: &Ref, patch: &OperationPatch) -> AppResult<()> {
    let mut o = x.resolver().operation(operation)?;
    if let Some(name) = &patch.name {
        require_name(name, "operation")?;
    }
    set(&mut o.name, patch.name.as_ref());
    set(&mut o.return_type, patch.return_type.as_ref());
    set(&mut o.scope, patch.scope.as_ref());
    set(&mut o.concurrency, patch.concurrency.as_ref());
    set(&mut o.is_static, patch.is_static.as_ref());
    set(&mut o.is_abstract, patch.is_abstract.as_ref());
    set(&mut o.is_query, patch.is_query.as_ref());
    set(&mut o.notes, patch.notes.as_ref());
    Ok(x.w.update_operation(&o)?)
}

fn add_parameter(
    x: &mut Exec<'_>,
    operation: &Operation,
    spec: &ParameterSpec,
    position: i64,
) -> AppResult<()> {
    require_name(&spec.name, "parameter")?;
    let mut p = Parameter::new(operation.id, spec.name.clone(), spec.type_name.clone());
    if let Some(kind) = &spec.kind {
        p.kind = ParameterKind::parse(kind);
    }
    p.default.clone_from(&spec.default);
    p.notes.clone_from(&spec.notes);
    p.position = position;
    Ok(x.w.insert_parameter(&p)?)
}

fn update_parameter(x: &mut Exec<'_>, parameter: &Ref, patch: &ParameterPatch) -> AppResult<()> {
    let mut p = x.resolver().parameter(parameter)?;
    if let Some(name) = &patch.name {
        require_name(name, "parameter")?;
    }
    set(&mut p.name, patch.name.as_ref());
    set(&mut p.type_name, patch.type_name.as_ref());
    if let Some(kind) = &patch.kind {
        p.kind = ParameterKind::parse(kind);
    }
    set(&mut p.default, patch.default.as_ref());
    set(&mut p.notes, patch.notes.as_ref());
    Ok(x.w.update_parameter(&p)?)
}

/// Stores the states and transitions of a State or Value Lifeline as
/// Enterprise Architect does (see `oa_repo::StoredTimeline`).
fn store_timeline(
    x: &mut Exec<'_>,
    id: oa_model::ElementId,
    t: &crate::command::TimelineSpec,
) -> AppResult<()> {
    x.w.set_timeline(
        id,
        &oa_repo::StoredTimeline {
            states: t.states.clone(),
            transitions: t
                .transitions
                .iter()
                .map(|tr| oa_repo::StoredTransition {
                    time: tr.time,
                    state: tr.state.clone(),
                    event: tr.event.clone(),
                    time_constraint: tr.time_constraint.clone(),
                    duration_constraint: tr.duration_constraint.clone(),
                })
                .collect(),
        },
    )?;
    Ok(())
}
