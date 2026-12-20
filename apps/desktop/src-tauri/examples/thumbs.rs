//! Renders each template's dashboard thumbnail to a folder, to look at:
//! `cargo run -p sandbox-desktop --example thumbs -- OUT_DIR`.

use sandbox_chem::Tables;
use sandbox_desktop_lib::thumbs::Thumbs;
use std::sync::Arc;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let t = Thumbs::new(Arc::new(Tables::builtin().expect("tables")));
    for (id, craft) in sandbox_parts::kit::templates() {
        let png = t.render(craft).expect("a GPU");
        let path = std::path::Path::new(&out).join(format!("{id}.png"));
        std::fs::write(&path, png).expect("write");
        println!("{}", path.display());
    }
}
