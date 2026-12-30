//! Mapping between domain types and table rows (research Appendix A).
//!
//! Each `*_from_row` reads a full `SELECT *` row; each `*_columns` lists the
//! columns the domain type owns, with the value to store, excluding the
//! autoincrement key. Columns not listed are never written by Open
//! Architect, so their stored values survive every edit (FR-REPO-144).

use rusqlite::Row;
use rusqlite::types::Value;

use oa_model::codec::{
    Colorref, DiagramRect, KvList, LinkGeometry, LinkPath, LinkStyle, ObjectStyle,
};
use oa_model::{
    Aggregation, Attribute, AttributeId, CachedLabels, Connector, ConnectorEnd, ConnectorId,
    ConnectorType, DATASTORE_STEREOTYPE, Diagram, DiagramId, DiagramLink, DiagramLinkId,
    DiagramObject, DiagramObjectId, DiagramType, Direction, Element, ElementId, ElementType,
    Operation, OperationId, Package, PackageId, Parameter, ParameterKind,
};

use crate::sql::{Column, bi, bt, flag, guid, i, int, oi, opt_id, opt_int, t, text};

type R<T> = rusqlite::Result<T>;

/// A text column holding an object id (`'0'` for none).
fn text_id(row: &Row<'_>, column: &str) -> R<Option<ElementId>> {
    Ok(text(row, column)?
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|v| *v != 0)
        .map(ElementId))
}

fn text_id_value(id: Option<ElementId>) -> Value {
    Value::Text(id.map_or(0, |e| e.0).to_string())
}

pub(crate) fn package_from_row(row: &Row<'_>) -> R<Package> {
    Ok(Package {
        id: PackageId(int(row, "Package_ID")?),
        guid: guid(row, "ea_guid")?,
        name: text(row, "Name")?,
        parent: opt_id(row, "Parent_ID")?.map(PackageId),
        notes: text(row, "Notes")?,
        version: text(row, "Version")?,
        position: opt_int(row, "TPos")?,
        flags: KvList::parse(&text(row, "PackageFlags")?),
        created: text(row, "CreatedDate")?,
        modified: text(row, "ModifiedDate")?,
        namespace: text(row, "Namespace")?,
        code_path: text(row, "CodePath")?,
        xml_path: text(row, "XMLPath")?,
        is_controlled: flag(row, "IsControlled")?,
        protected: flag(row, "Protected")?,
        owner: text(row, "PkgOwner")?,
        uml_version: text(row, "UMLVersion")?,
        use_dtd: flag(row, "UseDTD")?,
        log_xml: flag(row, "LogXML")?,
        batch_save: opt_int(row, "BatchSave")?,
        batch_load: opt_int(row, "BatchLoad")?,
        last_load: text(row, "LastLoadDate")?,
        last_save: text(row, "LastSaveDate")?,
        element: None,
    })
}

pub(crate) fn package_columns(p: &Package) -> Vec<Column> {
    vec![
        ("ea_guid", Value::Text(p.guid.to_string())),
        ("Name", t(&p.name)),
        ("Parent_ID", i(p.parent.map_or(0, |id| id.0))),
        ("Notes", t(&p.notes)),
        ("Version", t(&p.version)),
        ("TPos", oi(p.position)),
        ("PackageFlags", t(&p.flags.to_string())),
        ("CreatedDate", t(&p.created)),
        ("ModifiedDate", t(&p.modified)),
        ("Namespace", t(&p.namespace)),
        ("CodePath", t(&p.code_path)),
        ("XMLPath", t(&p.xml_path)),
        ("IsControlled", bi(p.is_controlled)),
        ("Protected", bi(p.protected)),
        ("PkgOwner", t(&p.owner)),
        ("UMLVersion", t(&p.uml_version)),
        ("UseDTD", bi(p.use_dtd)),
        ("LogXML", bi(p.log_xml)),
        ("BatchSave", oi(p.batch_save)),
        ("BatchLoad", oi(p.batch_load)),
        ("LastLoadDate", t(&p.last_load)),
        ("LastSaveDate", t(&p.last_save)),
    ]
}

/// The model type of a stored element: an Object with the `datastore`
/// stereotype is a `DataStore` (Enterprise Architect stores datastores that
/// way; earlier Open Architect versions wrote `DataStore`).
pub(crate) fn stored_element_type(object_type: &str, stereotype: &str) -> ElementType {
    let element_type = ElementType::parse(object_type);
    if element_type == ElementType::Object && stereotype.eq_ignore_ascii_case(DATASTORE_STEREOTYPE)
    {
        return ElementType::DataStore;
    }
    element_type
}

/// The `Object_Type` an element is stored with (see
/// [`stored_element_type`]).
fn object_type(element_type: &ElementType) -> &str {
    match element_type {
        ElementType::DataStore => ElementType::Object.as_str(),
        other => other.as_str(),
    }
}

pub(crate) fn element_from_row(row: &Row<'_>) -> R<Element> {
    Ok(Element {
        id: ElementId(int(row, "Object_ID")?),
        guid: guid(row, "ea_guid")?,
        element_type: stored_element_type(&text(row, "Object_Type")?, &text(row, "Stereotype")?),
        subtype: int(row, "NType")?,
        name: text(row, "Name")?,
        alias: text(row, "Alias")?,
        notes: text(row, "Note")?,
        package: PackageId(int(row, "Package_ID")?),
        parent: opt_id(row, "ParentID")?.map(ElementId),
        stereotype: text(row, "Stereotype")?,
        author: text(row, "Author")?,
        version: text(row, "Version")?,
        phase: text(row, "Phase")?,
        status: text(row, "Status")?,
        complexity: text(row, "Complexity")?,
        scope: text(row, "Scope")?,
        visibility: text(row, "Visibility")?,
        persistence: text(row, "Persistence")?,
        concurrency: text(row, "Concurrency")?,
        multiplicity: text(row, "Multiplicity")?,
        cardinality: text(row, "Cardinality")?,
        is_abstract: flag(row, "Abstract")?,
        is_root: flag(row, "IsRoot")?,
        is_leaf: flag(row, "IsLeaf")?,
        is_spec: flag(row, "IsSpec")?,
        is_active: flag(row, "IsActive")?,
        classifier: opt_id(row, "Classifier")?.map(ElementId),
        classifier_guid: text(row, "Classifier_guid")?,
        position: opt_int(row, "TPos")?,
        language: text(row, "GenType")?,
        gen_file: text(row, "GenFile")?,
        gen_option: text(row, "GenOption")?,
        gen_links: text(row, "GenLinks")?,
        header1: text(row, "Header1")?,
        header2: text(row, "Header2")?,
        keywords: text(row, "PDATA5")?,
        pdata: [
            text(row, "PDATA1")?,
            text(row, "PDATA2")?,
            text(row, "PDATA3")?,
            text(row, "PDATA4")?,
        ],
        style: KvList::parse(&text(row, "Style")?),
        style_ex: KvList::parse(&text(row, "StyleEx")?),
        run_state: text(row, "RunState")?,
        fill_color: Colorref(int(row, "Backcolor")?),
        font_color: Colorref(int(row, "Fontcolor")?),
        border_color: Colorref(int(row, "Bordercolor")?),
        border_width: int(row, "BorderWidth")?,
        border_style: int(row, "BorderStyle")?,
        effort: int(row, "Effort")?,
        tagged: int(row, "Tagged")?,
        diagram: opt_id(row, "Diagram_ID")?.map(DiagramId),
        state_flags: text(row, "StateFlags")?,
        package_flags: text(row, "PackageFlags")?,
        action_flags: text(row, "ActionFlags")?,
        event_flags: text(row, "EventFlags")?,
        created: text(row, "CreatedDate")?,
        modified: text(row, "ModifiedDate")?,
    })
}

pub(crate) fn element_columns(e: &Element) -> Vec<Column> {
    vec![
        ("ea_guid", Value::Text(e.guid.to_string())),
        ("Object_Type", t(object_type(&e.element_type))),
        ("NType", i(e.subtype)),
        ("Name", t(&e.name)),
        ("Alias", t(&e.alias)),
        ("Note", t(&e.notes)),
        ("Package_ID", i(e.package.0)),
        ("ParentID", i(e.parent.map_or(0, |p| p.0))),
        ("Stereotype", t(&e.stereotype)),
        ("Author", t(&e.author)),
        ("Version", t(&e.version)),
        ("Phase", t(&e.phase)),
        ("Status", t(&e.status)),
        ("Complexity", t(&e.complexity)),
        ("Scope", t(&e.scope)),
        ("Visibility", t(&e.visibility)),
        ("Persistence", t(&e.persistence)),
        ("Concurrency", t(&e.concurrency)),
        ("Multiplicity", t(&e.multiplicity)),
        ("Cardinality", t(&e.cardinality)),
        ("Abstract", bt(e.is_abstract)),
        ("IsRoot", bi(e.is_root)),
        ("IsLeaf", bi(e.is_leaf)),
        ("IsSpec", bi(e.is_spec)),
        ("IsActive", bi(e.is_active)),
        ("Classifier", i(e.classifier.map_or(0, |c| c.0))),
        ("Classifier_guid", t(&e.classifier_guid)),
        ("TPos", oi(e.position)),
        ("GenType", t(&e.language)),
        ("GenFile", t(&e.gen_file)),
        ("GenOption", t(&e.gen_option)),
        ("GenLinks", t(&e.gen_links)),
        ("Header1", t(&e.header1)),
        ("Header2", t(&e.header2)),
        ("PDATA1", t(&e.pdata[0])),
        ("PDATA2", t(&e.pdata[1])),
        ("PDATA3", t(&e.pdata[2])),
        ("PDATA4", t(&e.pdata[3])),
        ("PDATA5", t(&e.keywords)),
        ("Style", t(&e.style.to_string())),
        ("StyleEx", t(&e.style_ex.to_string())),
        ("RunState", t(&e.run_state)),
        ("Backcolor", i(e.fill_color.0)),
        ("Fontcolor", i(e.font_color.0)),
        ("Bordercolor", i(e.border_color.0)),
        ("BorderWidth", i(e.border_width)),
        ("BorderStyle", i(e.border_style)),
        ("Effort", i(e.effort)),
        ("Tagged", i(e.tagged)),
        ("Diagram_ID", i(e.diagram.map_or(0, |d| d.0))),
        ("StateFlags", t(&e.state_flags)),
        ("PackageFlags", t(&e.package_flags)),
        ("ActionFlags", t(&e.action_flags)),
        ("EventFlags", t(&e.event_flags)),
        ("CreatedDate", t(&e.created)),
        ("ModifiedDate", t(&e.modified)),
    ]
}

pub(crate) fn attribute_from_row(row: &Row<'_>) -> R<Attribute> {
    Ok(Attribute {
        id: AttributeId(int(row, "ID")?),
        guid: guid(row, "ea_guid")?,
        owner: ElementId(int(row, "Object_ID")?),
        name: text(row, "Name")?,
        type_name: text(row, "Type")?,
        classifier: text_id(row, "Classifier")?,
        scope: text(row, "Scope")?,
        stereotype: text(row, "Stereotype")?,
        containment: text(row, "Containment")?,
        is_static: flag(row, "IsStatic")?,
        is_collection: flag(row, "IsCollection")?,
        is_ordered: flag(row, "IsOrdered")?,
        allow_duplicates: flag(row, "AllowDuplicates")?,
        is_const: flag(row, "Const")?,
        is_derived: flag(row, "Derived")?,
        lower_bound: text(row, "LowerBound")?,
        upper_bound: text(row, "UpperBound")?,
        container: text(row, "Container")?,
        default: text(row, "Default")?,
        notes: text(row, "Notes")?,
        position: int(row, "Pos")?,
        length: opt_int(row, "Length")?,
        precision: opt_int(row, "Precision")?,
        scale: opt_int(row, "Scale")?,
        gen_option: text(row, "GenOption")?,
        style: text(row, "Style")?,
        style_ex: KvList::parse(&text(row, "StyleEx")?),
    })
}

pub(crate) fn attribute_columns(a: &Attribute) -> Vec<Column> {
    vec![
        ("ea_guid", Value::Text(a.guid.to_string())),
        ("Object_ID", i(a.owner.0)),
        ("Name", t(&a.name)),
        ("Type", t(&a.type_name)),
        ("Classifier", text_id_value(a.classifier)),
        ("Scope", t(&a.scope)),
        ("Stereotype", t(&a.stereotype)),
        ("Containment", t(&a.containment)),
        ("IsStatic", bi(a.is_static)),
        ("IsCollection", bi(a.is_collection)),
        ("IsOrdered", bi(a.is_ordered)),
        ("AllowDuplicates", bi(a.allow_duplicates)),
        ("Const", bi(a.is_const)),
        ("Derived", bt(a.is_derived)),
        ("LowerBound", t(&a.lower_bound)),
        ("UpperBound", t(&a.upper_bound)),
        ("Container", t(&a.container)),
        ("Default", t(&a.default)),
        ("Notes", t(&a.notes)),
        ("Pos", i(a.position)),
        ("Length", oi(a.length)),
        ("Precision", oi(a.precision)),
        ("Scale", oi(a.scale)),
        ("GenOption", t(&a.gen_option)),
        ("Style", t(&a.style)),
        ("StyleEx", t(&a.style_ex.to_string())),
    ]
}

pub(crate) fn operation_from_row(row: &Row<'_>) -> R<Operation> {
    Ok(Operation {
        id: OperationId(int(row, "OperationID")?),
        guid: guid(row, "ea_guid")?,
        owner: ElementId(int(row, "Object_ID")?),
        name: text(row, "Name")?,
        return_type: text(row, "Type")?,
        classifier: text_id(row, "Classifier")?,
        scope: text(row, "Scope")?,
        stereotype: text(row, "Stereotype")?,
        concurrency: text(row, "Concurrency")?,
        is_static: flag(row, "IsStatic")?,
        is_abstract: flag(row, "Abstract")?,
        is_synchronized: flag(row, "Synchronized")?,
        return_array: flag(row, "ReturnArray")?,
        is_const: flag(row, "Const")?,
        is_pure: flag(row, "Pure")?,
        is_query: flag(row, "IsQuery")?,
        is_root: flag(row, "IsRoot")?,
        is_leaf: flag(row, "IsLeaf")?,
        notes: text(row, "Notes")?,
        behaviour: text(row, "Behaviour")?,
        code: text(row, "Code")?,
        throws: text(row, "Throws")?,
        position: int(row, "Pos")?,
        gen_option: text(row, "GenOption")?,
        style: text(row, "Style")?,
        state_flags: text(row, "StateFlags")?,
        style_ex: KvList::parse(&text(row, "StyleEx")?),
    })
}

pub(crate) fn operation_columns(o: &Operation) -> Vec<Column> {
    vec![
        ("ea_guid", Value::Text(o.guid.to_string())),
        ("Object_ID", i(o.owner.0)),
        ("Name", t(&o.name)),
        ("Type", t(&o.return_type)),
        ("Classifier", text_id_value(o.classifier)),
        ("Scope", t(&o.scope)),
        ("Stereotype", t(&o.stereotype)),
        ("Concurrency", t(&o.concurrency)),
        ("IsStatic", bt(o.is_static)),
        ("Abstract", bt(o.is_abstract)),
        ("Synchronized", bt(o.is_synchronized)),
        ("ReturnArray", bt(o.return_array)),
        ("Const", bi(o.is_const)),
        ("Pure", bi(o.is_pure)),
        ("IsQuery", bi(o.is_query)),
        ("IsRoot", bi(o.is_root)),
        ("IsLeaf", bi(o.is_leaf)),
        ("Notes", t(&o.notes)),
        ("Behaviour", t(&o.behaviour)),
        ("Code", t(&o.code)),
        ("Throws", t(&o.throws)),
        ("Pos", i(o.position)),
        ("GenOption", t(&o.gen_option)),
        ("Style", t(&o.style)),
        ("StateFlags", t(&o.state_flags)),
        ("StyleEx", t(&o.style_ex.to_string())),
    ]
}

pub(crate) fn parameter_from_row(row: &Row<'_>) -> R<Parameter> {
    Ok(Parameter {
        guid: guid(row, "ea_guid")?,
        operation: OperationId(int(row, "OperationID")?),
        name: text(row, "Name")?,
        type_name: text(row, "Type")?,
        classifier: text_id(row, "Classifier")?,
        kind: ParameterKind::parse(&text(row, "Kind")?),
        default: text(row, "Default")?,
        is_const: flag(row, "Const")?,
        notes: text(row, "Notes")?,
        position: int(row, "Pos")?,
        style: text(row, "Style")?,
        style_ex: KvList::parse(&text(row, "StyleEx")?),
    })
}

pub(crate) fn parameter_columns(p: &Parameter) -> Vec<Column> {
    vec![
        ("ea_guid", Value::Text(p.guid.to_string())),
        ("OperationID", i(p.operation.0)),
        // Part of the primary key, which is NOT NULL: store empty as ''.
        ("Name", Value::Text(p.name.clone())),
        ("Type", t(&p.type_name)),
        ("Classifier", text_id_value(p.classifier)),
        ("Kind", t(p.kind.as_str())),
        ("Default", t(&p.default)),
        ("Const", bi(p.is_const)),
        ("Notes", t(&p.notes)),
        ("Pos", i(p.position)),
        ("Style", t(&p.style)),
        ("StyleEx", t(&p.style_ex.to_string())),
    ]
}

fn end_from_row(row: &Row<'_>, source: bool) -> R<ConnectorEnd> {
    let c = |s: &str, d: &str| if source { s.to_owned() } else { d.to_owned() };
    Ok(ConnectorEnd {
        element: ElementId(int(row, &c("Start_Object_ID", "End_Object_ID"))?),
        role: text(row, &c("SourceRole", "DestRole"))?,
        role_type: text(row, &c("SourceRoleType", "DestRoleType"))?,
        role_notes: text(row, &c("SourceRoleNote", "DestRoleNote"))?,
        multiplicity: text(row, &c("SourceCard", "DestCard"))?,
        access: text(row, &c("SourceAccess", "DestAccess"))?,
        containment: text(row, &c("SourceContainment", "DestContainment"))?,
        aggregation: Aggregation::from_code(int(row, &c("SourceIsAggregate", "DestIsAggregate"))?),
        is_ordered: flag(row, &c("SourceIsOrdered", "DestIsOrdered"))?,
        qualifier: text(row, &c("SourceQualifier", "DestQualifier"))?,
        constraint: text(row, &c("SourceConstraint", "DestConstraint"))?,
        navigable_flag: opt_int(row, &c("SourceIsNavigable", "DestIsNavigable"))?,
        style: KvList::parse(&text(row, &c("SourceStyle", "DestStyle"))?),
        changeable: text(row, &c("SourceChangeable", "DestChangeable"))?,
        scope: text(row, &c("SourceTS", "DestTS"))?,
        stereotype: text(row, &c("SourceStereotype", "DestStereotype"))?,
        legacy_element: text(row, &c("SourceElement", "DestElement"))?,
    })
}

fn end_columns(e: &ConnectorEnd, source: bool) -> Vec<Column> {
    let c = |s: &'static str, d: &'static str| if source { s } else { d };
    vec![
        (c("Start_Object_ID", "End_Object_ID"), i(e.element.0)),
        (c("SourceRole", "DestRole"), t(&e.role)),
        (c("SourceRoleType", "DestRoleType"), t(&e.role_type)),
        (c("SourceRoleNote", "DestRoleNote"), t(&e.role_notes)),
        (c("SourceCard", "DestCard"), t(&e.multiplicity)),
        (c("SourceAccess", "DestAccess"), t(&e.access)),
        (c("SourceContainment", "DestContainment"), t(&e.containment)),
        (
            c("SourceIsAggregate", "DestIsAggregate"),
            i(e.aggregation.code()),
        ),
        (c("SourceIsOrdered", "DestIsOrdered"), bi(e.is_ordered)),
        (c("SourceQualifier", "DestQualifier"), t(&e.qualifier)),
        (c("SourceConstraint", "DestConstraint"), t(&e.constraint)),
        (
            c("SourceIsNavigable", "DestIsNavigable"),
            oi(e.navigable_flag),
        ),
        (c("SourceStyle", "DestStyle"), t(&e.style.to_string())),
        (c("SourceChangeable", "DestChangeable"), t(&e.changeable)),
        (c("SourceTS", "DestTS"), t(&e.scope)),
        (c("SourceStereotype", "DestStereotype"), t(&e.stereotype)),
        (c("SourceElement", "DestElement"), t(&e.legacy_element)),
    ]
}

pub(crate) fn connector_from_row(row: &Row<'_>) -> R<Connector> {
    Ok(Connector {
        id: ConnectorId(int(row, "Connector_ID")?),
        guid: guid(row, "ea_guid")?,
        connector_type: ConnectorType::parse(&text(row, "Connector_Type")?),
        subtype: text(row, "SubType")?,
        name: text(row, "Name")?,
        notes: text(row, "Notes")?,
        direction: Direction::parse(&text(row, "Direction")?),
        stereotype: text(row, "Stereotype")?,
        source: end_from_row(row, true)?,
        target: end_from_row(row, false)?,
        route_style: int(row, "RouteStyle")?,
        line_style: int(row, "LineStyle")?,
        head_style: int(row, "HeadStyle")?,
        is_bold: flag(row, "IsBold")?,
        line_color: Colorref(int(row, "LineColor")?),
        virtual_inheritance: text(row, "VirtualInheritance")?,
        link_access: text(row, "LinkAccess")?,
        pdata: [
            text(row, "PDATA1")?,
            text(row, "PDATA2")?,
            text(row, "PDATA3")?,
            text(row, "PDATA4")?,
        ],
        default_geometry: text(row, "PDATA5")?,
        diagram: opt_id(row, "DiagramID")?.map(DiagramId),
        sequence: int(row, "SeqNo")?,
        start_edge: int(row, "Start_Edge")?,
        end_edge: int(row, "End_Edge")?,
        start_point: (int(row, "PtStartX")?, int(row, "PtStartY")?),
        end_point: (int(row, "PtEndX")?, int(row, "PtEndY")?),
        is_root: flag(row, "IsRoot")?,
        is_leaf: flag(row, "IsLeaf")?,
        is_spec: flag(row, "IsSpec")?,
        is_signal: flag(row, "IsSignal")?,
        is_stimulus: flag(row, "IsStimulus")?,
        state_flags: text(row, "StateFlags")?,
        action_flags: text(row, "ActionFlags")?,
        event_flags: text(row, "EventFlags")?,
        dispatch_action: text(row, "DispatchAction")?,
        target2: opt_int(row, "Target2")?,
        style_ex: KvList::parse(&text(row, "StyleEx")?),
        labels: CachedLabels {
            top_start: text(row, "Top_Start_Label")?,
            top_mid: text(row, "Top_Mid_Label")?,
            top_end: text(row, "Top_End_Label")?,
            bottom_start: text(row, "Btm_Start_Label")?,
            bottom_mid: text(row, "Btm_Mid_Label")?,
            bottom_end: text(row, "Btm_End_Label")?,
        },
    })
}

pub(crate) fn connector_columns(c: &Connector) -> Vec<Column> {
    let mut columns = vec![
        ("ea_guid", Value::Text(c.guid.to_string())),
        ("Connector_Type", t(c.connector_type.as_str())),
        ("SubType", t(&c.subtype)),
        ("Name", t(&c.name)),
        ("Notes", t(&c.notes)),
        ("Direction", t(c.direction.as_str())),
        ("Stereotype", t(&c.stereotype)),
        ("RouteStyle", i(c.route_style)),
        ("LineStyle", i(c.line_style)),
        ("HeadStyle", i(c.head_style)),
        ("IsBold", bi(c.is_bold)),
        ("LineColor", i(c.line_color.0)),
        ("VirtualInheritance", t(&c.virtual_inheritance)),
        ("LinkAccess", t(&c.link_access)),
        ("PDATA1", t(&c.pdata[0])),
        ("PDATA2", t(&c.pdata[1])),
        ("PDATA3", t(&c.pdata[2])),
        ("PDATA4", t(&c.pdata[3])),
        ("PDATA5", t(&c.default_geometry)),
        ("DiagramID", i(c.diagram.map_or(0, |d| d.0))),
        ("SeqNo", i(c.sequence)),
        ("Start_Edge", i(c.start_edge)),
        ("End_Edge", i(c.end_edge)),
        ("PtStartX", i(c.start_point.0)),
        ("PtStartY", i(c.start_point.1)),
        ("PtEndX", i(c.end_point.0)),
        ("PtEndY", i(c.end_point.1)),
        ("IsRoot", bi(c.is_root)),
        ("IsLeaf", bi(c.is_leaf)),
        ("IsSpec", bi(c.is_spec)),
        ("IsSignal", bi(c.is_signal)),
        ("IsStimulus", bi(c.is_stimulus)),
        ("StateFlags", t(&c.state_flags)),
        ("ActionFlags", t(&c.action_flags)),
        ("EventFlags", t(&c.event_flags)),
        ("DispatchAction", t(&c.dispatch_action)),
        ("Target2", oi(c.target2)),
        ("StyleEx", t(&c.style_ex.to_string())),
        ("Top_Start_Label", t(&c.labels.top_start)),
        ("Top_Mid_Label", t(&c.labels.top_mid)),
        ("Top_End_Label", t(&c.labels.top_end)),
        ("Btm_Start_Label", t(&c.labels.bottom_start)),
        ("Btm_Mid_Label", t(&c.labels.bottom_mid)),
        ("Btm_End_Label", t(&c.labels.bottom_end)),
    ];
    columns.extend(end_columns(&c.source, true));
    columns.extend(end_columns(&c.target, false));
    columns
}

pub(crate) fn diagram_from_row(row: &Row<'_>) -> R<Diagram> {
    Ok(Diagram {
        id: DiagramId(int(row, "Diagram_ID")?),
        guid: guid(row, "ea_guid")?,
        diagram_type: DiagramType::parse(&text(row, "Diagram_Type")?),
        name: text(row, "Name")?,
        package: PackageId(int(row, "Package_ID")?),
        parent: opt_id(row, "ParentID")?.map(ElementId),
        notes: text(row, "Notes")?,
        stereotype: text(row, "Stereotype")?,
        author: text(row, "Author")?,
        version: text(row, "Version")?,
        show_details: flag(row, "ShowDetails")?,
        show_public: flag(row, "AttPub")?,
        show_private: flag(row, "AttPri")?,
        show_protected: flag(row, "AttPro")?,
        show_foreign: flag(row, "ShowForeign")?,
        show_border: flag(row, "ShowBorder")?,
        show_package_contents: flag(row, "ShowPackageContents")?,
        locked: flag(row, "Locked")?,
        orientation: text(row, "Orientation")?,
        page_width: int(row, "cx")?,
        page_height: int(row, "cy")?,
        scale: int(row, "Scale")?,
        position: opt_int(row, "TPos")?,
        html_path: text(row, "HTMLPath")?,
        options: KvList::parse(&text(row, "PDATA")?),
        style_ex: KvList::parse(&text(row, "StyleEx")?),
        swimlanes: KvList::parse(&text(row, "Swimlanes")?),
        created: text(row, "CreatedDate")?,
        modified: text(row, "ModifiedDate")?,
    })
}

pub(crate) fn diagram_columns(d: &Diagram) -> Vec<Column> {
    vec![
        ("ea_guid", Value::Text(d.guid.to_string())),
        ("Diagram_Type", t(d.diagram_type.as_str())),
        ("Name", t(&d.name)),
        ("Package_ID", i(d.package.0)),
        ("ParentID", i(d.parent.map_or(0, |p| p.0))),
        ("Notes", t(&d.notes)),
        ("Stereotype", t(&d.stereotype)),
        ("Author", t(&d.author)),
        ("Version", t(&d.version)),
        ("ShowDetails", bi(d.show_details)),
        ("AttPub", bi(d.show_public)),
        ("AttPri", bi(d.show_private)),
        ("AttPro", bi(d.show_protected)),
        ("ShowForeign", bi(d.show_foreign)),
        ("ShowBorder", bi(d.show_border)),
        ("ShowPackageContents", bi(d.show_package_contents)),
        ("Locked", bi(d.locked)),
        ("Orientation", t(&d.orientation)),
        ("cx", i(d.page_width)),
        ("cy", i(d.page_height)),
        ("Scale", i(d.scale)),
        ("TPos", oi(d.position)),
        ("HTMLPath", t(&d.html_path)),
        ("PDATA", t(&d.options.to_string())),
        ("StyleEx", t(&d.style_ex.to_string())),
        ("Swimlanes", t(&d.swimlanes.to_string())),
        ("CreatedDate", t(&d.created)),
        ("ModifiedDate", t(&d.modified)),
    ]
}

pub(crate) fn diagram_object_from_row(row: &Row<'_>) -> R<DiagramObject> {
    Ok(DiagramObject {
        id: DiagramObjectId(int(row, "Instance_ID")?),
        diagram: DiagramId(int(row, "Diagram_ID")?),
        element: ElementId(int(row, "Object_ID")?),
        rect: DiagramRect::from_ea(
            int(row, "RectTop")?,
            int(row, "RectLeft")?,
            int(row, "RectRight")?,
            int(row, "RectBottom")?,
        ),
        z_order: int(row, "Sequence")?,
        style: ObjectStyle::parse(&text(row, "ObjectStyle")?),
    })
}

pub(crate) fn diagram_object_columns(o: &DiagramObject) -> Vec<Column> {
    let (top, left, right, bottom) = o.rect.to_ea();
    vec![
        ("Diagram_ID", i(o.diagram.0)),
        ("Object_ID", i(o.element.0)),
        ("RectTop", i(top)),
        ("RectLeft", i(left)),
        ("RectRight", i(right)),
        ("RectBottom", i(bottom)),
        ("Sequence", i(o.z_order)),
        ("ObjectStyle", t(&o.style.to_string())),
    ]
}

pub(crate) fn diagram_link_from_row(row: &Row<'_>) -> R<DiagramLink> {
    Ok(DiagramLink {
        id: DiagramLinkId(int(row, "Instance_ID")?),
        diagram: DiagramId(int(row, "DiagramID")?),
        connector: ConnectorId(int(row, "ConnectorID")?),
        geometry: LinkGeometry::parse(&text(row, "Geometry")?),
        style: LinkStyle::parse(&text(row, "Style")?),
        path: LinkPath::parse(&text(row, "Path")?),
        hidden: flag(row, "Hidden")?,
    })
}

pub(crate) fn diagram_link_columns(l: &DiagramLink) -> Vec<Column> {
    vec![
        ("DiagramID", i(l.diagram.0)),
        ("ConnectorID", i(l.connector.0)),
        ("Geometry", t(&l.geometry.to_string())),
        ("Style", t(&l.style.to_string())),
        ("Path", t(&l.path.to_string())),
        ("Hidden", bi(l.hidden)),
    ]
}
