//! Connectors, tagged values, stereotypes and constraints.

use oa_model::codec::Stereotype;
use oa_model::{
    Aggregation, Connector, ConnectorEnd, ConnectorType, Constraint, ConstraintOwner, Element,
    StereotypeOwner, TagOwner,
};

use super::{Exec, sync_links};
use crate::command::{Command, ConnectorPatch, End, EndSpec};
use crate::error::{AppError, AppResult};
use crate::refs::{Item, Ref};

fn apply_end(end: &mut ConnectorEnd, spec: &EndSpec) {
    if let Some(role) = &spec.role {
        end.role.clone_from(role);
    }
    if let Some(m) = &spec.multiplicity {
        end.multiplicity.clone_from(m);
    }
    if let Some(a) = spec.aggregation {
        end.aggregation = a;
    }
    if let Some(n) = spec.navigability {
        end.set_navigability(n);
    }
    if let Some(access) = &spec.access {
        end.access.clone_from(access);
    }
    if let Some(owned) = spec.owned {
        end.set_owned(owned);
    }
    if let Some(ordered) = spec.ordered {
        end.is_ordered = ordered;
    }
    if let Some(notes) = &spec.notes {
        end.role_notes.clone_from(notes);
    }
}

/// Checks a connection: always the self, leaf and root rules for
/// Generalization (FR-UML-360), the legality table under strict syntax
/// (FR-UML-356).
pub(crate) fn check(
    notation: &oa_notation::NotationRegistry,
    strict_syntax: bool,
    connector_type: &ConnectorType,
    stereotype: &str,
    source: &Element,
    target: &Element,
) -> AppResult<()> {
    if *connector_type == ConnectorType::Generalization {
        if source.id == target.id {
            return Err(AppError::invalid(format!(
                "{} cannot generalize itself (FR-UML-360)",
                source.name
            )));
        }
        if target.is_leaf {
            return Err(AppError::invalid(format!(
                "{} is a leaf and cannot be specialized (FR-UML-360)",
                target.name
            )));
        }
        if source.is_root {
            return Err(AppError::invalid(format!(
                "{} is a root and cannot have a general element (FR-UML-360)",
                source.name
            )));
        }
    }
    if strict_syntax {
        notation
            .metamodel()
            .check_connection(
                connector_type.as_str(),
                stereotype,
                source.element_type.as_str(),
                target.element_type.as_str(),
            )
            .map_err(AppError::Invalid)?;
    }
    Ok(())
}

fn tag_owner(x: &Exec<'_>, owner: &Ref, end: Option<End>) -> AppResult<TagOwner> {
    let item = x.resolver().item(owner)?;
    Ok(match (item, end) {
        (Item::Connector(c), None) => TagOwner::Connector(c.id),
        (Item::Connector(c), Some(End::Source)) => TagOwner::ConnectorSource(c.id),
        (Item::Connector(c), Some(End::Target)) => TagOwner::ConnectorTarget(c.id),
        (_, Some(_)) => {
            return Err(AppError::invalid(format!(
                "{owner} is not a connector, so it has no ends"
            )));
        }
        (Item::Element(e), None) => TagOwner::Element(e.id),
        (Item::Package(p), None) => match p.element {
            Some(twin) => TagOwner::Element(twin),
            None => {
                return Err(AppError::invalid(format!(
                    "model root {} has no element to carry tagged values",
                    p.name
                )));
            }
        },
        (Item::Attribute(a), None) => TagOwner::Attribute(a.id),
        (Item::Operation(o), None) => TagOwner::Operation(o.id),
        (Item::Parameter(p), None) => TagOwner::Parameter(p.guid),
        (Item::Diagram(_), None) => {
            return Err(AppError::invalid(
                "tagged values on diagrams are not supported yet: their storage was not observed in baseline files",
            ));
        }
    })
}

fn stereotype_owner(x: &Exec<'_>, owner: &Ref, end: Option<End>) -> AppResult<StereotypeOwner> {
    let item = x.resolver().item(owner)?;
    Ok(match (item, end) {
        (Item::Connector(c), None) => StereotypeOwner::Connector(c.id),
        (Item::Connector(c), Some(End::Source)) => StereotypeOwner::ConnectorSource(c.id),
        (Item::Connector(c), Some(End::Target)) => StereotypeOwner::ConnectorTarget(c.id),
        (_, Some(_)) => {
            return Err(AppError::invalid(format!(
                "{owner} is not a connector, so it has no ends"
            )));
        }
        (Item::Element(e), None) => StereotypeOwner::Element(e.id),
        (Item::Package(p), None) => StereotypeOwner::Package(p.id),
        (Item::Attribute(a), None) => StereotypeOwner::Attribute(a.id),
        (Item::Operation(o), None) => StereotypeOwner::Operation(o.id),
        (Item::Diagram(d), None) => StereotypeOwner::Diagram(d.id),
        (Item::Parameter(_), None) => {
            return Err(AppError::invalid("parameters carry no stereotype list"));
        }
    })
}

fn constraint_owner(x: &Exec<'_>, owner: &Ref, kind: &str) -> AppResult<ConstraintOwner> {
    Ok(match x.resolver().item(owner)? {
        Item::Element(e) => ConstraintOwner::Element(e.id),
        Item::Package(p) => match p.element {
            Some(twin) => ConstraintOwner::Element(twin),
            None => return Err(AppError::invalid("model roots carry no constraints")),
        },
        Item::Attribute(a) => ConstraintOwner::Attribute(a.id),
        Item::Operation(o) => match kind {
            "Pre-condition" | "Precondition" | "pre" => ConstraintOwner::OperationPre(o.id),
            "Post-condition" | "Postcondition" | "post" => ConstraintOwner::OperationPost(o.id),
            other => {
                return Err(AppError::invalid(format!(
                    "operation constraints have type Pre-condition or Post-condition, not `{other}`"
                )));
            }
        },
        Item::Connector(c) => ConstraintOwner::Connector(c.id),
        other => {
            return Err(AppError::invalid(format!(
                "a {} carries no constraints",
                other.kind_name()
            )));
        }
    })
}

fn update_connector(x: &mut Exec<'_>, mut c: Connector) -> AppResult<()> {
    c.refresh_labels();
    if c.connector_type == ConnectorType::Sequence
        && let Some(d) = c.diagram
        && x.model().diagram(d)?.diagram_type.as_str() == "Sequence"
    {
        super::sequence::set_label_geometry(x, &mut c);
    }
    Ok(x.w.update_connector(&c)?)
}

#[expect(clippy::too_many_lines, reason = "one match arm per command")]
pub(super) fn run(x: &mut Exec<'_>, command: &Command) -> AppResult<()> {
    match command {
        Command::CreateConnector {
            connector_type,
            source,
            target,
            name,
            stereotypes,
            direction,
            source_end,
            target_end,
            guard,
            notes,
            local,
        } if super::sequence::is_message_type(connector_type) => {
            // Messages are bound to their diagram the way EA stores them,
            // whichever command created them.
            let _ = (direction, source_end, target_end, guard);
            super::sequence::create_message(
                x,
                connector_type,
                source,
                target,
                name,
                stereotypes,
                notes,
                &crate::command::MessageSpec::default(),
                local.as_ref(),
            )
        }
        Command::CreateConnector {
            connector_type,
            source,
            target,
            name,
            stereotypes,
            direction,
            source_end,
            target_end,
            guard,
            notes,
            local,
        } => {
            let s = x.resolver().element(source)?;
            let t = x.resolver().element(target)?;
            let first = stereotypes
                .first()
                .map_or_else(String::new, |n| Stereotype::new(n).name().to_owned());
            check(
                x.notation,
                x.options.strict_syntax,
                connector_type,
                &first,
                &s,
                &t,
            )?;
            let mut c = Connector::new(connector_type.clone(), s.id, t.id);
            c.name.clone_from(name);
            c.notes.clone_from(notes);
            if *connector_type == ConnectorType::UseCase {
                // Enterprise Architect names the kind of a use case
                // relationship in `SubType` too.
                let kind = match first.as_str() {
                    "include" => "Includes",
                    "extend" => "Extends",
                    _ => "",
                };
                kind.clone_into(&mut c.subtype);
            }
            c.stereotype = first;
            if let Some(d) = direction {
                c.direction = d.clone();
            }
            if *connector_type == ConnectorType::Aggregation {
                // FR-UML-309: aggregation defaults to shared.
                c.set_aggregation(Aggregation::Shared);
            }
            apply_end(&mut c.source, source_end);
            apply_end(&mut c.target, target_end);
            if direction.is_none() {
                c.sync_direction();
            }
            if let Some(kind) = target_end.aggregation
                && *connector_type == ConnectorType::Aggregation
            {
                c.set_aggregation(kind);
            }
            if !guard.is_empty() {
                c.pdata[1].clone_from(guard);
            }
            c.refresh_labels();
            let id = x.w.insert_connector(&c)?;
            if !stereotypes.is_empty() {
                let list: Vec<Stereotype> =
                    stereotypes.iter().map(|n| Stereotype::new(n)).collect();
                x.w.set_stereotypes(StereotypeOwner::Connector(id), &list)?;
            }
            sync_links(x, id)?;
            x.created(local.as_ref(), "connector", &c.guid, &c.name)
        }
        Command::UpdateConnector { connector, patch } => {
            let mut c = x.resolver().connector(connector)?;
            let ConnectorPatch {
                name,
                notes,
                direction,
                guard,
                source,
                target,
            } = patch;
            if let Some(v) = name {
                c.name.clone_from(v);
            }
            if let Some(v) = notes {
                c.notes.clone_from(v);
            }
            if let Some(v) = direction {
                c.direction = v.clone();
            }
            if let Some(v) = guard {
                c.pdata[1].clone_from(v);
            }
            if let Some(end) = source {
                apply_end(&mut c.source, end);
            }
            if let Some(end) = target {
                apply_end(&mut c.target, end);
                if let Some(kind) = end.aggregation
                    && c.connector_type == ConnectorType::Aggregation
                {
                    c.set_aggregation(kind);
                }
            }
            let navigability_changed = [source, target]
                .iter()
                .any(|end| end.as_ref().is_some_and(|e| e.navigability.is_some()));
            if direction.is_none() && navigability_changed {
                c.sync_direction();
            }
            update_connector(x, c)
        }
        Command::ReverseConnector { connector } => {
            let mut c = x.resolver().connector(connector)?;
            let source = x.model().element(c.source.element)?;
            let target = x.model().element(c.target.element)?;
            check(
                x.notation,
                x.options.strict_syntax,
                &c.connector_type,
                &c.stereotype,
                &target,
                &source,
            )?;
            c.reverse();
            let id = c.id;
            update_connector(x, c)?;
            sync_links(x, id)
        }
        Command::ChangeConnectorType {
            connector,
            connector_type,
        } => {
            let mut c = x.resolver().connector(connector)?;
            let source = x.model().element(c.source.element)?;
            let target = x.model().element(c.target.element)?;
            check(
                x.notation,
                x.options.strict_syntax,
                connector_type,
                &c.stereotype,
                &source,
                &target,
            )?;
            c.connector_type = connector_type.clone();
            update_connector(x, c)
        }
        Command::SetConnectorEnds {
            connector,
            source,
            target,
        } => {
            let mut c = x.resolver().connector(connector)?;
            if let Some(r) = source {
                c.source.element = x.resolver().element(r)?.id;
            }
            if let Some(r) = target {
                c.target.element = x.resolver().element(r)?.id;
            }
            let s = x.model().element(c.source.element)?;
            let t = x.model().element(c.target.element)?;
            check(
                x.notation,
                x.options.strict_syntax,
                &c.connector_type,
                &c.stereotype,
                &s,
                &t,
            )?;
            let id = c.id;
            update_connector(x, c)?;
            sync_links(x, id)
        }
        Command::DeleteConnector { connector } => {
            let c = x.resolver().connector(connector)?;
            super::sequence::delete_connector(x, &c)
        }
        Command::SetTaggedValue {
            owner,
            end,
            name,
            value,
        } => {
            if name.trim().is_empty() {
                return Err(AppError::invalid("a tagged value needs a name"));
            }
            let owner = tag_owner(x, owner, *end)?;
            Ok(x.w.set_tagged_value(&owner, name, value)?)
        }
        Command::RemoveTaggedValue { owner, end, name } => {
            let owner = tag_owner(x, owner, *end)?;
            if x.w.remove_tagged_value(&owner, name)? {
                Ok(())
            } else {
                Err(AppError::NotFound(format!("tagged value {name}")))
            }
        }
        Command::SetStereotypes {
            owner,
            end,
            stereotypes,
        } => {
            let owner = stereotype_owner(x, owner, *end)?;
            let list: Vec<Stereotype> = stereotypes.iter().map(|n| Stereotype::new(n)).collect();
            Ok(x.w.set_stereotypes(owner, &list)?)
        }
        Command::ApplyStereotype {
            owner,
            end,
            stereotype,
        } => {
            let owner = stereotype_owner(x, owner, *end)?;
            let mut list = x.model().stereotypes(owner)?;
            let new = Stereotype::new(stereotype);
            if !list.iter().any(|s| s.name() == new.name()) {
                list.push(new);
                x.w.set_stereotypes(owner, &list)?;
            }
            Ok(())
        }
        Command::RemoveStereotype {
            owner,
            end,
            stereotype,
        } => {
            let owner = stereotype_owner(x, owner, *end)?;
            let mut list = x.model().stereotypes(owner)?;
            let before = list.len();
            list.retain(|s| s.name() != stereotype && s.display_name() != stereotype);
            if list.len() == before {
                return Err(AppError::NotFound(format!("stereotype {stereotype}")));
            }
            Ok(x.w.set_stereotypes(owner, &list)?)
        }
        Command::PutConstraint {
            owner,
            name,
            kind,
            notes,
        } => {
            if name.trim().is_empty() {
                return Err(AppError::invalid("a constraint needs text"));
            }
            let owner = constraint_owner(x, owner, kind)?;
            Ok(x.w.put_constraint(&Constraint {
                owner,
                name: name.clone(),
                kind: kind.clone(),
                notes: notes.clone(),
                status: String::new(),
                weight: None,
            })?)
        }
        Command::RemoveConstraint { owner, name, kind } => {
            let owner = constraint_owner(x, owner, kind)?;
            if x.w.remove_constraint(owner, name)? {
                Ok(())
            } else {
                Err(AppError::NotFound(format!("constraint {name}")))
            }
        }
        _ => Err(AppError::invalid("command routed to the wrong executor")),
    }
}
