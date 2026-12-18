# Thingi10K Browser

A searchable, filterable 3D model archive browser for the [Thingi10K dataset](https://ten-thousand-models.appspot.com) — 10,000 3D-printable models from Thingiverse, with mesh quality metadata.

[![Thingi10K Browser](docs/screenshot.png)](https://larsbrubaker.github.io/Thingi10K/)

## Support the Project

Thingi10K Browser is open-source and free to use, maintained in spare time as a labor of love. Friends James Smith and Dan Ruskin help out from time to time too.

If you find it useful, here are a few ways to help keep development going:

- **Star the repo:** Costs nothing and helps others find the project.
- **Report issues:** [Open an issue](https://github.com/larsbrubaker/Thingi10K/issues) for bugs or feature ideas.
- **Contribute:** PRs welcome — open an issue first to discuss larger changes.

**[▶ Live Demo](https://larsbrubaker.github.io/Thingi10K/)**

> Part of the [rust-apps](https://github.com/larsbrubaker/rust-apps) suite — a collection of Rust graphics and geometry libraries by Lars Brubaker.

---

## Desktop and web viewer

In [Rust Apps Launcher 0.1.7 or newer](https://github.com/larsbrubaker/Launcher/releases/latest),
open **Apps**, find Thingi10K and choose **Install**. If you use an older
Launcher, update it first. The same card also opens the web demo.

[Download the latest desktop release](https://github.com/larsbrubaker/Thingi10K/releases/latest)
for Windows x64 (setup or portable ZIP), macOS (Apple Silicon and Intel in a
single ZIP) or Linux x64 (tar.gz). Extract the portable archive before running
the app. On Linux run `./thingi10k-native` from the extracted directory.
The macOS app is ad-hoc signed and has not been notarized. The catalog is
built in and meshes download on demand. No Rust installation is needed.

Both desktop and web run the Rust app in [viewer](viewer), using the shared
[agg-view3d](https://github.com/larsbrubaker/agg-gui/tree/main/agg-view3d)
viewport with AGG's desktop and browser shells.

Search by name, model ID or Thing ID. Filter each quality flag with All,
Yes or No, enter a face count range, or sort by ID, Thing, name or faces.
Click the cube's faces, edges or corners to align the camera. The surrounding
buttons select rotate, pan or zoom. **Nav** or **N** toggles the overlay.
Drag to orbit, Shift-drag or right-drag to pan, and scroll to zoom. **F**
restores the fitted view and **W** toggles triangle edges. Use **Ortho**
to switch projection and **Free** for trackball rotation. **X-ray** shows the
inside of a model. **Peel** sorts transparent surfaces by depth. **Light**
and **AA** toggle CAD lighting and supersampling. Downloads preserve the original file, including
STL headers. The desktop app saves to Downloads without overwriting files.

## Running locally

Use sibling checkouts of Thingi10K, agg-gui, agg-rust and tess2-rust, as
in rust-apps. From the Thingi10K directory, run the following commands.

```bash
cargo run --manifest-path viewer/Cargo.toml --release
# Optionally start on a specific model
cargo run --manifest-path viewer/Cargo.toml --release -- 34783
cargo test --manifest-path viewer/Cargo.toml
```

Both builds embed `docs/data/models.json` (9,997 models). Rebuild after
regenerating the catalog. The desktop loader checks the source checkout's
`meshes/` submodules and `mesh-cache/` first, then fetches missing ZIPs
from jsDelivr. No dataset checkout is required. With the submodules present,
run `cargo test --manifest-path viewer/Cargo.toml -- --include-ignored`
to exercise all OBJ, OFF and PLY files plus single and multipart STL samples.

## Publishing desktop releases

The [release workflow](.github/workflows/release.yml) builds the standalone
`viewer/` workspace without checking out the mesh archives. Update the
version in `viewer/Cargo.toml` and its lockfile, commit the change, then push
the matching `v<version>` tag. The workflow publishes all four packages
together after all three platform builds pass. A manual run only produces
workflow artifacts. Keep the Windows uninstall GUID stable across versions.

## GitHub Pages

Set the Pages source to **GitHub Actions**. The [Pages workflow](.github/workflows/pages.yml)
tests the native app, builds the same crate for WebAssembly, and deploys
`docs/` including the generated `pkg/` directory on pushes to main.
The shared crate must be available in the sibling agg-gui repository first.
To reproduce the build from Thingi10K locally, run

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version 0.2.129
cd viewer
cargo build --locked --release --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir ../docs/pkg target/wasm32-unknown-unknown/release/thingi10k_native.wasm
cd ..
cargo run --bin thingi10k-browser
```

Open http://localhost:3000/?model=34783. A static HTTP server rooted at
`docs/` works too. The Axum server also retains the dataset API and ZIP
tools. To test another archive mirror use `?cdn=<base>` on the web or
`THINGI10K_CDN` on desktop. Mesh ZIPs are decompressed in Rust, with split
parts joined in numeric order before decoding.

### Mesh repos

| Repo | ID range | Models |
|------|----------|--------|
| [Thingi10K-meshes-1](https://github.com/larsbrubaker/Thingi10K-meshes-1) | 32 770 – 88 580 | 3 331 |
| [Thingi10K-meshes-2](https://github.com/larsbrubaker/Thingi10K-meshes-2) | 88 581 – 301 929 | 3 332 |
| [Thingi10K-meshes-3](https://github.com/larsbrubaker/Thingi10K-meshes-3) | 301 930 – 1 778 123 | 3 334 |

Each mesh is stored as a deflate-compressed zip (e.g. `32770.stl.zip`). The browser fetches and decompresses on demand — no files are pre-extracted.

## Regenerating static output

If you update the zip (e.g. replace a model), regenerate with:

```bash
cargo run --bin export_static
# Writes docs/data/models.json and mesh-export/meshes-{1,2,3}/
```

Then push `mesh-export/meshes-N/` to the corresponding mesh repo.

## The `weld_result` column

`docs/data/models.json` carries a `weld_result` field computed by
[manifold-rust](https://github.com/larsbrubaker/manifold-rust) itself — the
outcome of normalizing the mesh, welding coincident vertices, and importing
through the robust (non-manifold-tolerant) pipeline:

| Value | Meaning |
|-------|---------|
| `"manifold"` | Welds into a halfedge-pairable mesh the engine imports as manifold. Note this includes many models whose dataset flags say non-manifold: edges shared by 4+ triangles still pair into a consistent halfedge structure after exact welding. |
| `"nonmanifold"` | Imports only as triangle soup (closed and orientable, but not pairable). None of the closed ≤20k-face STL models fall here. |
| `"not_closed"` | Rejected — not geometrically closed even after welding |

The dataset's original `closed` / `edge_manifold` / `vertex_manifold` flags
were computed with different tolerances and regularly disagree with this
stricter pipeline, so consumers that feed meshes into manifold-rust (e.g. its
Boolean Gallery demo) should trust `weld_result`. Records without the field
(non-STL formats, very large meshes) have not been processed yet.

Populate or update it with:

```bash
cargo run --release --bin update_weld_status              # closed STL <= 20k faces
cargo run --release --bin update_weld_status -- --max-faces 100000
cargo run --release --bin update_weld_status -- --refresh # recompute existing
```

Meshes are fetched from the CDN and cached in `mesh-cache/` (gitignored);
progress saves every 100 models, so the run is interruptible and resumable.

## Dataset

**Thingi10K** — [ten-thousand-models.appspot.com](https://ten-thousand-models.appspot.com)  
10,000 models from Thingiverse with mesh quality annotations (closed, manifold, PWN, etc.).
