#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::io::Write;
    pub fn initial() -> Option<u32> {
        std::env::args().nth(1)?.parse().ok()
    }
    pub fn link(url: &str) {
        let _ = open::that_detached(url);
    }
    pub fn save(file: &str, bytes: &[u8]) -> Result<String, String> {
        let dir = dirs::download_dir()
            .or_else(dirs::home_dir)
            .ok_or("Cannot find Downloads")?;
        let path = dir.join(file);
        let mut out = std::fs::File::create_new(&path).map_err(|e| format!("{file}: {e}"))?;
        out.write_all(bytes).map_err(|e| e.to_string())?;
        Ok(format!("Saved {}", path.display()))
    }
    pub fn selection(_: u32) {}
    pub fn restore() -> Option<String> {
        None
    }
    pub fn remember(_: &str) {}
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::{window, Blob, HtmlAnchorElement, Url, UrlSearchParams};
    pub fn params() -> UrlSearchParams {
        UrlSearchParams::new_with_str(&window().unwrap().location().search().unwrap_or_default())
            .unwrap()
    }
    pub fn initial() -> Option<u32> {
        params().get("model")?.trim().parse().ok()
    }
    pub fn selection(id: u32) {
        let win = window().unwrap();
        let p = params();
        p.set("model", &id.to_string());
        let url = format!(
            "?{}{}",
            String::from(p.to_string()),
            win.location().hash().unwrap_or_default()
        );
        if let Ok(history) = win.history() {
            let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&url));
        }
    }
    pub fn link(url: &str) {
        let _ = window()
            .unwrap()
            .open_with_url_and_target_and_features(url, "_blank", "noopener");
    }
    pub fn save(file: &str, bytes: &[u8]) -> Result<String, String> {
        let doc = window().unwrap().document().ok_or("Document unavailable")?;
        let a: HtmlAnchorElement = doc
            .create_element("a")
            .map_err(|_| "Download unavailable")?
            .unchecked_into();
        let data = js_sys::Array::new();
        data.push(&js_sys::Uint8Array::from(bytes));
        let blob = Blob::new_with_u8_array_sequence(&data).map_err(|_| "Download unavailable")?;
        let url = Url::create_object_url_with_blob(&blob).map_err(|_| "Download unavailable")?;
        a.set_href(&url);
        a.set_download(file);
        a.click();
        let _ = Url::revoke_object_url(&url);
        Ok(format!("Downloading {file}"))
    }
    const KEY: &str = "Thingi10K.viewer.query";
    pub fn restore() -> Option<String> {
        window()?.local_storage().ok()??.get_item(KEY).ok()?
    }
    pub fn remember(json: &str) {
        if let Ok(Some(storage)) = window().unwrap().local_storage() {
            let _ = storage.set_item(KEY, json);
        }
    }
}
#[cfg(target_arch = "wasm32")]
pub use browser::*;
#[cfg(not(target_arch = "wasm32"))]
pub use native::*;
