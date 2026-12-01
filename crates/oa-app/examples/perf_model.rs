//! Writes the project files the desktop performance measurements use
//! (`docs/research/desktop-performance.md`):
//!
//! - `small.qea`: one class diagram of 12 classes and 14 connectors.
//! - `large.qea`: one class diagram of 400 classes and 540 connectors.
//! - `model50k.qea`: a package of 50,000 classes and a 30 class diagram.
//!
//! Run with `cargo run --release -p oa-app --example perf_model -- DIR`.
//! Every file is built through `oa-app` commands, so it is exactly what an
//! editing session would have stored.

use std::path::{Path, PathBuf};
use std::time::Instant;

use oa_app::{AttributeSpec, Command, ElementSpec, OperationSpec, Placement, Ref, Session};
use oa_model::{ConnectorType, DiagramType, ElementType};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn class(name: String, features: usize) -> ElementSpec {
    let mut spec = ElementSpec::new(ElementType::parse("Class"), name);
    for i in 0..features {
        spec.attributes.push(AttributeSpec {
            name: format!("field{i}"),
            type_name: "String".to_owned(),
            ..AttributeSpec::default()
        });
    }
    for i in 0..features.saturating_sub(1) {
        spec.operations.push(OperationSpec {
            name: format!("action{i}"),
            return_type: Some("void".to_owned()),
            ..OperationSpec::default()
        });
    }
    spec
}

fn connector(kind: &str, source: usize, target: usize) -> Command {
    Command::CreateConnector {
        connector_type: ConnectorType::parse(kind),
        source: Ref::Alias(format!("c{source}")),
        target: Ref::Alias(format!("c{target}")),
        name: String::new(),
        stereotypes: Vec::new(),
        direction: None,
        source_end: oa_app::EndSpec::default(),
        target_end: oa_app::EndSpec::default(),
        guard: String::new(),
        notes: String::new(),
        local: None,
    }
}

/// A package with one class diagram of `columns * rows` classes on a grid
/// and connectors between neighbours: an association to the right
/// neighbour on every row, a generalization to the class above on every
/// other column, and (when `diagonals`) a dependency down the diagonal.
fn grid_diagram(
    session: &mut Session,
    package: &str,
    columns: usize,
    rows: usize,
    diagonals: usize,
) -> Result<usize> {
    let mut commands = vec![
        Command::CreatePackage {
            parent: Ref::parse("Model"),
            name: package.to_owned(),
            notes: String::new(),
            local: Some("p".into()),
        },
        Command::CreateDiagram {
            owner: Ref::Alias("p".into()),
            diagram_type: DiagramType::parse("Logical"),
            name: format!("{package} diagram"),
            notes: String::new(),
            local: Some("d".into()),
        },
    ];
    let n = columns * rows;
    for i in 0..n {
        commands.push(Command::CreateElement {
            owner: Ref::Alias("p".into()),
            spec: class(format!("Class{i}"), 1 + i % 3),
            local: Some(format!("c{i}")),
        });
    }
    let mut links = 0;
    for r in 0..rows {
        for c in 0..columns {
            let i = r * columns + c;
            if c + 1 < columns {
                commands.push(connector("Association", i, i + 1));
                links += 1;
            }
            if r > 0 && c % 2 == 0 {
                commands.push(connector("Generalization", i, i - columns));
                links += 1;
            }
            if diagonals > 0
                && r + 1 < rows
                && c + 1 < columns
                && (r * columns + c).is_multiple_of(diagonals)
            {
                commands.push(connector("Dependency", i, i + columns + 1));
                links += 1;
            }
        }
    }
    let placements = (0..n)
        .map(|i| {
            let (c, r) = (i % columns, i / columns);
            Placement {
                element: Ref::Alias(format!("c{i}")),
                x: Some(40 + 220 * i64::try_from(c).unwrap_or(0)),
                y: Some(40 + 180 * i64::try_from(r).unwrap_or(0)),
                width: Some(150),
                height: Some(110),
                inside: None,
                operand: None,
                covers: Vec::new(),
            }
        })
        .collect();
    commands.push(Command::AddToDiagram {
        diagram: Ref::Alias("d".into()),
        elements: placements,
    });
    session.execute_batch(&format!("Build {package}"), &commands)?;
    Ok(links)
}

fn fresh(dir: &Path, name: &str) -> Result<(Session, PathBuf)> {
    let path = dir.join(name);
    if path.exists() {
        std::fs::remove_file(&path)?;
    }
    Ok((Session::create(&path)?, path))
}

fn main() -> Result<()> {
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("usage: perf_model OUTPUT_DIRECTORY")?,
    );
    std::fs::create_dir_all(&dir)?;

    let started = Instant::now();
    let (mut small, path) = fresh(&dir, "small.qea")?;
    let links = grid_diagram(&mut small, "Small", 4, 3, 3)?;
    println!("{}: 12 classes, {links} connectors", path.display());

    let (mut large, path) = fresh(&dir, "large.qea")?;
    let links = grid_diagram(&mut large, "Large", 20, 20, 7)?;
    println!("{}: 400 classes, {links} connectors", path.display());

    let (mut bulk, path) = fresh(&dir, "model50k.qea")?;
    grid_diagram(&mut bulk, "Overview", 6, 5, 4)?;
    let outcome = bulk.execute(&Command::CreatePackage {
        parent: Ref::parse("Model"),
        name: "Bulk".to_owned(),
        notes: String::new(),
        local: None,
    })?;
    let package = Ref::Guid(
        outcome
            .created
            .first()
            .ok_or("the package was not created")?
            .guid
            .clone(),
    );
    for chunk in 0..50 {
        let t = Instant::now();
        let commands: Vec<Command> = (0..1000)
            .map(|i| Command::CreateElement {
                owner: package.clone(),
                spec: ElementSpec::new(
                    ElementType::parse("Class"),
                    format!("Item{:05}", chunk * 1000 + i),
                ),
                local: None,
            })
            .collect();
        bulk.execute_batch("Build Bulk", &commands)?;
        if chunk % 10 == 0 {
            println!("  batch {chunk}: {:.1?}", t.elapsed());
        }
    }
    println!("{}: 50,000 classes in Bulk", path.display());
    println!("written in {:.1?}", started.elapsed());
    Ok(())
}
