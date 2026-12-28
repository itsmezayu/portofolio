# Shahzada Hartanto

English and Indonesian portfolio built with Zola 0.23.6. The site reads Markdown at build time. Rust and Axum power a separate editing endpoint. Public content, language links, screenshots, the CV and contacts remain available without JavaScript.

## Local development

Use stable Rust with Cargo and PowerShell 7 on Windows. Run these commands from the project root.

```powershell
./scripts/install.ps1
./.tools/zola.exe check --skip-external-links
./.tools/zola.exe build
cargo test --locked
cargo run --locked --bin editor -- --local
```

The installer verifies the checksum of the Windows x64 Zola release. On other platforms, put Zola 0.23.6 on PATH and use `zola build` in place of the Windows command.

- [English](http://127.0.0.1:8090/) and [Indonesian](http://127.0.0.1:8090/id/) share the same templates.
- Open [Portfolio Studio](http://127.0.0.1:8090/admin/) and enter the key in `%LOCALAPPDATA%\ZayuPortfolio\editor-key.txt` on Windows or `~/ZayuPortfolio/editor-key.txt` on Unix. The first local run generates it. Keep that file private.
- Choose a language and page, edit the fields and check the summary preview. Save updates one source document and rebuilds the local site. The other language is independent. Use View website to check the full page.
- Local saves stay on disk until you commit and push. Restart the local server after changing Rust code. For template or CSS edits, run Zola again. Only serve the generated `public` folder as static content.
- The CTA takes a label and a destination. Use `#proyek`, `#tentang`, `#kontak` or an HTTPS link. The screenshot picker selects existing WebP assets. Uploading new media and creating new project routes require source edits.

## Content and design

- `content/_index.md` and `content/_index.id.md` hold the introductions, CTA, biography and contact text.
- `content/projects/` contains one Markdown file per project and language. Extra fields define the stack, featured placement and gallery. Keep both languages in sync when adding a slug. Add new editable slugs to `SLOTS` in `api/editor.rs` and the page selector in `static/admin/index.html`.
- `labels.json` holds translated interface labels. Profile URLs are in `zola.toml`. Header navigation and metadata are in `templates/base.html`.
- For screenshots, add a full WebP and a 640px `-sm.webp` variant to `static/images`, then update the gallery and `IMAGES` in the Rust endpoint. The phone pass is a single native-width WebP. Only use demo data.
- `static/site.js` controls the project filters, local clock, and gallery. `static/particles.js` renders a short cursor trail. The browser skips motion when reduced motion is enabled.
- Anton is bundled under the SIL Open Font License in `static/fonts/OFL.txt`. The portrait, project screenshots and résumé are personal portfolio materials.

## Vercel

Import the repository from GitHub with production branch `main`. The [Zola deployment guide](https://www.getzola.org/documentation/deployment/vercel/) uses `public` as the output directory. The [project configuration](https://vercel.com/docs/project-configuration/vercel-json) here calls `bash scripts/build.sh` to verify and run a pinned Zola release. Set `SITE_URL` to the canonical HTTPS site URL for production. The build defaults to the deployment-specific `VERCEL_URL` for previews.

The editor endpoint uses the [Vercel Rust runtime](https://vercel.com/docs/functions/runtimes/rust). Configure the following server-side environment variables for the production deployment only.

| Variable | Value |
| --- | --- |
| PORTFOLIO_ADMIN_KEY | A unique, randomly generated editor key of at least 32 ASCII characters |
| PORTFOLIO_REPO | Repository in owner/name form |
| PORTFOLIO_TOKEN | Fine-grained GitHub token with Contents read/write limited to this portfolio repository |

Keep keys out of Git and web assets. Only give the site editor key to a trusted owner. The GitHub token stays on the server. The hosted endpoint is inactive without configuration. It uses the [GitHub Contents API](https://docs.github.com/en/rest/repos/contents#create-or-update-file-contents) to check the file revision and save a single file to main. The integration needs permission to commit to main. A connected Vercel project then builds the new commit. Verify the deployment status before assuming an online edit went live. Pull changes before editing locally.

For a public repository, anything in a committed document, image or CV is public, including file history.
