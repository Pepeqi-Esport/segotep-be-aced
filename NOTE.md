# Rules
1. Gunakan kode yang beginer / newbie friendly, jangan terlalu sulit untuk dipahami
2. Untuk conditional usahakan gunakan if else bracket, jangan gunakan ternary operator

# Folder Structure

```text
.
├── assets/
│   ├── images/                     # Berisi image untuk project (penamaan sesuai modul, contoh: logo.png)
│   └── markdown/                   # Berisi aset media yang digunakan pada markdown (image, video, dll.)
│
└── src/
    ├── app/
    │   ├── api/                    # Koneksi ke API eksternal (akhiran _api, contoh: youtube_api + mod)
    │   ├── controllers/            # Controller untuk RESTFULL API yang dibuat (akhiran _controller, contoh: user_controller + mod)
    │   ├── helpers/                # Helper functions (akhiran _helper, contoh: formatter_helper + mod)
    │   ├── jobs/                   # Queue jobs (akhiran _job, contoh: prune_job + mod)
    │   ├── mails/                  # Mail templates & handlers (akhiran _mail, contoh: welcome_mail + mod)
    │   ├── middlewares/            # HTTP/App middlewares (akhiran _middleware, contoh: user_middleware + mod)
    │   ├── models/                 # Models dari databse (akhiran _model, contoh: user_model + mod)
    │   ├── schedules/              # Cron schedules (akhiran _schedule, contoh: prune_schedule + mod)
    │   ├── states/                 # Logika utama desktop (egui) seperti state management di flutter (akhiran _state, contoh: user_state + mod)
    │   ├── services/               # Logika bisnis utama untuk RESTFULL API yang dibuat (akhiran _service, contoh: user_service + mod)
    │   ├── utils/                  # Utilitas & konfigurasi tambahan package, dibungkus folder modul (contoh: audio/spectrum + mod)
    │   └── validations/            # Validasi input RESTFULL API yang dibuat (akhiran _validation, contoh: user_validation + mod)
    │
    ├── config/                     # Konfigurasi aplikasi seperti database, s3, dll. (penamaan sesuai modul, contoh: database + mod)
    │
    ├── docs/
    │   ├── specs/                  # Dokumentasi spesifikasi RESTFULL API yang dibuat: deskripsi, payload, response (contoh: user_api_spec.md)
    │
    ├── locale/                     # File translasi multi-bahasa format JSON (contoh: id.json, en.json)
    │
    ├── routes/                     # Definisi routing API (akhiran _route, contoh: user_api_route + mod)
    │
    └── views/
        ├── components/             # Komponen UI reusable seperti button, input, dll. (+ mod)
        ├── layouts/                # Layout aplikasi, layout utama wajib bernama main (+ mod)
        └── pages/                  # Halaman aplikasi dibungkus folder modul (akhiran _page, contoh: product/index_page + mod)
```

# RESTFULL API Flow
- Berawal dari folder routes yang akan call ke controller
- Di controller akan call ke validation
- Setelah validation selesai akan return ke controller, jika validation gagal maka return response error dengan status 422

```json
{
  "status": false,
  "message": "{error_message}",
}
```

- Jika validation sukses maka akan call ke service
- Setelah service selesai akan return ke controller
- Jika service sukses maka akan return response success dengan status 200

```json
{
  "status": true,
  "message": "{success_message}",
  "data": {data}
}
```

- Jika service gagal maka akan return response error dengan status 422

```json
{
  "status": false,
  "message": "{error_message}",
}
```

# Latest Porting

### Bug Fixes
- **Windows titlebar ganda / Windhawk** — mencegah tombol titlebar Windows muncul dua kali saat memakai Windhawk.
- **Made for Kids playback** — fallback ke iOS Producer agar lagu Made for Kids bisa diputar tanpa error "not available".
- **Animated covers salah album** — memastikan animated cover hanya diambil dari album lagu itu sendiri, bukan album lain dari artis yang sama.
- **Shortcut `L` di Now Playing** — menyamakan perilaku `L` dengan tombol Lyrics (switch Lyrics ↔ Art tanpa menutup Now Playing/fullscreen).
- **Hapus Musixmatch** — Musixmatch dihapus dari daftar sumber aktif & Settings karena API-nya sudah mati (lirik Musixmatch yang sudah tersimpan offline di file unduhan tetap bisa dibaca).
- **Lyrics retiming untuk versi slowed/sped-up** — otomatis mengambil lirik LRCLib versi asli dan menyinkronkannya ke durasi lagu (*Timed from the original*).
- **Downloads `.m4a` Windows Media Player fix** — merapikan MP4 terfragmentasi (DASH) menjadi `.m4a` polos agar bisa diputar di Windows Media Player & menampilkan bitrate di Explorer (file lama otomatis dirapikan di background).
- **Offline cover fallback dari tag file** — lagu unduhan yang cover-nya gagal dimuat (saat offline) otomatis menampilkan cover yang tertanam di filenya (`song-cover://`).
- **Downloads `.m4a` / `.opus` fixes** — perbaikan format Opus, metadata, dan kestabilan unduhan.

### Fitur / Peningkatan
- **Windows RTSS overlay opt-out** — toggle di Settings › Advanced untuk menonaktifkan hook RivaTuner Statistics Server.
- **Windows auto-start saat login** — opsi buka otomatis saat masuk Windows (*In a window* / *Minimized* / *In the tray*) via Registry `HKCU\...\Run`.
- **Reverb** — efek Reverb (*Room* / *Hall* / *Big hall*) di Settings & popup player bar.
- **Ikon tombol Speed di player bar** — ikon `sliders-horizontal` yang menyala saat speed/pitch/reverb diubah, beserta detail di tooltip.
- **Shortcut `Q` untuk Queue** — tombol `Q` untuk buka/tutup antrean.
- **Highlight playlist aktif di Sidebar** — nama playlist yang sedang diputar diberi warna aksen.
- **Link dengan timestamp `?t=90` / `&t=1m30s`** — membuka tautan YouTube/YTM langsung mulai di detik yang ditentukan.
- **NetEase Cloud Music + terjemahan Mandarin & pencarian** — dukungan lirik kata-per-kata (YRC), baris, terjemahan Mandarin & romanisasi dari NetEase (default mati, bisa diaktifkan di Settings › Lyrics sources).
- **Chromecast** — casting audio ke perangkat Chromecast di jaringan lokal.
- **Now Playing: tab Related** — tab lagu/album terkait di layar Now Playing.
- **Playlists & Albums** — Play next & Add to queue, Radio, tanda centang di Add to playlist.
- **Search** — tombol Load more, menu klik kanan, search bar di tengah.
- **Songs / Artists / Library** — Song info credits, Go to album, Artist Load more, tombol Play/Shuffle di Library.
- **UI & Navigasi** — menu `⋮` di Mini player, drag lebar Sidebar, link album & area grab di Player bar, middle-click autoscroll, opsi antrean Jam.
- **Finalisasi** — update `FORK.md` ke `Release: 0.4.1`, bersihkan sisa `src/app/services/`, dan verifikasi full `cargo test`.