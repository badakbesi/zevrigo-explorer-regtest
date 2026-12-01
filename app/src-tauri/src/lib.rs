//! Aplikasi Zevrigo Explorer untuk Windows dan Android (TSK-M69, RENCANA_T11, pencipta 20 November 2026: cara A).
//!
//! Satu jendela Tauri 2 yang membuka explorer publik [`EXPLORER_URL`] (program MOD-14 di VPS, data dari jaringan demo regtest).
//! Aplikasi tidak menyimpan dan tidak mengirim data sendiri, dan tidak punya perintah IPC: halaman explorer adalah halaman web
//! biasa tanpa akses ke perangkat (tanpa capabilities). Jendela hanya boleh berpindah ke halaman di salah satu origin explorer
//! resmi yang terdaftar di [`EXPLORER_HOSTS`] ([`allowed_url`]) -- regtest (bawaan saat dibuka) DAN testnet, karena switcher
//! jaringan di halaman explorer (header, 30 Nov 2026) menautkan ke subdomain testnet sebagai deployment terpisah
//! (RENCANA_EXPLORER_MULTI_NETWORK.md). Sebelum perbaikan ini (TSK-M69b) switcher ke Testnet diam-diam diblokir -- jendela
//! tetap di halaman semula tanpa pesan galat. Tautan ke situs LAIN (bukan explorer resmi) tetap tidak dibuka.
//! Tanpa internet, jendela menampilkan halaman galat WebView.
//!
//! - Desktop: program `zevrigo-explorer-app` (`main.rs`) memanggil [`try_run`].
//! - Android: titik masuk aplikasi adalah [`run`] (atribut `tauri::mobile_entry_point`).

#![forbid(unsafe_code)]

/// Host explorer publik yang diizinkan (`SUMBER_RESMI.md` repo inti, domain resmi `zevrigo.online`, DEC-42): regtest
/// (jendela dibuka di sini, [`EXPLORER_URL`]) dan testnet (tujuan switcher jaringan). Mainnet belum punya deployment,
/// jadi tidak ada di daftar ini -- switcher mainnet mengarah ke halaman internal `/mainnet-segera/`, origin yang sama.
pub const EXPLORER_HOSTS: &[&str] = &[
    "demo-explorer.zevrigo.online",
    "testnet-explorer.zevrigo.online",
];

/// Halaman awal jendela, sama dengan `app.windows[0].url` di `tauri.conf.json`.
pub const EXPLORER_URL: &str = "https://demo-explorer.zevrigo.online/";

/// Apakah jendela boleh membuka `url`: hanya `https` ke salah satu [`EXPLORER_HOSTS`] di port bawaan, tanpa nama pengguna
/// atau password di tautan. Navigasi lain (situs lain, `http`, skema lain) ditolak dan jendela tetap di halaman sekarang.
#[must_use]
pub fn allowed_url(url: &tauri::Url) -> bool {
    url.scheme() == "https"
        && url
            .host_str()
            .is_some_and(|host| EXPLORER_HOSTS.contains(&host))
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
}

/// Menjalankan aplikasi sampai jendelanya ditutup.
///
/// # Errors
///
/// [`tauri::Error`] jika jendela utama tidak ada di konfigurasi, atau jendela dan WebView gagal dibuat.
pub fn try_run() -> Result<(), tauri::Error> {
    tauri::Builder::default()
        .setup(setup)
        .run(tauri::generate_context!())
}

/// Titik masuk aplikasi Android (dan pemanggilan dari desktop tanpa kode keluar): seperti [`try_run`], galat dicatat ke
/// stderr (logcat di Android).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(error) = try_run() {
        eprintln!("zevrigo-explorer-app: {error}");
    }
}

/// Membuat jendela utama dari `tauri.conf.json` (`create: false`) dengan pemeriksa navigasi [`allowed_url`].
fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let config = app
        .config()
        .app
        .windows
        .first()
        .cloned()
        .ok_or("jendela utama tidak ada di tauri.conf.json")?;
    tauri::WebviewWindowBuilder::from_config(app.handle(), &config)?
        .on_navigation(allowed_url)
        .build()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{EXPLORER_HOSTS, EXPLORER_URL, allowed_url};

    fn allowed(text: &str) -> bool {
        allowed_url(&tauri::Url::parse(text).unwrap())
    }

    #[test]
    fn only_https_explorer_origin_is_allowed() {
        for ok in [
            EXPLORER_URL,
            "https://demo-explorer.zevrigo.online/tx/?id=abab",
            "https://demo-explorer.zevrigo.online:443/faucet/",
            "https://DEMO-EXPLORER.zevrigo.online/block/?h=1",
            "https://testnet-explorer.zevrigo.online/",
            "https://testnet-explorer.zevrigo.online/mainnet-segera/",
            "https://TESTNET-EXPLORER.zevrigo.online/faucet/",
        ] {
            assert!(allowed(ok), "{ok}");
        }
        for bad in [
            "http://demo-explorer.zevrigo.online/",
            "https://demo-explorer.zevrigo.online:8443/",
            "https://demo-faucet.zevrigo.online/api/v1/faucet",
            "https://zevrigo.online/",
            "https://demo-explorer.zevrigo.online.example.com/",
            "https://example.com/demo-explorer.zevrigo.online",
            "https://user@demo-explorer.zevrigo.online/",
            "https://user:rahasia@demo-explorer.zevrigo.online/",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "data:text/html,halo",
        ] {
            assert!(!allowed(bad), "{bad}");
        }
    }

    #[test]
    fn config_opens_explorer_window_created_by_setup() {
        let config = include_str!("../tauri.conf.json");
        assert!(
            EXPLORER_HOSTS
                .iter()
                .any(|host| EXPLORER_URL.contains(host))
        );
        assert!(
            config.contains(&format!("\"url\": \"{EXPLORER_URL}\"")),
            "{config}"
        );
        assert!(config.contains("\"create\": false"), "{config}");
        assert!(
            config.contains("\"identifier\": \"com.zevrigo.explorer\""),
            "{config}"
        );
    }
}
