# Shahzada Hartanto — Portfolio & Studio

[English](https://shahzada-hartanto.vercel.app/) · [Bahasa Indonesia](https://shahzada-hartanto.vercel.app/id/) · [Studio](https://shahzada-hartanto.vercel.app/admin/)

A bilingual portfolio rendered in Rust with Axum on Vercel. Supabase provides Postgres, Auth and Storage. Each project has one record, two language variants and a shared media gallery. Studio offers optional English-to-Indonesian translation review with MyMemory. Public pages are rendered without a translation service.

## Start locally

Install [stable Rust](https://rustup.rs/) with edition 2024 support. Copy the example only on first setup and configure an isolated Supabase environment using the [setup guide](docs/PANDUAN.md#menjalankan-situs-lokal). This repository includes an incremental ordering migration, not a full production database dump.

```powershell
if (!(Test-Path .env.local)) { Copy-Item .env.example .env.local }
# Set the four values before starting the app.
cargo test --locked
cargo run --locked --bin app -- --local
```

Open [local home](http://127.0.0.1:8090/) or [local Studio](http://127.0.0.1:8090/admin/). To try the admin workflow without an account or database, stop the local server and run the [isolated browser tests](docs/PANDUAN.md#pengujian).

## Documentation

- [Panduan teknis & operasional](docs/PANDUAN.md) covers stack, configuration, database, APIs, CMS workflow, translation, sessions, analytics, testing, deployment, recovery and troubleshooting.
- [Keputusan arsitektur](docs/ADR-001-axum.md) compares the current implementation with Laravel Rust and describes how to evaluate a future migration.

## Credits

Anton is bundled under the [SIL Open Font License](static/fonts/OFL.txt). Portraits, logos, project screenshots and résumé are personal portfolio materials.
