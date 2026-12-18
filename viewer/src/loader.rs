use crate::{catalog::Model, decode};
use agg_view3d::TriangleMesh;
use std::sync::{
    mpsc::{self, Receiver, Sender},
    Arc, Weak,
};

pub const CDN: &str = "https://cdn.jsdelivr.net/gh/larsbrubaker";
pub struct Loaded {
    pub raw: Vec<u8>,
    pub mesh: Result<TriangleMesh, String>,
}

type Reply = Result<Loaded, String>;

/// A new selection drops the receiver and cancellation token, so an
/// out-of-order response can never replace the current mesh.
pub struct Pending {
    pub rx: Receiver<Reply>,
    _alive: Arc<()>,
}

pub fn start(model: Model) -> Pending {
    let (tx, rx) = mpsc::channel();
    let alive = Arc::new(());
    let token = Arc::downgrade(&alive);
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(move || finish(tx, load(&model, &token), &model, &token));
    #[cfg(target_arch = "wasm32")]
    wasm_bindgen_futures::spawn_local(async move {
        finish(tx, load(&model, &token).await, &model, &token);
    });
    Pending { rx, _alive: alive }
}

fn finish(tx: Sender<Reply>, result: Result<Vec<u8>, String>, model: &Model, token: &Weak<()>) {
    if token.upgrade().is_none() {
        return;
    }
    let reply = result.map(|raw| Loaded {
        mesh: agg_view3d::decode_mesh(&model.format, &raw),
        raw,
    });
    if tx.send(reply).is_ok() {
        agg_gui::animation::signal_async_state_change();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn load(m: &Model, token: &Weak<()>) -> Result<Vec<u8>, String> {
    use std::{io::Read, path::PathBuf, time::Duration};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let base = std::env::var("THINGI10K_CDN").unwrap_or_else(|_| CDN.into());
    let mut raw = Vec::new();
    for file in m.archives() {
        if token.upgrade().is_none() {
            return Err("Cancelled".into());
        }
        let local = root.join(format!("meshes/Thingi10K-meshes-{}/meshes/{file}", m.repo));
        let cache = root.join("mesh-cache").join(&file);
        let archive = if let Ok(data) = std::fs::read(local).or_else(|_| std::fs::read(cache)) {
            data
        } else {
            let mut bytes = Vec::new();
            ureq::get(&m.url(&base, &file))
                .timeout(Duration::from_secs(45))
                .call()
                .map_err(|e| e.to_string())?
                .into_reader()
                .take(32 * 1024 * 1024)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            bytes
        };
        decode::append_archive(archive, &mut raw)?;
    }
    Ok(raw)
}

#[cfg(target_arch = "wasm32")]
async fn load(m: &Model, token: &Weak<()>) -> Result<Vec<u8>, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let window = web_sys::window().unwrap();
    let base = crate::platform::params()
        .get("cdn")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| CDN.into());
    let mut raw = Vec::new();
    for file in m.archives() {
        if token.upgrade().is_none() {
            return Err("Cancelled".into());
        }
        let resp: web_sys::Response = JsFuture::from(window.fetch_with_str(&m.url(&base, &file)))
            .await
            .map_err(|_| "Cannot reach the mesh archive")?
            .unchecked_into();
        if !resp.ok() {
            return Err(format!("Mesh archive returned HTTP {}", resp.status()));
        }
        let buf = JsFuture::from(resp.array_buffer().map_err(|_| "Invalid response")?)
            .await
            .map_err(|_| "Download interrupted")?;
        if token.upgrade().is_none() {
            return Err("Cancelled".into());
        }
        decode::append_archive(js_sys::Uint8Array::new(&buf).to_vec(), &mut raw)?;
    }
    Ok(raw)
}
