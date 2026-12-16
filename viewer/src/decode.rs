//! Decode the archive's triangle meshes without welding away defects.
use agg_view3d::TriangleMesh;
use std::io::{Cursor, Read};

type Point = [f32; 3];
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

pub fn mesh(format: &str, bytes: &[u8]) -> Result<TriangleMesh> {
    let vertices = match format {
        "stl" => stl(bytes),
        "obj" | "off" => indexed(format, bytes),
        "ply" => ply(bytes),
        _ => None,
    }
    .ok_or_else(|| format!("Invalid {format} data"))?;
    TriangleMesh::new(vertices).map_err(str::to_owned)
}

fn point(bytes: &[u8; 12]) -> Point {
    std::array::from_fn(|i| f32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap()))
}

fn xyz<'a>(mut it: impl Iterator<Item = &'a str>) -> Option<Point> {
    Some([
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
    ])
}

fn stl(bytes: &[u8]) -> Option<Vec<Point>> {
    if bytes.len() >= 84 {
        let declared = u32::from_le_bytes(bytes[80..84].try_into().ok()?) as usize;
        let complete = (bytes.len() - 84) / 50;
        // Some binary STLs start with "solid", or lack the last declared record.
        if declared.abs_diff(complete) <= 1 || !bytes.trim_ascii_start().starts_with(b"solid") {
            let mut points = Vec::with_capacity(complete * 3);
            for face in bytes[84..].as_chunks::<50>().0 {
                for p in face[12..48].as_chunks::<12>().0 {
                    points.push(point(p));
                }
            }
            return Some(points);
        }
    }
    std::str::from_utf8(bytes)
        .ok()?
        .lines()
        .filter_map(|line| {
            let mut it = line.split_ascii_whitespace();
            (it.next()? == "vertex").then(|| xyz(it))
        })
        .collect()
}

fn fan(
    points: &[Point],
    indices: impl Iterator<Item = Option<usize>>,
    out: &mut Vec<Point>,
) -> Option<()> {
    let mut verts = indices.map(|i| points.get(i?).copied());
    let first = verts.next()??;
    let mut prev = verts.next()??;
    for next in verts {
        let p = next?;
        out.extend([first, prev, p]);
        prev = p;
    }
    Some(())
}

fn indexed(format: &str, bytes: &[u8]) -> Option<Vec<Point>> {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = text
        .lines()
        .map(|s| s.split('#').next().unwrap().trim())
        .filter(|s| !s.is_empty());
    let mut points = Vec::new();
    let mut out = Vec::new();
    if format == "off" {
        let header = lines.next()?.strip_prefix("OFF")?.trim();
        let counts = if header.is_empty() {
            lines.next()?
        } else {
            header
        };
        let mut counts = counts.split_ascii_whitespace();
        let n: usize = counts.next()?.parse().ok()?;
        let f: usize = counts.next()?.parse().ok()?;
        for _ in 0..n {
            points.push(xyz(lines.next()?.split_ascii_whitespace())?);
        }
        for _ in 0..f {
            let mut it = lines.next()?.split_ascii_whitespace();
            let count = it.next()?.parse().ok()?;
            fan(&points, it.take(count).map(|s| s.parse().ok()), &mut out)?;
        }
    } else {
        for line in lines {
            let mut it = line.split_ascii_whitespace();
            match it.next()? {
                "v" => points.push(xyz(it)?),
                "f" => fan(
                    &points,
                    it.map(|s| {
                        let i: isize = s.split('/').next()?.parse().ok()?;
                        if i < 0 {
                            points.len().checked_add_signed(i)
                        } else {
                            (i as usize).checked_sub(1)
                        }
                    }),
                    &mut out,
                )?,
                _ => {}
            }
        }
    }
    Some(out)
}

// The sole PLY (73612) has little-endian float XYZ and uchar/int face lists.
fn ply(bytes: &[u8]) -> Option<Vec<Point>> {
    let header_len = bytes.windows(10).position(|w| w == b"end_header")? + 10;
    let header = std::str::from_utf8(&bytes[..header_len]).ok()?;
    if !header.contains("format binary_little_endian") {
        return None;
    }
    let count = |kind: &str| {
        header
            .lines()
            .find_map(|l| l.strip_prefix(kind))?
            .parse::<usize>()
            .ok()
    };
    let n = count("element vertex ")?;
    let f = count("element face ")?;
    let rest = bytes[header_len..]
        .strip_prefix(b"\r")
        .unwrap_or(&bytes[header_len..])
        .strip_prefix(b"\n")?;
    let (coords, mut data) = rest.split_at_checked(n.checked_mul(12)?)?;
    let points: Vec<_> = coords.as_chunks::<12>().0.iter().map(point).collect();
    let mut out = Vec::new();
    for _ in 0..f {
        let (&n, tail) = data.split_first()?;
        let (face, next) = tail.split_at_checked(n as usize * 4)?;
        fan(
            &points,
            face.as_chunks::<4>()
                .0
                .iter()
                .map(|&b| Some(u32::from_le_bytes(b) as usize)),
            &mut out,
        )?;
        data = next;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_binary_and_truncated_stl() {
        let ascii = b"solid sample\nvertex 0 0 0\nvertex 0 1 0\nvertex 1 0 0\nendsolid";
        assert_eq!(mesh("stl", ascii).unwrap().triangles(), 1);
        let mut bytes = vec![0; 134];
        bytes[..5].copy_from_slice(b"solid");
        bytes[80] = 2;
        bytes[108..112].copy_from_slice(&1f32.to_le_bytes());
        bytes[124..128].copy_from_slice(&1f32.to_le_bytes());
        assert_eq!(mesh("stl", &bytes).unwrap().triangles(), 1);
    }

    #[test]
    fn indexed_faces() {
        let obj = b"v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf -4/1 -3/2 -2/3 -1/4";
        assert_eq!(mesh("obj", obj).unwrap().triangles(), 2);
        assert!(mesh("obj", b"f 1 2 3").is_err());
        assert_eq!(
            mesh("off", b"OFF\n3 1 0\n0 0 0\n1 0 0\n1 1 0\n3 0 1 2")
                .unwrap()
                .triangles(),
            1
        );
    }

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
