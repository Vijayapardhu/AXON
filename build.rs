#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use resvg::{tiny_skia, usvg};
    use std::{env, fs, path::PathBuf};

    println!("cargo:rerun-if-changed=assets/axon.svg");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let tree = usvg::Tree::from_data(include_bytes!("assets/axon.svg"), &Default::default())?;
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128, 256];
    // ICO directory followed by one PNG per DPI size. A zero dimension denotes 256.
    let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut data = Vec::new();
    for size in sizes {
        let mut image = tiny_skia::Pixmap::new(size, size).unwrap();
        let scale = size as f32 / tree.size().width();
        resvg::render(
            &tree,
            tiny_skia::Transform::from_scale(scale, scale),
            &mut image.as_mut(),
        );
        let png = image.encode_png()?;
        let offset = 6 + sizes.len() * 16 + data.len();
        ico.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((png.len() as u32).to_le_bytes());
        ico.extend((offset as u32).to_le_bytes());
        data.extend(png);
    }
    ico.extend(data);
    fs::write(out.join("axon.ico"), ico)?;
    // GPUI loads the application icon from resource 1.
    let rc = out.join("axon.rc");
    fs::write(&rc, "1 ICON \"axon.ico\"\n")?;
    embed_resource::compile(&rc, embed_resource::ParamsIncludeDirs([out.as_path()]))
        .manifest_required()?;
    Ok(())
}
