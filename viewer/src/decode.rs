//! Assemble Thingi10K's split archives before handing the bytes to agg-view3d.
use std::io::{Cursor, Read};

type Result<T> = std::result::Result<T, String>;

pub fn append_archive(bytes: Vec<u8>, raw: &mut Vec<u8>) -> Result<()> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let entry = zip.by_index(0).map_err(|e| e.to_string())?;
    // Largest catalog entry is ~160 MB, split into 15 MiB pieces.
    const LIMIT: u64 = 256 * 1024 * 1024;
    if entry.size() > LIMIT.saturating_sub(raw.len() as u64) {
        return Err("Mesh is too large".into());
    }
    entry
        .take(LIMIT + 1 - raw.len() as u64)
        .read_to_end(raw)
        .map_err(|e| e.to_string())?;
    if raw.len() as u64 > LIMIT {
        return Err("Mesh is too large".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use agg_view3d::decode_mesh as mesh;

    #[test]
    #[ignore = "requires local mesh submodules"]
    fn archive_samples() {
        for m in crate::catalog::models()
            .iter()
            .filter(|m| m.format != "stl" || matches!(m.id, 32770 | 45811))
        {
            let mut raw = Vec::new();
            for file in m.archives() {
                append_archive(
                    std::fs::read(format!(
                        "../meshes/Thingi10K-meshes-{}/meshes/{file}",
                        m.repo
                    ))
                    .unwrap(),
                    &mut raw,
                )
                .unwrap();
            }
            mesh(&m.format, &raw).unwrap_or_else(|e| panic!("{}: {e}", m.id));
        }
    }
}
