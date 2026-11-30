/**
 * Tautan explorer jaringan lain (DEC-48, `spesifikasi-docker-v0.1.md` Bagian "Public hostname"): setiap jaringan
 * punya deployment sendiri (satu build = satu jaringan, DEC-26/28 — tanpa CORS lintas asal untuk API utama), jadi
 * beralih jaringan di switcher header berarti pindah ke SUBDOMAIN LAIN, bukan memilih origin API di app yang sama.
 *
 * `TESTNET_EXPLORER_URL` sudah benar menuju rilis publik testnet, tapi rute Cloudflare untuk subdomain itu BELUM
 * dipasang saat baris ini ditulis (lihat RENCANA_TESTNET.md, S3 "Domain dan HTTPS") — tautan tetap ditambahkan
 * sekarang (per keputusan pencipta 30 November 2026) dan otomatis aktif begitu rute dipasang, tanpa kode baru.
 *
 * Mainnet TIDAK punya entri di sini: belum ada deployment mainnet sama sekali (belum diluncurkan), jadi tautan
 * "Mainnet" di switcher mengarah ke [`routes.mainnetLocked`] (halaman internal `/mainnet-segera/`), bukan ke sini.
 */
export const REGTEST_EXPLORER_URL = 'https://demo-explorer.zevrigo.online/';
export const TESTNET_EXPLORER_URL = 'https://testnet-explorer.zevrigo.online/';
