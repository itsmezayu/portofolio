# Shahzada Hartanto — Portfolio (Rust + Supabase)

Bilingual (English & Bahasa Indonesia) software engineering portfolio powered by **Rust (Axum)** on **Vercel Fluid Compute** and **Supabase** (Postgres + Auth + Storage).

## Why Rust + Supabase?

- **Zero GitHub/Vercel round-trip**: Content, projects, screenshots, CV PDF, and contact inbox live directly in Supabase. Saving in `/admin/` goes live immediately without committing to GitHub or waiting for Vercel rebuilds.
- **Native Rust SSR**: Full HTML is rendered server-side in Rust (`src/render.rs`) so SEO, Open Graph, and no-JS readability work natively, with Vercel CDN caching (`s-maxage=30, stale-while-revalidate=300`).
- **Lightweight editorial motion**: Pure GPU-composited CSS transitions (`transform`, `opacity`, `scaleX`) with bespoke easing curves, masked typography reveals, scroll-triggered hairlines, and full `prefers-reduced-motion` support.

## Local Development

1. Ensure `.env.local` contains your Supabase credentials:
   ```env
   SUPABASE_URL=https://<project-ref>.supabase.co
   SUPABASE_PUBLISHABLE_KEY=<sb_publishable_key>
   ADMIN_EMAIL=shahzada.sabih@gmail.com
   ```
2. Run tests and start the local Rust server:
   ```powershell
   cargo test
   cargo run --bin app -- --local
   ```
3. Open:
   - English: `http://127.0.0.1:8090/`
   - Indonesian: `http://127.0.0.1:8090/id/`
   - Studio CMS: `http://127.0.0.1:8090/admin/`

## Admin Studio Setup (Supabase Auth)

1. Open your Supabase Dashboard → **Authentication** → **Users** → **Add user**.
2. Create an account with `shahzada.sabih@gmail.com` and a strong password.
3. Under **Authentication** → **Sign In / Providers**, disable **Allow new users to sign up** so only your admin account exists.
4. Sign in at `/admin/` to create/edit/reorder projects, upload screenshots or CV PDFs to Supabase Storage, edit profile copy, and read incoming messages from `#contact`.

## Vercel Environment Variables

| Variable | Target | Purpose |
| --- | --- | --- |
| `SUPABASE_URL` | Production, Preview | Supabase project URL |
| `SUPABASE_PUBLISHABLE_KEY` | Production, Preview | Supabase publishable API key |
| `ADMIN_EMAIL` | Production, Preview | Allowed admin email for `/admin/` |
| `SITE_URL` | Production | Canonical site URL (e.g. `https://shahzada-hartanto.vercel.app`) |
