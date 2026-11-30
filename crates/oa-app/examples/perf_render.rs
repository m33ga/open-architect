//! Times the steps of drawing a project diagram: the projection from the
//! repository, the index, and the renderer. Diagnostic for
//! `docs/research/desktop-performance.md`.
//!
//! Run with `cargo run --release -p oa-app --example perf_render -- FILE.qea`.

use std::path::PathBuf;
use std::time::Instant;

use oa_app::{OpenMode, Ref, Session};
use oa_render::Renderer;
use oa_text::FontDb;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let path = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("usage: perf_render PROJECT.qea")?,
    );
    let started = Instant::now();
    let session = Session::open(&path, OpenMode::ReadOnly)?;
    println!("open: {:.1?}", started.elapsed());
    let started = Instant::now();
    let renderer = Renderer::new(FontDb::with_installed_fonts());
    println!("renderer: {:.1?}", started.elapsed());
    for summary in session.query().diagrams()? {
        let r = Ref::Guid(summary.guid.clone());
        for round in 0..3 {
            let t = Instant::now();
            let projection = session.query().diagram_scene(&r)?;
            let projected = t.elapsed();
            let t = Instant::now();
            let index = session.query().diagram_index(&r, &projection)?;
            let indexed = t.elapsed();
            let t = Instant::now();
            let (list, _) = renderer.render_with_layout(&projection.scene, None)?;
            let drawn = t.elapsed();
            let t = Instant::now();
            let json = serde_json::to_string(&list)?;
            let serialized = t.elapsed();
            println!(
                "{} #{round}: projection {projected:.1?}, index {indexed:.1?}, render {drawn:.1?} \
                 ({} items, {} glyphs), json {serialized:.1?} ({} kB), {} objects",
                summary.name,
                list.items.len(),
                list.glyphs.len(),
                json.len() / 1024,
                index.objects.len(),
            );
        }
    }
    Ok(())
}
