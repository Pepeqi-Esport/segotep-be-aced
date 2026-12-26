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
        ├── partials/               # Bagian tampilan halaman aplikasi (+ mod)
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