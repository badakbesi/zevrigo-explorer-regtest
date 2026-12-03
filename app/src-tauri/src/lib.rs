//! Aplikasi Zevrigo Explorer REGTEST untuk Windows dan Android (TSK-M69, RENCANA_T11, pencipta 20 November 2026: cara
//! A; DIPISAH jadi aplikasi mandiri per jaringan 1 Des 2026 malam, atas instruksi pencipta -- "semua akan kita buat
//! terpisah").
//!
//! PERUBAHAN ARSITEKTUR 1 Des 2026 (Quick): switcher jaringan DIHAPUS.
//! Sebelumnya (0.1.2, TSK-M69b) satu aplikasi membuka explorer regtest ATAU testnet lewat switcher di halaman web
//! (RENCANA_EXPLORER_MULTI_NETWORK.md). Pencipta memutuskan setiap jaringan punya aplikasi Explorer SENDIRI,
//! identifier/nama/ikon berbeda, TANPA switcher -- lihat `ai_advisory_hub/TUJUAN_PEMISAHAN_JARINGAN.md`. Aplikasi
//! ini (varian REGTEST) HANYA membuka [`EXPLORER_URL`] (program MOD-14 di VPS, data dari jaringan demo regtest) dan
//! menolak navigasi ke host lain, TERMASUK testnet-explorer.zevrigo.online (sebelumnya diizinkan).
//!
//! Aplikasi tidak menyimpan dan tidak mengirim data sendiri, dan tidak punya perintah IPC: halaman explorer adalah
//! halaman web biasa tanpa akses ke perangkat (tanpa capabilities). Tautan ke situs LAIN (bukan explorer regtest
//! resmi) tidak dibuka. Tanpa internet, jendela menampilkan halaman galat WebView.
//!
//! - Desktop: program `zevrigo-explorer-app` (`main.rs`) memanggil [`try_run`].
//! - Android: titik masuk aplikasi adalah [`run`] (atribut `tauri::mobile_entry_point`).

#![forbid(unsafe_code)]

/// Host explorer publik yang diizinkan untuk varian REGTEST (`SUMBER_RESMI.md` repo inti, domain resmi
/// `zevrigo.online`, DEC-42). HANYA SATU host -- sejak pemisahan 1 Des 2026, aplikasi ini tidak lagi membuka
/// testnet-explorer.zevrigo.online (lihat varian terpisah di `zevrigo_lab/testnet/zevrigo-explorer-testnet/`).
pub const EXPLORER_HOSTS: &[&str] = &["zevrigo-regtest-explorer.zevrigo.online"];

/// Halaman awal jendela, sama dengan `app.windows[0].url` di `tauri.conf.json`.
pub const EXPLORER_URL: &str = "https://zevrigo-regtest-explorer.zevrigo.online/";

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
        eprintln!("zevrigo-explorer-app-regtest: {error}");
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
    fn only_https_regtest_explorer_origin_is_allowed() {
        for ok in [
            EXPLORER_URL,
            "https://zevrigo-regtest-explorer.zevrigo.online/tx/?id=abab",
            "https://zevrigo-regtest-explorer.zevrigo.online:443/faucet/",
            "https://ZEVRIGO-REGTEST-EXPLORER.zevrigo.online/block/?h=1",
        ] {
            assert!(allowed(ok), "{ok}");
        }
        for bad in [
            "http://zevrigo-regtest-explorer.zevrigo.online/",
            "https://zevrigo-regtest-explorer.zevrigo.online:8443/",
            "https://zevrigo-regtest-faucet.zevrigo.online/api/v1/faucet",
            "https://zevrigo.online/",
            // Sejak pemisahan 1 Des 2026: testnet BUKAN lagi host yang diizinkan di aplikasi regtest ini.
            "https://testnet-explorer.zevrigo.online/",
            "https://zevrigo-regtest-explorer.zevrigo.online.example.com/",
            "https://example.com/zevrigo-regtest-explorer.zevrigo.online",
            "https://user@zevrigo-regtest-explorer.zevrigo.online/",
            "https://user:rahasia@zevrigo-regtest-explorer.zevrigo.online/",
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
            config.contains("\"identifier\": \"com.zevrigo.explorer.regtest\""),
            "{config}"
        );
    }
}
