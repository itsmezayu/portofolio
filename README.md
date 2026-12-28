# Shahzada Hartanto — Personal Portfolio

Source code for the personal web development portfolio of **Shahzada Hartanto**, live at [shahzada-hartanto.vercel.app](https://shahzada-hartanto.vercel.app).

## Overview

A fast, bilingual (**English** and **Bahasa Indonesia**) portfolio engineered with **Rust (Axum)** for server-side HTML rendering and API handling, deployed on **Vercel** with a managed PostgreSQL backend for dynamic content and contact inquiries.

### Key Characteristics

- **Server-Side Rendered in Rust** — Full semantic HTML, Open Graph metadata, `hreflang` alternates, and dynamic sitemaps rendered natively in Rust. Public content remains accessible with JavaScript disabled.
- **Lightweight Editorial Motion** — GPU-composited CSS transitions (`transform`, `opacity`, `scaleX`), scroll-triggered reveals via `IntersectionObserver`, and full `prefers-reduced-motion` support with minimal client-side JavaScript.
- **Bilingual Routing** — English served at `/` and Bahasa Indonesia at `/id/`, sharing a unified renderer and responsive WebP media pipeline.
- **Database-Backed Content** — Projects, site copy, media assets, and contact messages are stored externally rather than hardcoded in static files.

## Project Structure

```text
├── api/
│   └── app.rs          # Serverless & local Axum HTTP entrypoint
├── src/
│   ├── api.rs          # JSON & form API handlers
│   ├── db.rs           # Database & storage HTTP client
│   ├── models.rs       # Domain models and locale helpers
│   └── render.rs       # HTML & XML server-side renderer
├── static/
│   ├── fonts/          # Self-hosted Anton WOFF2 (SIL OFL)
│   ├── images/         # Optimized WebP project visuals
│   ├── style.css       # Design system & motion primitives
│   ├── site.js         # Progressive interactions & lightbox viewer
│   └── particles.js    # Idle-sleeping hero pointer wake
├── Cargo.toml
└── vercel.json
```

## Local Development

Requires a recent stable [Rust toolchain](https://rustup.rs/).

1. Configure your environment variables in `.env.local` (ignored by Git):

   ```env
   SUPABASE_URL=https://your-project.supabase.co
   SUPABASE_PUBLISHABLE_KEY=your-publishable-key
   SITE_URL=http://127.0.0.1:8090
   ```

2. Run the unit tests and start the local server:

   ```bash
   cargo test
   cargo run --bin app -- --local
   ```

3. Preview locally at `http://127.0.0.1:8090/` (EN) and `http://127.0.0.1:8090/id/` (ID).

## Credits & Usage

- **Typography**: `Anton` bundled under the SIL Open Font License (`static/fonts/OFL.txt`).
- **Assets**: Portrait photography, project screenshots, and résumé PDF are personal portfolio materials.
