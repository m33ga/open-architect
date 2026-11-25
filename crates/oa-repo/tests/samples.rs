//! Round trips of EA-written sample files (NFR-024, NFR-025, FR-REPO-144).
//!
//! The samples are third party material and are not part of the repository.
//! Set `OA_SAMPLE_QEA_DIR` to a directory of `.qea` files to run these tests;
//! without it they pass without doing anything. The tests work on copies,
//! so the sample files themselves are never opened for writing.

#![allow(
    clippy::unwrap_used,
    reason = "walk helpers fail the test on any error"
)]

mod common;

use std::path::Path;

use oa_model::{ConstraintOwner, ElementId, StereotypeOwner, TagOwner};
use oa_repo::{ModelRead, OpenMode, Repository, SearchQuery, SqliteRepository};

#[derive(Debug, Default)]
struct Counts {
    packages: usize,
    elements: usize,
    attributes: usize,
    operations: usize,
    parameters: usize,
    connectors: usize,
    diagrams: usize,
    objects: usize,
    links: usize,
    tags: usize,
    stereotypes: usize,
}

fn walk_element(repo: &SqliteRepository, id: ElementId, counts: &mut Counts) {
    let element = repo.element(id).unwrap();
    counts.elements += 1;
    counts.tags += repo.tagged_values(&TagOwner::Element(id)).unwrap().len();
    counts.stereotypes += repo
        .stereotypes(StereotypeOwner::Element(id))
        .unwrap()
        .len();
    repo.constraints(ConstraintOwner::Element(id)).unwrap();
    let _ = (element.style.to_string(), element.style_ex.to_string());
    for a in repo.attributes(id).unwrap() {
        counts.attributes += 1;
        counts.tags += repo
            .tagged_values(&TagOwner::Attribute(a.id))
            .unwrap()
            .len();
        repo.stereotypes(StereotypeOwner::Attribute(a.id)).unwrap();
        repo.constraints(ConstraintOwner::Attribute(a.id)).unwrap();
    }
    for o in repo.operations(id).unwrap() {
        counts.operations += 1;
        counts.tags += repo
            .tagged_values(&TagOwner::Operation(o.id))
            .unwrap()
            .len();
        repo.stereotypes(StereotypeOwner::Operation(o.id)).unwrap();
        repo.constraints(ConstraintOwner::OperationPre(o.id))
            .unwrap();
        repo.constraints(ConstraintOwner::OperationPost(o.id))
            .unwrap();
        for p in repo.parameters(o.id).unwrap() {
            counts.parameters += 1;
            repo.tagged_values(&TagOwner::Parameter(p.guid)).unwrap();
        }
    }
    for c in repo.element_connectors(id).unwrap() {
        if c.source.element != id {
            continue;
        }
        counts.connectors += 1;
        for owner in [
            TagOwner::Connector(c.id),
            TagOwner::ConnectorSource(c.id),
            TagOwner::ConnectorTarget(c.id),
        ] {
            counts.tags += repo.tagged_values(&owner).unwrap().len();
        }
        repo.stereotypes(StereotypeOwner::Connector(c.id)).unwrap();
        repo.constraints(ConstraintOwner::Connector(c.id)).unwrap();
        let _ = (c.source.navigability(), c.target.navigability());
    }
    for d in repo.element_diagrams(id).unwrap() {
        walk_diagram(repo, d.id, counts);
    }
    repo.diagrams_showing(id).unwrap();
    for child in repo.child_elements(id).unwrap() {
        walk_element(repo, child.id, counts);
    }
}

fn walk_diagram(repo: &SqliteRepository, id: oa_model::DiagramId, counts: &mut Counts) {
    counts.diagrams += 1;
    repo.stereotypes(StereotypeOwner::Diagram(id)).unwrap();
    for o in repo.diagram_objects(id).unwrap() {
        counts.objects += 1;
        let _ = (o.style.appearance(), o.style.duid(), o.rect.width());
    }
    for l in repo.diagram_links(id).unwrap() {
        counts.links += 1;
        let _ = (l.style.line_style(), l.path.waypoints(), l.geometry.edge());
    }
}

fn walk_package(repo: &SqliteRepository, id: oa_model::PackageId, counts: &mut Counts) {
    counts.packages += 1;
    let package = repo.package(id).unwrap();
    if package.element.is_some() {
        repo.stereotypes(StereotypeOwner::Package(id)).unwrap();
    }
    for e in repo.package_elements(id).unwrap() {
        walk_element(repo, e.id, counts);
    }
    for d in repo.package_diagrams(id).unwrap() {
        walk_diagram(repo, d.id, counts);
    }
    for child in repo.child_packages(id).unwrap() {
        walk_package(repo, child.id, counts);
    }
}

fn read_everything(repo: &SqliteRepository) -> Counts {
    let mut counts = Counts::default();
    for root in repo.root_packages().unwrap() {
        walk_package(repo, root.id, &mut counts);
    }
    repo.stats().unwrap();
    repo.search(&SearchQuery::default()).unwrap();
    counts
}

fn copy_to(dir: &Path, sample: &Path) -> std::path::PathBuf {
    let target = dir.join(sample.file_name().unwrap());
    std::fs::copy(sample, &target).unwrap();
    target
}

/// NFR-024: opening an EA file, reading everything and closing it leaves
/// the file byte for byte unchanged, in both open modes.
#[test]
fn nfr_024_reading_a_sample_changes_no_byte() {
    for sample in common::sample_files() {
        let original = std::fs::read(&sample).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let copy = copy_to(dir.path(), &sample);
        for mode in [OpenMode::ReadOnly, OpenMode::ReadWrite] {
            let repo = SqliteRepository::open(&copy, mode).unwrap();
            let counts = read_everything(&repo);
            let report = repo.check_integrity().unwrap();
            eprintln!(
                "{}: {counts:?}; integrity findings: {}",
                sample.file_name().unwrap().to_string_lossy(),
                report.findings.len()
            );
            drop(repo);
            assert_eq!(
                std::fs::read(&copy).unwrap(),
                original,
                "{} changed after a {mode:?} session",
                sample.display()
            );
        }
        let names: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names.len(),
            1,
            "no journal or backup left behind: {names:?}"
        );
    }
}

/// NFR-024, NFR-025, NFR-027: an edit of an EA file changes only the rows
/// it must, and a backup of the original is taken first.
#[test]
fn nfr_025_editing_a_sample_changes_only_the_edited_rows() {
    for sample in common::sample_files() {
        let dir = tempfile::tempdir().unwrap();
        let copy = copy_to(dir.path(), &sample);
        let before = common::dump_file(&copy);
        let mut repo = SqliteRepository::open(&copy, OpenMode::ReadWrite).unwrap();
        let Some(target) = repo
            .connection()
            .query_row(
                "SELECT Object_ID FROM t_object WHERE IFNULL(Object_Type, '') <> 'Package' \
                 ORDER BY Object_ID LIMIT 1",
                [],
                |r| r.get::<_, i64>(0),
            )
            .ok()
        else {
            continue;
        };
        let mut element = repo.element(ElementId(target)).unwrap();
        element.name.push_str(" (edited)");
        repo.transact(&mut |w| {
            w.update_element(&element)?;
            w.set_tagged_value(&TagOwner::Element(element.id), "oa-test", "1")
        })
        .unwrap();
        let backup = repo.backup_path().unwrap().to_owned();
        drop(repo);

        let diff = common::diff(&before, &common::dump_file(&copy));
        let name = sample.file_name().unwrap().to_string_lossy().into_owned();
        // The edited element row, the new tag row and the tag table's
        // AUTOINCREMENT counter.
        assert_eq!(diff.len(), 3, "{name}: {diff:?}");
        assert!(
            diff.iter().any(|d| match d {
                common::RowDiff::Changed { table, columns, .. } => {
                    table == "sqlite_sequence" && columns == &["seq".to_owned()]
                }
                common::RowDiff::Added { table, .. } => table == "sqlite_sequence",
                common::RowDiff::Removed { .. } => false,
            }),
            "{name}: {diff:?}"
        );
        assert!(
            diff.contains(&common::RowDiff::Changed {
                table: "t_object".into(),
                rowid: target,
                columns: vec!["Name".into(), "ModifiedDate".into()],
            }) || diff.contains(&common::RowDiff::Changed {
                table: "t_object".into(),
                rowid: target,
                columns: vec!["Name".into()],
            }),
            "{name}: {diff:?}"
        );
        assert!(
            diff.iter().any(|d| matches!(d, common::RowDiff::Added { table, .. } if table == "t_objectproperties")),
            "{name}: {diff:?}"
        );
        assert_eq!(
            std::fs::read(&backup).unwrap(),
            std::fs::read(&sample).unwrap()
        );
        eprintln!("{name}: edit changed exactly {diff:?}");
    }
}

/// The recorded undo of an edit to an EA file restores every row.
#[test]
fn nfr_022_undoing_an_edit_of_a_sample_restores_it() {
    for sample in common::sample_files() {
        let dir = tempfile::tempdir().unwrap();
        let copy = copy_to(dir.path(), &sample);
        let mut repo = SqliteRepository::open(&copy, OpenMode::ReadWrite).unwrap();
        let before = common::dump(repo.connection());
        let roots = repo.root_packages().unwrap();
        let Some(first) = roots
            .iter()
            .find_map(|r| repo.child_packages(r.id).ok()?.into_iter().next())
        else {
            continue;
        };
        let changes = repo.transact(&mut |w| w.delete_package(first.id)).unwrap();
        repo.apply(&changes, true).unwrap();
        assert_eq!(
            common::dump(repo.connection()),
            before,
            "{}",
            sample.display()
        );
    }
}

/// The bulk reads a Browser level uses agree with the per-item reads they
/// stand in for, on every package of every sample.
#[test]
fn browser_bulk_reads_agree_with_the_item_reads() {
    fn check(repo: &SqliteRepository, id: oa_model::PackageId) {
        let elements = repo.package_elements(id).unwrap();
        let summaries: Vec<oa_repo::ElementSummary> =
            elements.iter().cloned().map(Into::into).collect();
        assert_eq!(repo.package_element_summaries(id).unwrap(), summaries);
        let packages = repo.child_packages(id).unwrap();
        assert_eq!(
            repo.package_child_count(id).unwrap(),
            packages.len() + repo.package_diagrams(id).unwrap().len() + elements.len()
        );
        let counts = repo.package_element_child_counts(id).unwrap();
        for e in &elements {
            let n = repo.child_elements(e.id).unwrap().len()
                + repo.element_diagrams(e.id).unwrap().len()
                + repo.attributes(e.id).unwrap().len()
                + repo.operations(e.id).unwrap().len();
            assert_eq!(counts.get(&e.id).copied().unwrap_or(0), n, "{}", e.name);
        }
        for child in packages {
            check(repo, child.id);
        }
    }
    for sample in common::sample_files() {
        let dir = tempfile::tempdir().unwrap();
        let copy = copy_to(dir.path(), &sample);
        let repo = SqliteRepository::open(&copy, OpenMode::ReadOnly).unwrap();
        for root in repo.root_packages().unwrap() {
            check(&repo, root.id);
        }
    }
}
