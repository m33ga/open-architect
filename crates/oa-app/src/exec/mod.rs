//! Command execution inside one repository transaction.
//!
//! Each command resolves its references, validates against the notation
//! and the ownership rules, then writes through [`ModelWrite`]. Errors abort
//! the whole batch; the repository transaction then writes nothing.

mod arrange;
mod containers;
mod diagrams;
mod labels;
mod layout;
mod paste;
mod relations;
mod sequence;
mod structure;
mod timing;

use std::collections::HashMap;

use serde::Serialize;

use oa_model::{Element, ElementId, Guid, PackageId};
use oa_repo::{ModelRead, ModelWrite};

use crate::command::Command;
use crate::error::{AppError, AppResult};
use crate::refs::Resolver;
use crate::session::SessionOptions;
use oa_notation::NotationRegistry;
use oa_render::Renderer;

/// An item created by a command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreatedItem {
    /// The local alias given in the command, if any.
    pub alias: Option<String>,
    /// Item kind (`package`, `element`, `attribute`, ...).
    pub kind: String,
    /// GUID of the new item.
    pub guid: Guid,
    /// Name of the new item.
    pub name: String,
}

/// Execution context of one batch.
pub(crate) struct Exec<'a> {
    pub(crate) w: &'a mut dyn ModelWrite,
    pub(crate) notation: &'a NotationRegistry,
    pub(crate) options: &'a SessionOptions,
    /// Measures element content when present (FR-MCP-062).
    pub(crate) renderer: Option<&'a Renderer>,
    pub(crate) aliases: &'a mut HashMap<String, Guid>,
    pub(crate) created: &'a mut Vec<CreatedItem>,
}

impl Exec<'_> {
    /// A resolver over the current state of the transaction.
    pub(crate) fn resolver(&self) -> Resolver<'_> {
        let model: &dyn ModelRead = &*self.w;
        Resolver::new(model, Some(self.aliases))
    }

    pub(crate) fn model(&self) -> &dyn ModelRead {
        &*self.w
    }

    /// Records a created item and its alias.
    pub(crate) fn created(
        &mut self,
        local: Option<&String>,
        kind: &str,
        guid: &Guid,
        name: &str,
    ) -> AppResult<()> {
        if let Some(alias) = local {
            if self.aliases.contains_key(alias) {
                return Err(AppError::invalid(format!(
                    "alias ${alias} is already used in this batch"
                )));
            }
            self.aliases.insert(alias.clone(), guid.clone());
        }
        self.created.push(CreatedItem {
            alias: local.cloned(),
            kind: kind.to_owned(),
            guid: guid.clone(),
            name: name.to_owned(),
        });
        Ok(())
    }

    /// `true` when `candidate` is `package` or lies below it.
    pub(crate) fn package_is_within(
        &self,
        candidate: PackageId,
        package: PackageId,
    ) -> AppResult<bool> {
        let mut at = Some(candidate);
        let mut guard = 0;
        while let Some(id) = at {
            if id == package {
                return Ok(true);
            }
            at = self.model().package(id)?.parent;
            guard += 1;
            if guard > 100_000 {
                return Err(AppError::invalid("package tree contains a cycle"));
            }
        }
        Ok(false)
    }

    /// `true` when `candidate` is `element` or nested below it.
    pub(crate) fn element_is_within(
        &self,
        candidate: ElementId,
        element: ElementId,
    ) -> AppResult<bool> {
        let mut at = Some(candidate);
        let mut guard = 0;
        while let Some(id) = at {
            if id == element {
                return Ok(true);
            }
            at = self.model().element(id)?.parent;
            guard += 1;
            if guard > 100_000 {
                return Err(AppError::invalid("element nesting contains a cycle"));
            }
        }
        Ok(false)
    }

    /// Rejects a package twin where an ordinary element is required.
    pub(crate) fn not_twin(element: &Element, what: &str) -> AppResult<()> {
        if element.twin_package().is_some() {
            return Err(AppError::invalid(format!(
                "{} is a package; use the package commands to {what}",
                element.name
            )));
        }
        Ok(())
    }

    /// Runs one command.
    #[expect(clippy::too_many_lines, reason = "one arm per command group")]
    pub(crate) fn run(&mut self, command: &Command) -> AppResult<()> {
        use Command as C;
        match command {
            C::CreateRoot { .. }
            | C::CreatePackage { .. }
            | C::UpdatePackage { .. }
            | C::MovePackage { .. }
            | C::DeletePackage { .. }
            | C::CreateElement { .. }
            | C::UpdateElement { .. }
            | C::MoveElement { .. }
            | C::ReorderElement { .. }
            | C::DeleteElement { .. }
            | C::ChangeElementType { .. }
            | C::AddAttribute { .. }
            | C::UpdateAttribute { .. }
            | C::AddOperation { .. }
            | C::UpdateOperation { .. }
            | C::AddParameter { .. }
            | C::UpdateParameter { .. }
            | C::RemoveFeature { .. }
            | C::ReorderFeature { .. }
            | C::MoveFeature { .. } => structure::run(self, command),
            C::CreateMessage {
                connector_type,
                source,
                target,
                name,
                stereotypes,
                notes,
                spec,
                local,
            } => sequence::create_message(
                self,
                connector_type,
                source,
                target,
                name,
                stereotypes,
                notes,
                spec,
                local.as_ref(),
            ),
            C::MoveMessage {
                connector,
                y,
                reorder,
                before,
                after,
            } => sequence::move_message(
                self,
                connector,
                *y,
                *reorder,
                before.as_ref(),
                after.as_ref(),
            ),
            C::CreateConnector { .. }
            | C::UpdateConnector { .. }
            | C::ReverseConnector { .. }
            | C::ChangeConnectorType { .. }
            | C::SetConnectorEnds { .. }
            | C::DeleteConnector { .. }
            | C::SetTaggedValue { .. }
            | C::RemoveTaggedValue { .. }
            | C::SetStereotypes { .. }
            | C::ApplyStereotype { .. }
            | C::RemoveStereotype { .. }
            | C::PutConstraint { .. }
            | C::RemoveConstraint { .. } => relations::run(self, command),
            C::CreateDiagram { .. }
            | C::UpdateDiagram { .. }
            | C::MoveDiagram { .. }
            | C::DeleteDiagram { .. }
            | C::AddToDiagram { .. }
            | C::MoveDiagramObject { .. }
            | C::RemoveFromDiagram { .. }
            | C::SetDiagramLink { .. }
            | C::SetAppearance { .. }
            | C::CopyDiagram { .. } => diagrams::run(self, command),
            C::LayoutDiagram {
                diagram,
                elements,
                options,
            } => layout::run(self, diagram, elements, options),
            C::SetZOrder { .. }
            | C::ArrangeObjects { .. }
            | C::SetDiagramOptions { .. }
            | C::SetLinkAppearance { .. }
            | C::ReorderPackage { .. } => arrange::run(self, command),
            C::SpaceEvenly {
                diagram,
                elements,
                horizontal,
            } => arrange::space_evenly(self, diagram, elements, *horizontal),
            C::Autosize { diagram, elements } => arrange::autosize(self, diagram, elements),
            C::SetLinkLabel {
                diagram,
                connector,
                slot,
                moved_by,
                reset,
                hidden,
            } => labels::run(self, diagram, connector, *slot, *moved_by, *reset, *hidden),
            C::DuplicateElement {
                element,
                owner,
                local,
            } => paste::duplicate(self, element, owner, local.as_ref()),
            C::PasteElements {
                diagram,
                source,
                elements,
                as_new,
                include_connectors,
            } => paste::run(
                self,
                diagram,
                source.as_ref(),
                elements,
                *as_new,
                *include_connectors,
            ),
        }
    }
}

pub(crate) use diagrams::{stored_line_style, sync_links};
pub(crate) use relations::check as check_connection;
pub(crate) use sequence::{drawn_ys, message_kind, top_margin};
