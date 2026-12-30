//! Rows stored the way Enterprise Architect 17.2 stores them (decision
//! 0014): new elements, attributes, stereotype lists and diagrams.

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use std::cell::RefCell;

use oa_model::codec::Stereotype;
use oa_model::{
    Attribute, Connector, ConnectorType, Diagram, DiagramType, Element, ElementId, ElementType,
    PackageId, StereotypeOwner,
};
use oa_repo::{ModelRead, Repository, SqliteRepository};

fn repo() -> (SqliteRepository, PackageId) {
    let repo = SqliteRepository::create_in_memory().unwrap();
    let root = repo.root_packages().unwrap()[0].id;
    (repo, root)
}

fn add(repo: &mut SqliteRepository, element: &Element) -> ElementId {
    let id = RefCell::new(None);
    repo.transact(&mut |w| {
        *id.borrow_mut() = Some(w.insert_element(element)?);
        Ok(())
    })
    .unwrap();
    id.into_inner().unwrap()
}

type ElementRow = (
    String,
    i64,
    Option<String>,
    Option<String>,
    i64,
    i64,
    Option<String>,
    Option<i64>,
);

fn element_row(repo: &SqliteRepository, id: ElementId) -> ElementRow {
    repo.connection()
        .query_row(
            "SELECT Object_Type, NType, Stereotype, Abstract, BorderWidth, BorderStyle, GenType, \
             TPos FROM t_object WHERE Object_ID = ?1",
            [id.0],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                ))
            },
        )
        .unwrap()
}

fn pdata(repo: &SqliteRepository, id: ElementId) -> [Option<String>; 4] {
    repo.connection()
        .query_row(
            "SELECT PDATA1, PDATA2, PDATA3, PDATA4 FROM t_object WHERE Object_ID = ?1",
            [id.0],
            |r| Ok([r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?]),
        )
        .unwrap()
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "builds the expected value of a nullable column"
)]
fn s(v: &str) -> Option<String> {
    Some(v.to_owned())
}

#[test]
fn new_elements_carry_the_values_of_their_type() {
    let (mut repo, root) = repo();
    let class = add(&mut repo, &Element::new(ElementType::Class, "Order", root));
    let interface = add(
        &mut repo,
        &Element::new(ElementType::Interface, "Payable", root),
    );
    let boundary = add(
        &mut repo,
        &Element::new(ElementType::Boundary, "System", root),
    );
    let mut requirement = Element::new(ElementType::Requirement, "Fast", root);
    requirement.set_status("Approved");
    let requirement = add(&mut repo, &requirement);
    let required = add(
        &mut repo,
        &Element::new(ElementType::RequiredInterface, "needs", root),
    );

    let none = s("<none>");
    assert_eq!(
        element_row(&repo, class),
        (
            "Class".into(),
            0,
            None,
            s("0"),
            -1,
            0,
            none.clone(),
            Some(0)
        )
    );
    assert_eq!(
        element_row(&repo, interface),
        (
            "Interface".into(),
            0,
            None,
            s("1"),
            -1,
            0,
            none.clone(),
            Some(0)
        )
    );
    assert_eq!(element_row(&repo, boundary).5, 3);
    assert_eq!(element_row(&repo, required).1, 1);
    assert_eq!(pdata(&repo, class), [None, None, None, s("0")]);
    assert_eq!(pdata(&repo, boundary), [s("1"), s("1"), s("0"), None]);
    assert_eq!(
        pdata(&repo, requirement),
        [s("Approved"), s("Medium"), s("Medium"), None]
    );
}

#[test]
fn a_datastore_is_an_object_with_the_datastore_stereotype() {
    let (mut repo, root) = repo();
    let id = add(
        &mut repo,
        &Element::new(ElementType::DataStore, "Stock", root),
    );
    let row = element_row(&repo, id);
    assert_eq!(
        (row.0.as_str(), row.1, row.2.as_deref()),
        ("Object", 5, Some("datastore"))
    );
    assert_eq!(
        repo.element(id).unwrap().element_type,
        ElementType::DataStore
    );
    let plain = add(
        &mut repo,
        &Element::new(ElementType::Object, "Parcel", root),
    );
    assert_eq!(
        repo.element(plain).unwrap().element_type,
        ElementType::Object
    );
}

#[test]
fn new_items_stay_unordered_until_ordered_by_hand() {
    let (mut repo, root) = repo();
    let a = add(&mut repo, &Element::new(ElementType::Class, "B", root));
    let b = add(&mut repo, &Element::new(ElementType::Class, "A", root));
    assert_eq!(element_row(&repo, a).7, Some(0));
    assert_eq!(element_row(&repo, b).7, Some(0));
    let mut ordered = Element::new(ElementType::Class, "C", root);
    ordered.position = Some(4);
    add(&mut repo, &ordered);
    let d = add(&mut repo, &Element::new(ElementType::Class, "D", root));
    assert_eq!(element_row(&repo, d).7, Some(5));
}

#[test]
fn attributes_get_their_is_id_property() {
    let (mut repo, root) = repo();
    let class = add(&mut repo, &Element::new(ElementType::Class, "Order", root));
    let attribute = Attribute::new(class, "id");
    let guid = attribute.guid.clone();
    repo.transact(&mut |w| {
        w.insert_attribute(&attribute)?;
        Ok(())
    })
    .unwrap();
    let (length, description): (Option<i64>, String) = repo
        .connection()
        .query_row(
            "SELECT a.Length, x.Description FROM t_attribute a JOIN t_xref x \
             ON x.Client = a.ea_guid AND x.Name = 'CustomProperties' \
             AND x.Type = 'attribute property' WHERE a.ea_guid = ?1",
            [guid.as_str()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(length, Some(0));
    assert_eq!(
        description,
        "@PROP=@NAME=isID@ENDNAME;@TYPE=Boolean@ENDTYPE;@VALU=0@ENDVALU;@PRMT=@ENDPRMT;@ENDPROP;"
    );
}

#[test]
fn stereotypes_name_their_definition() {
    let (mut repo, root) = repo();
    let a = add(&mut repo, &Element::new(ElementType::Class, "A", root));
    let b = add(
        &mut repo,
        &Element::new(ElementType::Requirement, "B", root),
    );
    let connector = Connector::new(ConnectorType::Abstraction, a, b);
    let cid = RefCell::new(None);
    repo.transact(&mut |w| {
        let id = w.insert_connector(&connector)?;
        w.set_stereotypes(StereotypeOwner::Connector(id), &[Stereotype::new("trace")])?;
        w.set_stereotypes(
            StereotypeOwner::Element(a),
            &[Stereotype::new("entity"), Stereotype::new("mine")],
        )?;
        *cid.borrow_mut() = Some(id);
        Ok(())
    })
    .unwrap();
    let xref = |client: &str| -> String {
        repo.connection()
            .query_row(
                "SELECT Description FROM t_xref WHERE Client = ?1 AND Name = 'Stereotypes'",
                [client],
                |r| r.get(0),
            )
            .unwrap()
    };
    let c = repo.connector(cid.into_inner().unwrap()).unwrap();
    assert_eq!(
        xref(c.guid.as_str()),
        "@STEREO;Name=trace;GUID={37084349-D3EC-4d0d-B864-F6CA34975D39};@ENDSTEREO;"
    );
    let e = repo.element(a).unwrap();
    assert_eq!(
        xref(e.guid.as_str()),
        "@STEREO;Name=entity;GUID={66F314BF-200A-479a-ACD1-6DC0B77B09FB};@ENDSTEREO;\
         @STEREO;Name=mine;@ENDSTEREO;"
    );
}

#[test]
fn a_new_diagram_gets_enterprise_architects_options_and_custom_properties() {
    let (mut repo, root) = repo();
    let d = Diagram::new(DiagramType::parse("Sequence"), "S", root);
    let id = RefCell::new(None);
    repo.transact(&mut |w| {
        *id.borrow_mut() = Some(w.insert_diagram(&d)?);
        Ok(())
    })
    .unwrap();
    let style = repo
        .diagram(id.into_inner().unwrap())
        .unwrap()
        .style_ex
        .to_string();
    assert!(style.starts_with(
        "ExcludeRTF=0;DocAll=0;HideQuals=0;AttPkg=1;ShowTests=0;ShowMaint=0;SuppressFOC=0;\
         INT_ARGS=;INT_RET=;INT_ATT=;SeqTopMargin=50;MatrixActive=0;"
    ));
    assert!(style.ends_with("SuppressedCompartments=;Theme=:119;"));
    let xrefs = repo.cross_references(&d.guid).unwrap();
    assert_eq!(xrefs.len(), 1);
    assert_eq!(
        (xrefs[0].name.as_str(), xrefs[0].kind.as_str()),
        ("CustomProperties", "diagram properties")
    );
    assert!(xrefs[0].description.starts_with(
        "DGS=On=0:CNT=8:W=120:H=40:SG=0:SGH=0:AEB=0:;AR=0;DCL=0;Swimlanes=locked=false;"
    ));
    assert!(xrefs[0].description.ends_with("lfpf=0,lfWidth=0;;"));
    let machine = Diagram::new(DiagramType::parse("Statechart"), "M", root);
    assert!(
        machine
            .style_ex
            .to_string()
            .contains("ShowNotes=0;OPTIONS_CA564E64=6E228=79:4CCAC=100:;VisibleAttributeDetail=0;")
    );
}
