use crate::models::{Locale, Project, ProjectScreen, SiteSettings};
use std::collections::BTreeSet;
use std::fmt::Write;

struct Copy {
    home: &'static str,
    nav: &'static str,
    projects: &'static str,
    about: &'static str,
    contact: &'static str,
    skip: &'static str,
    top: &'static str,
    language: &'static str,
    selected: &'static str,
    work: &'static str,
    project_tag: &'static str,
    explore_project: &'static str,
    about_head: &'static str,
    about_em: &'static str,
    download_cv: &'static str,
    web_stack: &'static str,
    other_stack: &'static str,
    all_work: &'static str,
    back_to_work: &'static str,
    enlarge: &'static str,
    open_full: &'static str,
    flow_heading: &'static str,
    role_heading: &'static str,
    repo: &'static str,
    live: &'static str,
    missing: &'static str,
    return_home: &'static str,
    filter: &'static str,
    gallery: &'static str,
    close: &'static str,
    prev: &'static str,
    next: &'static str,
    photo_alt: &'static str,
    contact_eyebrow: &'static str,
    contact_or_write: &'static str,
    copy_email: &'static str,
    copied: &'static str,
    form_name: &'static str,
    form_name_ph: &'static str,
    form_email: &'static str,
    form_email_ph: &'static str,
    form_topic: &'static str,
    form_topics: [&'static str; 4],
    form_message: &'static str,
    form_message_ph: &'static str,
    form_send: &'static str,
    form_sending: &'static str,
    form_success: &'static str,
    form_error: &'static str,
    form_fine: &'static str,
    top_caption: &'static str,
    footer_line_1: &'static str,
    footer_line_2: &'static str,
    more_projects: &'static str,
    choose_slide: &'static str,
    slide_of: &'static str,
}

fn copy(locale: Locale) -> Copy {
    match locale {
        Locale::En => Copy {
            home: "Home",
            nav: "Main navigation",
            projects: "Work",
            about: "About",
            contact: "Contact",
            skip: "Skip to content",
            top: "Back to top",
            language: "Language",
            selected: "Selected",
            work: "Work",
            project_tag: "Project",
            explore_project: "Explore project",
            about_head: "About",
            about_em: "Me",
            download_cv: "Download CV (PDF)",
            web_stack: "Core Web Stack",
            other_stack: "Additional Languages",
            all_work: "All work",
            back_to_work: "Back to all work",
            enlarge: "Inspect full screen",
            open_full: "Full",
            flow_heading: "Architecture & Workflow",
            role_heading: "Role & Contributions",
            repo: "Source repository",
            live: "Live preview",
            missing: "Page not found",
            return_home: "Return to portfolio",
            filter: "Filter by technology",
            gallery: "Project gallery",
            close: "Close",
            prev: "Previous",
            next: "Next",
            photo_alt: "Editorial portrait of",
            contact_eyebrow: "(START A CONVERSATION)",
            contact_or_write: "Or write directly:",
            copy_email: "Copy",
            copied: "Copied",
            form_name: "Name",
            form_name_ph: "Your full name",
            form_email: "Email",
            form_email_ph: "you@company.com",
            form_topic: "Topic",
            form_topics: [
                "Web Development Project",
                "Engineering Role / Opportunity",
                "Technical Collaboration",
                "General Inquiry",
            ],
            form_message: "Message",
            form_message_ph: "Tell me a bit about your project, timeline, or role",
            form_send: "Send Message",
            form_sending: "Sending...",
            form_success: "Message delivered directly to my inbox. I'll respond shortly.",
            form_error: "Something went wrong. Please email me directly instead.",
            form_fine: "Sent directly to my private inbox. No spam, no middlemen.",
            top_caption: "Precision engineering, clean interfaces, zero unnecessary weight.",
            footer_line_1: "ENGINEERED IN SURABAYA,",
            footer_line_2: "BUILT FOR SPEED & CLARITY.",
            more_projects: "Additional projects",
            choose_slide: "Choose item",
            slide_of: "of",
        },
        Locale::Id => Copy {
            home: "Beranda",
            nav: "Navigasi utama",
            projects: "Karya",
            about: "Tentang",
            contact: "Kontak",
            skip: "Lewati navigasi",
            top: "Ke atas",
            language: "Bahasa",
            selected: "Karya",
            work: "Pilihan",
            project_tag: "Proyek",
            explore_project: "Lihat proyek",
            about_head: "Tentang",
            about_em: "Saya",
            download_cv: "Unduh CV (PDF)",
            web_stack: "Fokus Pengembangan Web",
            other_stack: "Bahasa Pemrograman Lain",
            all_work: "Semua karya",
            back_to_work: "Kembali ke semua karya",
            enlarge: "Lihat ukuran penuh",
            open_full: "Penuh",
            flow_heading: "Alur & Implementasi",
            role_heading: "Peran & Kontribusi",
            repo: "Lihat repositori",
            live: "Pratinjau langsung",
            missing: "Halaman tidak ditemukan",
            return_home: "Kembali ke beranda",
            filter: "Filter berdasarkan teknologi",
            gallery: "Galeri proyek",
            close: "Tutup",
            prev: "Sebelumnya",
            next: "Selanjutnya",
            photo_alt: "Potret editorial",
            contact_eyebrow: "(MULAI DISKUSI)",
            contact_or_write: "Atau kirim email langsung:",
            copy_email: "Salin",
            copied: "Tersalin",
            form_name: "Nama",
            form_name_ph: "Nama lengkap Anda",
            form_email: "Email",
            form_email_ph: "nama@perusahaan.com",
            form_topic: "Topik",
            form_topics: [
                "Proyek Pengembangan Web",
                "Peluang Kerja / Rekrutmen",
                "Kolaborasi Teknis",
                "Pertanyaan Umum",
            ],
            form_message: "Pesan",
            form_message_ph: "Ceritakan singkat mengenai proyek, kebutuhan, atau peluang yang ingin dibahas",
            form_send: "Kirim Pesan",
            form_sending: "Mengirim...",
            form_success: "Pesan terkirim langsung ke inbox saya. Saya akan segera membalas.",
            form_error: "Gagal mengirim pesan. Silakan hubungi saya langsung lewat email.",
            form_fine: "Terkirim langsung ke inbox pribadi saya. Cepat dan aman.",
            top_caption: "Kode terstruktur, antarmuka bersih, performa ringan tanpa beban berlebih.",
            footer_line_1: "DIRANCANG DI SURABAYA,",
            footer_line_2: "CEPAT, RAPI, DAN TERUKUR.",
            more_projects: "Proyek lainnya",
            choose_slide: "Pilih tampilan",
            slide_of: "dari",
        },
    }
}

pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }
    out
}

fn arrow_svg(dir: &str) -> String {
    format!(
        r#"<svg class="arrow {dir}" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="square" aria-hidden="true"><path d="M4 12h15m-7-7 7 7-7 7"/></svg>"#
    )
}

fn social_svg(network: &str) -> &'static str {
    match network {
        "github" => r#"<svg width="20" height="20" viewBox="0 0 24 24" aria-hidden="true" fill="currentColor"><path d="M12 .9A11.25 11.25 0 0 0 8.44 22.82c.56.1.76-.24.76-.54v-2.1c-3.13.68-3.79-1.33-3.79-1.33-.51-1.3-1.25-1.65-1.25-1.65-1.02-.7.08-.68.08-.68 1.13.08 1.72 1.16 1.72 1.16 1 1.72 2.63 1.22 3.27.93.1-.73.39-1.22.72-1.51-2.5-.28-5.13-1.25-5.13-5.56 0-1.23.44-2.24 1.16-3.03-.11-.29-.5-1.43.11-2.99 0 0 .95-.3 3.1 1.16a10.76 10.76 0 0 1 5.63 0c2.15-1.46 3.09-1.16 3.09-1.16.62 1.56.23 2.7.12 2.99.72.79 1.15 1.8 1.15 3.03 0 4.32-2.63 5.27-5.14 5.55.4.35.76 1.04.76 2.1v3.09c0 .3.2.65.78.54A11.25 11.25 0 0 0 12 .9Z"/></svg>"#,
        "linkedin" => r#"<svg width="20" height="20" viewBox="0 0 24 24" aria-hidden="true" fill="currentColor"><path fill-rule="evenodd" d="M3 1.5h18A1.5 1.5 0 0 1 22.5 3v18a1.5 1.5 0 0 1-1.5 1.5H3A1.5 1.5 0 0 1 1.5 21V3A1.5 1.5 0 0 1 3 1.5Zm1.7 8h3.1v10H4.7zm1.55-5a1.8 1.8 0 1 0 0 3.6 1.8 1.8 0 0 0 0-3.6Zm3.6 5h3v1.37h.05a3.32 3.32 0 0 1 3-1.65c3.22 0 3.82 2.1 3.82 4.84v5.44H16.6v-4.83c0-1.16-.03-2.65-1.62-2.65-1.61 0-1.87 1.26-1.87 2.57v4.91H9.85Z"/></svg>"#,
        _ => r#"<svg width="20" height="20" viewBox="0 0 24 24" aria-hidden="true" fill="currentColor"><g fill="none" stroke="currentColor" stroke-width="2.1"><rect x="2.5" y="2.5" width="19" height="19" rx="5.3"/><circle cx="12" cy="12" r="4.6"/></g><circle cx="17.8" cy="6.4" r="1.3"/></svg>"#,
    }
}

/// Character wave hover markup inspired by clean editorial Swiss typography.
fn hw_label(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 34);
    let _ = write!(out, r#"<span class="sr-only">{}</span><span class="hw-w" aria-hidden="true">"#, escape_html(text));
    for (idx, ch) in text.chars().enumerate() {
        if ch == ' ' {
            out.push_str(r#"<span class="hw-c hw-sp">&nbsp;</span>"#);
        } else {
            let _ = write!(
                out,
                r#"<span class="hw-c" style="--i:{idx}">{}</span>"#,
                escape_html(&ch.to_string())
            );
        }
    }
    out.push_str("</span>");
    out
}

fn render_stack(items: &[String]) -> String {
    let mut out = String::from(r#"<ul class="stack">"#);
    for item in items {
        let _ = write!(out, "<li>{}</li>", escape_html(item));
    }
    out.push_str("</ul>");
    out
}

fn render_screen_img(shot: &ProjectScreen, locale: Locale, priority: bool, compact: bool) -> String {
    let url = escape_html(&shot.url);
    let alt = escape_html(shot.alt(locale));
    let mut attrs = String::new();
    if let Some(sm) = &shot.sm_url {
        if !sm.is_empty() && sm != &shot.url {
            let sizes = if compact {
                if shot.device == "tablet" {
                    "(min-width: 1081px) 46vw, (min-width: 701px) 68vw, 90vw"
                } else {
                    "(min-width: 1081px) 32vw, (min-width: 701px) 46vw, 90vw"
                }
            } else {
                "(min-width: 1100px) 1060px, 94vw"
            };
            let _ = write!(
                attrs,
                r#" srcset="{} 640w, {url} 1440w" sizes="{sizes}""#,
                escape_html(sm)
            );
        }
    }
    let loading = if priority {
        r#"fetchpriority="high" decoding="async""#
    } else {
        r#"loading="lazy" decoding="async""#
    };
    format!(r#"<img src="{url}" alt="{alt}"{attrs} {loading}>"#)
}

fn render_body_markdown(raw: &str) -> String {
    let mut out = String::new();
    let normalized = raw.replace("\r\n", "\n");
    for block in normalized.split("\n\n") {
        let trimmed = block.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(heading) = trimmed.strip_prefix("## ") {
            let _ = write!(out, "<h3>{}</h3>", escape_html(heading.trim()));
        } else {
            let _ = write!(out, "<p>{}</p>", escape_html(trimmed));
        }
    }
    out
}

fn split_name(name: &str) -> (&str, &str) {
    match name.trim().split_once(' ') {
        Some((first, rest)) => (first, rest),
        None => (name.trim(), ""),
    }
}

fn render_layout(
    locale: Locale,
    settings: &SiteSettings,
    site_url: &str,
    route: &str,
    page_title: &str,
    description: &str,
    noindex: bool,
    main_html: &str,
) -> String {
    let t = copy(locale);
    let root = locale.root();
    let clean_base = site_url.trim_end_matches('/');
    let canonical = if locale == Locale::Id {
        format!("{clean_base}/id/{route}")
    } else {
        format!("{clean_base}/{route}")
    };
    // Keep link previews independent of portraits and editable project media.
    let share_image = format!("{clean_base}/images/z-social.png");
    let logo_alt = match locale {
        Locale::En => "Shahzada Hartanto’s Z logo",
        Locale::Id => "Logo Z milik Shahzada Hartanto",
    };

    let analytics = if !noindex && std::env::var("VERCEL_ENV").as_deref() == Ok("production") {
        r#"<script defer src="/_vercel/insights/script.js"></script>"#
    } else {
        ""
    };
    let meta_block = if noindex {
        r#"<meta name="robots" content="noindex">"#.to_string()
    } else {
        format!(
            r#"<link rel="alternate" hreflang="en" href="{clean_base}/{route}">
  <link rel="alternate" hreflang="id" href="{clean_base}/id/{route}">
  <link rel="alternate" hreflang="x-default" href="{clean_base}/{route}">
  <link rel="canonical" href="{canonical}">
  <meta property="og:type" content="website">
  <meta property="og:locale" content="{}">
  <meta property="og:title" content="{title}">
  <meta property="og:description" content="{desc}">
  <meta property="og:url" content="{canonical}">
  <meta property="og:image" content="{share_image}">
  <meta property="og:image:type" content="image/png">
  <meta property="og:image:width" content="1200">
  <meta property="og:image:height" content="630">
  <meta property="og:image:alt" content="{logo_alt}">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="{title}">
  <meta name="twitter:description" content="{desc}">
  <meta name="twitter:image" content="{share_image}">
  <meta name="twitter:image:alt" content="{logo_alt}">"#,
            locale.og_locale(),
            title = escape_html(page_title),
            desc = escape_html(description),
        )
    };

    let en_current = if locale == Locale::En { r#" aria-current="page""# } else { "" };
    let id_current = if locale == Locale::Id { r#" aria-current="page""# } else { "" };
    let brand = escape_html(&settings.brand_mark);
    let full_name_upper = escape_html(&settings.site_name).to_uppercase();

    format!(
        r##"<!doctype html>
<html lang="{lang}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
  <meta name="theme-color" content="#0c0c11">
  <title>{title}</title>
  <meta name="description" content="{desc}">
  {meta_block}
  <link rel="icon" href="/images/z-icon.png" type="image/png" sizes="48x48">
  <link rel="apple-touch-icon" href="/images/z-touch.png" sizes="180x180">
  <link rel="preload" href="/fonts/anton.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="stylesheet" href="/style.css?v=9">
  <script>if(!matchMedia('(prefers-reduced-motion:reduce)').matches)document.documentElement.classList.add('js-motion');</script>
  <script>window.va=window.va||function(){{(window.vaq=window.vaq||[]).push(arguments)}};</script>
  <script defer src="/_vercel/insights/script.js"></script>
</head>
<body id="top">
  <a class="skip" href="#main">{skip}</a>
  <header class="site-header" id="site-header">
    <div class="scroll-progress" aria-hidden="true"></div>
    <div class="wrap bar">
      <a class="brand" href="{root}" aria-label="{brand} — {home}">
        <img width="44" height="44" src="/images/z-logo.png" alt=""><span>{brand}</span>
      </a>
      <nav class="primary-nav" aria-label="{nav}">
        <a class="hw" href="{root}#work">{nav_projects}</a>
        <a class="hw" href="{root}#about">{nav_about}</a>
        <a class="contact-link" href="{root}#contact"><span>{nav_contact}</span>{arrow_ur}</a>
      </nav>
      <nav class="locale" aria-label="{language}">
        <a href="/{route}" lang="en" hreflang="en" aria-label="EN · English"{en_current}>EN</a><span aria-hidden="true">/</span>
        <a href="/id/{route}" lang="id" hreflang="id" aria-label="ID · Bahasa Indonesia"{id_current}>ID</a>
      </nav>
    </div>
  </header>
  <main id="main">{main_html}</main>
  <footer class="site-footer">
    <div class="wrap footer-shell">
      <div class="footer-brand-wrap" data-reveal>
        <span class="footer-mark" aria-hidden="true">{full_name_upper}<span>®</span></span>
      </div>
      <div class="rule" data-reveal></div>
      <div class="footer-row">
        <p class="footer-tagline">
          <span>{footer_l1}</span>
          <span>{footer_l2}</span>
        </p>
        <div class="footer-links">
          <a class="footer-email hw" href="mailto:{email}">{email_hw}</a>
          <div class="footer-meta">
            <div class="footer-socials">
              <a href="{github}" target="_blank" rel="noopener noreferrer">GH</a>
              <a href="{linkedin}" target="_blank" rel="noopener noreferrer">IN</a>
              <a href="{instagram}" target="_blank" rel="noopener noreferrer">IG</a>
            </div>
            <small>© 2026 {site_name}</small>
          </div>
        </div>
      </div>
      <div class="footer-bottom">
        <a class="top-link" href="#top"><span>{top_lbl}</span>{arrow_up}</a>
      </div>
    </div>
  </footer>
  <dialog class="viewer" aria-label="{gallery}" closedby="any">
    <div class="viewer-tools viewer-top">
      <span class="viewer-counter" aria-live="polite"></span>
      <div class="viewer-top-actions">
        <a class="viewer-open" href="/" target="_blank" rel="noopener" aria-label="{enlarge}"><span>{open_full}</span>{arrow_ur}</a>
        <button type="button" class="viewer-close" aria-label="{close}" autofocus>×</button>
      </div>
    </div>
    <figure><div class="slide"></div><figcaption></figcaption></figure>
    <div class="viewer-tools viewer-nav">
      <button type="button" data-step="-1">{arrow_left}<span>{prev}</span></button>
      <button type="button" data-step="1"><span>{next}</span>{arrow_right}</button>
    </div>
  </dialog>
  <script defer src="/site.js?v=5"></script>
  {analytics}
</body>
</html>"##,
        lang = locale.code(),
        title = escape_html(page_title),
        desc = escape_html(description),
        skip = t.skip,
        root = root,
        brand = brand,
        home = t.home,
        nav = t.nav,
        nav_projects = hw_label(t.projects),
        nav_about = hw_label(t.about),
        nav_contact = escape_html(t.contact),
        arrow_ur = arrow_svg("up-right"),
        arrow_up = arrow_svg("up"),
        arrow_left = arrow_svg("left"),
        arrow_right = arrow_svg("right"),
        language = t.language,
        route = route,
        en_current = en_current,
        id_current = id_current,
        main_html = main_html,
        full_name_upper = full_name_upper,
        footer_l1 = t.footer_line_1,
        footer_l2 = t.footer_line_2,
        email = escape_html(&settings.email),
        email_hw = hw_label(&settings.email),
        github = escape_html(&settings.github_url),
        linkedin = escape_html(&settings.linkedin_url),
        instagram = escape_html(&settings.instagram_url),
        site_name = escape_html(&settings.site_name),
        top_lbl = t.top,
        gallery = t.gallery,
        close = t.close,
        prev = t.prev,
        next = t.next,
        enlarge = t.enlarge,
        open_full = t.open_full,
    )
}

pub fn render_home(
    locale: Locale,
    settings: &SiteSettings,
    projects: &[Project],
    site_url: &str,
) -> String {
    let t = copy(locale);
    let (first_name, last_name) = split_name(&settings.site_name);
    let portrait = escape_html(&settings.portrait_url);
    let portrait_srcset = if settings.portrait_url == "/images/shahzada-880.webp" {
        r#" srcset="/images/shahzada-540.webp 540w, /images/shahzada-700.webp 700w, /images/shahzada-880.webp 880w, /images/shahzada-1254.webp 1254w" sizes="(max-width: 720px) 94vw, (min-width: 1460px) 660px, 46vw""#
    } else {
        ""
    };

    // Collect top filterable technologies from published projects
    let mut filter_tags = Vec::new();
    let mut seen = BTreeSet::new();
    for preferred in ["PHP", "TypeScript", "Laravel 12", "React", "Figma"] {
        if projects.iter().any(|p| p.stack.iter().any(|s| s == preferred)) && seen.insert(preferred.to_string()) {
            filter_tags.push(preferred.to_string());
        }
    }
    for p in projects {
        for tech in &p.stack {
            if filter_tags.len() < 6 && seen.insert(tech.clone()) {
                filter_tags.push(tech.clone());
            }
        }
    }

    let mut filters_html = format!(
        r#"<button type="button" data-filter="" aria-pressed="true">{}</button>"#,
        t.all_work
    );
    for tag in &filter_tags {
        let esc = escape_html(tag);
        let _ = write!(
            filters_html,
            r#"<button type="button" data-filter="{esc}" aria-pressed="false">{esc}</button>"#
        );
    }

    // Featured projects
    let mut featured_html = String::new();
    let mut secondary_html = String::new();

    let secondary_total = projects.iter().filter(|p| !p.featured).count();
    let mut secondary_idx = 0usize;

    for (idx, project) in projects.iter().enumerate() {
        let num = format!("{:02}", idx + 1);
        let stack_attr = escape_html(&project.stack.join(","));
        let href = escape_html(&project.href(locale));
        let title = escape_html(project.title(locale));
        let desc = escape_html(project.description(locale));
        let category = escape_html(project.category(locale));

        if project.featured {
            let mut scene_shots = String::new();
            let chosen: Vec<&ProjectScreen> = if project.screens.len() >= 2 {
                vec![&project.screens[0], &project.screens[project.screens.len() - 1]]
            } else {
                project.screens.iter().collect()
            };

            let has_phone = chosen.iter().any(|s| s.device == "phone");
            let scene_variant = if has_phone { "scene-mobile-pair" } else { "scene-dual-desktop" };
            let chosen_len = chosen.len();

            for (s_idx, shot) in chosen.iter().enumerate() {
                let device_cls = match shot.device.as_str() {
                    "phone" => "device-phone",
                    "tablet" => "device-tablet",
                    _ => "device-desktop",
                };
                let slot_cls = if s_idx == 0 { "shot-lead" } else { "shot-follow" };
                let shot_title = escape_html(shot.title(locale));
                let shot_url = escape_html(&shot.url);
                let img = render_screen_img(shot, locale, false, true);
                let slide_lbl = format!("{} {} {}: {}", s_idx + 1, t.slide_of, chosen_len, shot_title);
                let _ = write!(
                    scene_shots,
                    r#"<figure class="shot {slot_cls} {device_cls}" role="group" aria-roledescription="slide" aria-label="{slide_lbl}" data-marker-name="{shot_title}" data-reveal style="--d:{delay}">
          <a class="device" href="{shot_url}" data-caption="{cap}">{img}<span class="sr-only">{enlarge}</span></a>
          <figcaption>{shot_title}</figcaption>
        </figure>"#,
                    delay = s_idx + 1,
                    cap = escape_html(shot.caption(locale)),
                    enlarge = t.enlarge,
                );
            }

            let status_badge = project
                .status(locale)
                .map(|s| format!(r#"<span class="status-pill"><i aria-hidden="true"></i>{}</span>"#, escape_html(s)))
                .unwrap_or_default();

            let _ = write!(
                featured_html,
                r#"<article data-stack="{stack_attr}" class="feature {slug}" data-reveal>
      <div class="summary">
        <div class="meta-row">
          <p class="eyebrow">{num} <b>//</b> {category}</p>
          {status_badge}
        </div>
        <h3><a href="{href}">{title}</a></h3>
        <p class="summary-desc">{desc}</p>
        {stack_list}
        <a class="more" href="{href}"><span>{explore}</span><span class="sr-only"> {title}</span>{arrow}</a>
      </div>
      <div class="scene-shell" data-tray="scene" data-of="{of_word}">
        <div class="tray-bar scene-tray-bar" hidden>
          <nav class="tray-markers" aria-label="{choose_lbl}"></nav>
          <div class="tray-arrows">
            <button type="button" data-dir="-1" aria-label="{prev_lbl}">{arrow_l}</button>
            <button type="button" data-dir="1" aria-label="{next_lbl}">{arrow_r}</button>
          </div>
        </div>
        <div class="scene {scene_variant}" data-tray-track>
          {scene_shots}
        </div>
        <p class="sr-only tray-status" role="status" aria-live="polite"></p>
      </div>
    </article>"#,
                slug = escape_html(&project.slug),
                stack_list = render_stack(&project.stack),
                explore = t.explore_project,
                arrow = arrow_svg("up-right"),
                arrow_l = arrow_svg("left"),
                arrow_r = arrow_svg("right"),
                choose_lbl = t.choose_slide,
                prev_lbl = t.prev,
                next_lbl = t.next,
                of_word = t.slide_of,
            );
        } else {
            secondary_idx += 1;
            let thumb_img = project
                .screens
                .first()
                .map(|s| render_screen_img(s, locale, false, true))
                .unwrap_or_default();
            let accent_bg = escape_html(&project.accent_bg);
            let slide_lbl = format!("{} {} {}: {}", secondary_idx, t.slide_of, secondary_total, title);
            let _ = write!(
                secondary_html,
                r#"<article data-stack="{stack_attr}" class="card" role="group" aria-roledescription="slide" aria-label="{slide_lbl}" data-marker-name="{title}" data-reveal style="--d:{delay}">
        <div class="card-accent" aria-hidden="true"></div>
        <div class="thumbnail" style="--card-bg:{accent_bg}">{thumb_img}</div>
        <div class="card-body">
          <p class="eyebrow">{num} <b>//</b> {category}</p>
          <h3><a href="{href}"><span>{title}</span>{arrow}</a></h3>
          <p>{desc}</p>
          {stack_list}
        </div>
      </article>"#,
                delay = (idx % 3) + 1,
                arrow = arrow_svg("up-right"),
                stack_list = render_stack(&project.stack),
            );
        }
    }

    let topic_options: String = t
        .form_topics
        .iter()
        .map(|opt| format!(r#"<option value="{0}">{0}</option>"#, escape_html(opt)))
        .collect();

    let cta_href = if settings.cta_href == "#proyek" {
        "#work"
    } else if settings.cta_href == "#tentang" {
        "#about"
    } else if settings.cta_href == "#kontak" {
        "#contact"
    } else {
        settings.cta_href.as_str()
    };

    let (contact_head_lead, contact_head_em) = {
        let heading = settings.contact_heading(locale).trim();
        match heading.rsplit_once(' ') {
            Some((a, b)) => (a, b),
            None => (heading, ""),
        }
    };

    let main_html = format!(
        r##"<section class="hero">
  <div class="aura aura--hero" aria-hidden="true">
    <span class="aura__blob aura__blob--cyan"></span>
    <span class="aura__blob aura__blob--purple"></span>
  </div>
  <canvas aria-hidden="true" class="particles"></canvas>
  <script defer src="/particles.js?v=3"></script>
  <div class="wrap intro">
    <div class="portrait hero-portrait">
      <img src="{portrait}"{portrait_srcset} width="1254" height="1254" fetchpriority="high" decoding="async" alt="{photo_alt} {site_name}">
    </div>
    <div class="copy">
      <p class="eyebrow hero-enter" style="--d:0"><i class="slashes" aria-hidden="true"></i>{role}</p>
      <h1 class="hero-title">
        <span class="line-mask"><span class="line-inner" style="--d:1">{first_name}</span></span>
        <span class="line-mask"><span class="line-inner" style="--d:2"><em>{last_name}</em></span></span>
      </h1>
      <p class="lead hero-enter" style="--d:3">{lead}</p>
      <div class="actions hero-enter" style="--d:4">
        <a class="button" href="{cta_href}"><span>{cta_label}</span>{arrow_down}</a>
        <div class="socials">
          <a href="{github}" target="_blank" rel="noopener noreferrer" aria-label="GitHub">{svg_github}</a>
          <a href="{linkedin}" target="_blank" rel="noopener noreferrer" aria-label="LinkedIn">{svg_linkedin}</a>
          <a href="{instagram}" target="_blank" rel="noopener noreferrer" aria-label="Instagram">{svg_instagram}</a>
        </div>
      </div>
    </div>
    <div class="locator hero-enter" style="--d:5" data-tz="{tz}">
      <i aria-hidden="true"></i><span>{location}</span><time></time>
    </div>
  </div>
</section>

<section class="work-band" id="work">
 <div class="wrap works">
  <div class="section-head" data-reveal>
    <h2>{selected} <em>{work}</em></h2>
    <div class="rule" data-reveal></div>
    <span class="project-count" role="status">[ {count:02} ]</span>
  </div>
  <div class="filters-wrap">
    <div class="filters" hidden role="group" aria-label="{filter_lbl}" data-scroll-fade data-reveal>
      {filters_html}
    </div>
  </div>
  <div class="featured-list">
    {featured_html}
  </div>
  <div class="cards-tray" role="region" aria-roledescription="carousel" aria-label="{more_projects_lbl}" data-tray="cards" data-of="{of_word}">
    <div class="tray-bar cards-tray-bar" hidden>
      <nav class="tray-markers" aria-label="{choose_lbl}"></nav>
      <div class="tray-arrows">
        <button type="button" data-dir="-1" aria-label="{prev_lbl}">{arrow_left}</button>
        <button type="button" data-dir="1" aria-label="{next_lbl}">{arrow_right}</button>
      </div>
    </div>
    <div class="cards" data-tray-track>
      {secondary_html}
    </div>
    <p class="sr-only tray-status" role="status" aria-live="polite"></p>
  </div>
 </div>
</section>

<section class="wrap about" id="about">
  <div class="about-side" data-reveal>
    <p class="eyebrow"><i class="slashes" aria-hidden="true"></i>{about_head}</p>
    <h2>{about_head} <em>{about_em}</em></h2>
    <a class="button button--outline" download href="{cv_url}"><span>{download_cv}</span>
      <svg aria-hidden="true" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path d="M12 3v13m-5-5 5 5 5-5M4 19h16"/></svg>
    </a>
  </div>
  <div class="about-body" data-reveal style="--d:1">
    <p class="about-lead">{bio}</p>
    <p>{interests}</p>
    <div class="rule" data-reveal></div>
    <div class="skills-grid">
      <div>
        <h3 class="eyebrow">{web_stack}</h3>
        {web_skills}
      </div>
      <div>
        <h3 class="eyebrow">{other_stack}</h3>
        {other_skills}
      </div>
    </div>
  </div>
</section>

<section class="contact-band" id="contact" aria-labelledby="contact-h">
  <div class="aura aura--contact" aria-hidden="true">
    <span class="aura__blob aura__blob--cyan"></span>
    <span class="aura__blob aura__blob--purple"></span>
  </div>
  <div class="wrap contact-shell">
    <div class="contact-card" data-reveal>
      <div class="contact-card-head">
        <p class="eyebrow contact-eyebrow">{contact_eyebrow}</p>
        <h2 id="contact-h">{contact_head_lead} <em>{contact_head_em}</em></h2>
        <p class="contact-copy">{contact_copy}</p>
        <p class="contact-direct">
          <span>{contact_or_write}</span>
          <a href="mailto:{email}">{email}</a>
          <button type="button" class="copy-btn" data-copy="{email}" data-label="{copy_email}" data-done="{copied}">{copy_email}</button>
        </p>
      </div>

      <form class="contact-form" id="contact-form" data-sending="{form_sending}" data-success="{form_success}" data-error="{form_error}">
        <input type="text" name="website" tabindex="-1" autocomplete="off" class="sr-only" aria-hidden="true">
        <label class="field">
          <span class="field-label">{form_name}</span>
          <input class="field-control" type="text" name="name" autocomplete="name" placeholder="{form_name_ph}" required maxlength="120">
        </label>
        <label class="field">
          <span class="field-label">{form_email}</span>
          <input class="field-control" type="email" name="email" autocomplete="email" placeholder="{form_email_ph}" required maxlength="160">
        </label>
        <label class="field field-full">
          <span class="field-label">{form_topic}</span>
          <select class="field-control" name="topic">
            {topic_options}
          </select>
        </label>
        <label class="field field-full">
          <span class="field-label">{form_message}</span>
          <textarea class="field-control" name="message" rows="3" placeholder="{form_message_ph}" required minlength="4" maxlength="4000"></textarea>
        </label>
        <div class="form-actions field-full">
          <button type="submit" class="button"><span>{form_send}</span>{arrow_right}</button>
          <a href="{linkedin}" target="_blank" rel="noopener noreferrer" class="button button--outline"><span>LinkedIn</span>{arrow_ur}</a>
          <a href="{github}" target="_blank" rel="noopener noreferrer" class="button button--ghost"><span>GitHub</span>{arrow_ur}</a>
          <a href="{instagram}" target="_blank" rel="noopener noreferrer" class="button button--ghost"><span>Instagram</span>{arrow_ur}</a>
        </div>
        <p class="form-status field-full" id="contact-status" role="status" aria-live="polite"></p>
        <p class="form-fine field-full">{form_fine}</p>
      </form>
    </div>

    <div class="totop-strip" data-reveal>
      <p class="totop-cap">{top_caption}</p>
    </div>
  </div>
</section>"##,
        portrait = portrait,
        portrait_srcset = portrait_srcset,
        photo_alt = t.photo_alt,
        site_name = escape_html(&settings.site_name),
        role = escape_html(settings.role(locale)),
        first_name = escape_html(first_name),
        last_name = escape_html(last_name),
        lead = escape_html(settings.lead(locale)),
        cta_href = escape_html(cta_href),
        cta_label = escape_html(settings.cta_label(locale)),
        arrow_down = arrow_svg("down"),
        arrow_left = arrow_svg("left"),
        arrow_right = arrow_svg("right"),
        arrow_ur = arrow_svg("up-right"),
        more_projects_lbl = t.more_projects,
        choose_lbl = t.choose_slide,
        prev_lbl = t.prev,
        next_lbl = t.next,
        of_word = t.slide_of,
        github = escape_html(&settings.github_url),
        linkedin = escape_html(&settings.linkedin_url),
        instagram = escape_html(&settings.instagram_url),
        svg_github = social_svg("github"),
        svg_linkedin = social_svg("linkedin"),
        svg_instagram = social_svg("instagram"),
        tz = escape_html(&settings.timezone),
        location = escape_html(&settings.location),
        selected = t.selected,
        work = t.work,
        count = projects.len(),
        filter_lbl = t.filter,
        filters_html = filters_html,
        featured_html = featured_html,
        secondary_html = secondary_html,
        about_head = t.about_head,
        about_em = t.about_em,
        cv_url = escape_html(&settings.cv_url),
        download_cv = t.download_cv,
        bio = escape_html(settings.bio(locale)),
        interests = escape_html(settings.interests(locale)),
        web_stack = t.web_stack,
        other_stack = t.other_stack,
        web_skills = render_stack(&settings.web_skills),
        other_skills = render_stack(&settings.other_skills),
        contact_eyebrow = t.contact_eyebrow,
        contact_head_lead = escape_html(contact_head_lead),
        contact_head_em = escape_html(contact_head_em),
        contact_copy = escape_html(settings.contact_copy(locale)),
        contact_or_write = t.contact_or_write,
        email = escape_html(&settings.email),
        copy_email = t.copy_email,
        copied = t.copied,
        form_sending = t.form_sending,
        form_success = t.form_success,
        form_error = t.form_error,
        form_name = t.form_name,
        form_name_ph = t.form_name_ph,
        form_email = t.form_email,
        form_email_ph = t.form_email_ph,
        form_topic = t.form_topic,
        topic_options = topic_options,
        form_message = t.form_message,
        form_message_ph = t.form_message_ph,
        form_send = t.form_send,
        form_fine = t.form_fine,
        top_caption = t.top_caption,
    );

    let page_title = format!("{} — {}", settings.site_name, settings.role(locale));
    render_layout(
        locale,
        settings,
        site_url,
        "",
        &page_title,
        settings.lead(locale),
        false,
        &main_html,
    )
}

pub fn render_project_detail(
    locale: Locale,
    settings: &SiteSettings,
    project: &Project,
    site_url: &str,
) -> String {
    let t = copy(locale);
    let root = locale.root();
    let title = escape_html(project.title(locale));
    let desc = escape_html(project.description(locale));
    let category = escape_html(project.category(locale));
    let status_html = project
        .status(locale)
        .map(|s| format!(r#"<p class="status-pill"><i aria-hidden="true"></i>{}</p>"#, escape_html(s)))
        .unwrap_or_default();

    let mut action_links = String::new();
    if let Some(live) = project.live_url.as_deref().filter(|s| !s.trim().is_empty()) {
        let _ = write!(
            action_links,
            r#"<a class="more" href="{}" target="_blank" rel="noopener noreferrer"><span>{}</span>{}</a>"#,
            escape_html(live),
            t.live,
            arrow_svg("up-right")
        );
    }
    if let Some(repo) = project.repo_url.as_deref().filter(|s| !s.trim().is_empty()) {
        let _ = write!(
            action_links,
            r#"<a class="more" href="{}" target="_blank" rel="noopener noreferrer"><span>{}</span>{}</a>"#,
            escape_html(repo),
            t.repo,
            arrow_svg("up-right")
        );
    }

    let role_block = if let Some(role) = project.role(locale) {
        let period = project
            .period(locale)
            .map(|p| format!(r#"<p class="period">{}</p>"#, escape_html(p)))
            .unwrap_or_default();
        let contribution = project
            .contribution(locale)
            .map(|c| format!("<p>{}</p>", escape_html(c)))
            .unwrap_or_default();
        format!(
            r#"<div class="context-col">
        <h2>{role_h}</h2>
        <strong>{role}</strong>
        {period}
        {contribution}
        <div class="detail-links">{action_links}</div>
      </div>"#,
            role_h = t.role_heading,
            role = escape_html(role),
        )
    } else if !action_links.is_empty() {
        format!(r#"<div class="context-col"><div class="detail-links">{action_links}</div></div>"#)
    } else {
        String::new()
    };

    let context_block = format!(
        r#"<div class="context" data-reveal>
      <div class="context-col">
        <h2>{flow_h}</h2>
        {body}
      </div>
      {role_block}
    </div>"#,
        flow_h = t.flow_heading,
        body = render_body_markdown(project.body(locale)),
    );

    let mut screens_html = String::new();
    for (idx, shot) in project.screens.iter().enumerate() {
        let device_cls = match shot.device.as_str() {
            "phone" => "device-phone",
            "tablet" => "device-tablet",
            _ => "device-desktop",
        };
        let shot_title = escape_html(shot.title(locale));
        let shot_url = escape_html(&shot.url);
        let shot_cap = escape_html(shot.caption(locale));
        let img = render_screen_img(shot, locale, idx == 0, false);

        let _ = write!(
            screens_html,
            r#"<section class="screen {device_cls}" data-reveal>
      <div class="screen-head">
        <span class="eyebrow">0{n}</span>
        <h2>{shot_title}</h2>
      </div>
      <figure>
        <a class="device" href="{shot_url}" data-caption="{shot_cap}">
          {img}
          <span class="sr-only">{enlarge}</span>
        </a>
        <figcaption>{shot_cap}</figcaption>
      </figure>
    </section>"#,
            n = idx + 1,
            enlarge = t.enlarge,
        );

        if idx == 0 {
            screens_html.push_str(&context_block);
        }
    }

    if project.screens.is_empty() {
        screens_html.push_str(&context_block);
    }

    let main_html = format!(
        r#"<article class="wrap detail {slug}">
  <a class="back" href="{root}#work">{arrow_left}<span>{back_lbl}</span></a>
  <header class="project-head">
    <p class="eyebrow hero-enter" style="--d:0">{project_tag} <b>//</b> {category}</p>
    <h1 class="hero-title"><span class="line-mask"><span class="line-inner" style="--d:1">{title}</span></span></h1>
    <p class="lead hero-enter" style="--d:2">{desc}</p>
    <div class="hero-enter detail-meta" style="--d:3">
      {status_html}
      {stack_list}
    </div>
  </header>
  <div class="rule" data-reveal></div>
  {screens_html}
  <div class="detail-footer" data-reveal>
    <a class="button" href="{root}#work">{arrow_left}<span>{back_lbl}</span></a>
    <a class="button button--outline" href="{root}#contact"><span>{contact_lbl}</span>{arrow_ur}</a>
  </div>
</article>"#,
        slug = escape_html(&project.slug),
        root = root,
        arrow_left = arrow_svg("left"),
        arrow_ur = arrow_svg("up-right"),
        back_lbl = t.back_to_work,
        project_tag = t.project_tag,
        stack_list = render_stack(&project.stack),
        contact_lbl = t.contact,
    );

    let page_title = format!("{} — {}", project.title(locale), settings.site_name);
    let route = format!("projects/{}/", project.slug);

    render_layout(
        locale,
        settings,
        site_url,
        &route,
        &page_title,
        project.description(locale),
        false,
        &main_html,
    )
}

pub fn render_404(locale: Locale, settings: &SiteSettings, site_url: &str) -> String {
    let t = copy(locale);
    let root = locale.root();
    let main_html = format!(
        r#"<section class="wrap lost">
  <p class="eyebrow">404 <b>//</b> {missing}</p>
  <h1>{missing}</h1>
  <p class="lead">{return_home} — {name}.</p>
  <a class="button" href="{root}">{arrow}<span>{return_home}</span></a>
</section>"#,
        missing = t.missing,
        return_home = t.return_home,
        name = escape_html(&settings.site_name),
        root = root,
        arrow = arrow_svg("left"),
    );

    render_layout(
        locale,
        settings,
        site_url,
        "",
        &format!("{} — {}", t.missing, settings.site_name),
        t.return_home,
        true,
        &main_html,
    )
}

pub fn render_sitemap(site_url: &str, projects: &[Project]) -> String {
    let base = site_url.trim_end_matches('/');
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#,
    );
    let _ = write!(xml, "<url><loc>{base}/</loc></url><url><loc>{base}/id/</loc></url>");
    for p in projects {
        let slug = escape_html(&p.slug);
        let _ = write!(
            xml,
            "<url><loc>{base}/projects/{slug}/</loc></url><url><loc>{base}/id/projects/{slug}/</loc></url>"
        );
    }
    xml.push_str("</urlset>");
    xml
}
