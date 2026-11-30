//! Times single edits on a project file: how long one command takes from
//! the call to the committed transaction, and an undo. Diagnostic for
//! `docs/research/desktop-performance.md`.
//!
//! Run with `cargo run --release -p oa-app --example perf_commit -- FILE.qea`.

use std::path::PathBuf;
use std::time::Instant;

use oa_app::{Command, OpenMode, Ref, Session};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let path = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("usage: perf_commit PROJECT.qea")?,
    );
    let mut session = Session::open(&path, OpenMode::ReadWrite)?;
    let diagram = session
        .query()
        .diagrams()?
        .into_iter()
        .next()
        .ok_or("the project has no diagram")?;
    let d = session.query().diagram(&Ref::Guid(diagram.guid.clone()))?;
    let object = d.objects.first().ok_or("the diagram is empty")?;
    let element = Ref::Guid(object.element.guid.clone());
    let mut times = Vec::new();
    for i in 0..10 {
        let started = Instant::now();
        session.execute(&Command::MoveDiagramObject {
            diagram: Ref::Guid(diagram.guid.clone()),
            element: element.clone(),
            x: Some(object.x + 10 * (i % 2)),
            y: None,
            width: None,
            height: None,
            z_order: None,
        })?;
        times.push(started.elapsed());
    }
    println!("move: {times:.1?}");
    let started = Instant::now();
    session.undo()?;
    println!("undo: {:.1?}", started.elapsed());
    Ok(())
}
