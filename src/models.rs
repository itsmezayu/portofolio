use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    En,
    Id,
}

impl Locale {
    pub fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Id => "id",
        }
    }

    pub fn root(self) -> &'static str {
        match self {
            Locale::En => "/",
            Locale::Id => "/id/",
        }
    }

    pub fn og_locale(self) -> &'static str {
        match self {
            Locale::En => "en_US",
            Locale::Id => "id_ID",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteSettings {
    #[serde(default = "default_main_id")]
    pub id: String,
    pub site_name: String,
    pub brand_mark: String,
    pub location: String,
    pub timezone: String,
    pub email: String,
    pub github_url: String,
    pub linkedin_url: String,
    pub instagram_url: String,
    pub cv_url: String,
    pub portrait_url: String,
    pub role_en: String,
    pub role_id: String,
    pub lead_en: String,
    pub lead_id: String,
    pub cta_label_en: String,
    pub cta_label_id: String,
    pub cta_href: String,
    pub bio_en: String,
    pub bio_id: String,
    pub interests_en: String,
    pub interests_id: String,
    pub contact_heading_en: String,
    pub contact_heading_id: String,
    pub contact_copy_en: String,
    pub contact_copy_id: String,
    pub web_skills: Vec<String>,
    pub other_skills: Vec<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

fn default_main_id() -> String {
    "main".to_string()
}

impl SiteSettings {
    pub fn role(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.role_en,
            Locale::Id => &self.role_id,
        }
    }
    pub fn lead(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.lead_en,
            Locale::Id => &self.lead_id,
        }
    }
    pub fn cta_label(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.cta_label_en,
            Locale::Id => &self.cta_label_id,
        }
    }
    pub fn bio(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.bio_en,
            Locale::Id => &self.bio_id,
        }
    }
    pub fn interests(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.interests_en,
            Locale::Id => &self.interests_id,
        }
    }
    pub fn contact_heading(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.contact_heading_en,
            Locale::Id => &self.contact_heading_id,
        }
    }
    pub fn contact_copy(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.contact_copy_en,
            Locale::Id => &self.contact_copy_id,
        }
    }

    pub fn fallback() -> Self {
        Self {
            id: "main".into(),
            site_name: "Shahzada Hartanto".into(),
            brand_mark: "ZAYU".into(),
            location: "Surabaya, ID".into(),
            timezone: "Asia/Jakarta".into(),
            email: "shahzada.sabih@gmail.com".into(),
            github_url: "https://github.com/itsmezayu".into(),
            linkedin_url: "https://www.linkedin.com/in/shahzada-hartanto-005944241/".into(),
            instagram_url: "https://www.instagram.com/itsmezayu".into(),
            cv_url: "/cv-shahzada-hartanto.pdf".into(),
            portrait_url: "/images/shahzada-880.webp".into(),
            role_en: "Full-Stack Developer".into(),
            role_id: "Full-Stack Developer".into(),
            lead_en: "I build web platforms for communities, event operations, and educational institutions.".into(),
            lead_id: "Saya membangun aplikasi web untuk komunitas, operasional acara, dan institusi pendidikan.".into(),
            cta_label_en: "Explore Work".into(),
            cta_label_id: "Lihat Karya".into(),
            cta_href: "#work".into(),
            bio_en: "I'm Shahzada, an Informatics undergraduate at UPN \"Veteran\" Jawa Timur in Surabaya, Indonesia. I work across the web stack—from structuring clean interfaces to engineering secure APIs and relational databases.".into(),
            bio_id: "Saya Shahzada, mahasiswa S1 Informatika di UPN \"Veteran\" Jawa Timur, berdomisili di Surabaya. Saya berfokus pada pengembangan web secara menyeluruh—mulai dari merancang antarmuka hingga membangun API dan mengelola basis data.".into(),
            interests_en: "I'm also strongly interested in computer networks and security.".into(),
            interests_id: "Saya juga tertarik pada jaringan komputer dan keamanan sistem.".into(),
            contact_heading_en: "Let's build something sharp".into(),
            contact_heading_id: "Mari berkolaborasi".into(),
            contact_copy_en: "Have a project in mind or an engineering role to discuss? Send a direct message below or reach out through my channels.".into(),
            contact_copy_id: "Punya rencana proyek atau peluang kerja yang ingin dibahas? Kirim pesan langsung di bawah atau hubungi lewat kanal resmi saya.".into(),
            web_skills: vec!["PHP".into(), "TypeScript".into(), "JavaScript".into()],
            other_skills: vec!["Python".into(), "C".into(), "C++".into()],
            updated_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectScreen {
    #[serde(default)]
    pub id: String,
    pub url: String,
    #[serde(default)]
    pub sm_url: Option<String>,
    #[serde(default = "default_device")]
    pub device: String,
    pub title_en: String,
    pub title_id: String,
    #[serde(default)]
    pub alt_en: String,
    #[serde(default)]
    pub alt_id: String,
    #[serde(default)]
    pub caption_en: String,
    #[serde(default)]
    pub caption_id: String,
}

fn default_device() -> String {
    "desktop".to_string()
}

impl ProjectScreen {
    pub fn title(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.title_en,
            Locale::Id => &self.title_id,
        }
    }
    pub fn alt(&self, locale: Locale) -> &str {
        let primary = match locale {
            Locale::En => &self.alt_en,
            Locale::Id => &self.alt_id,
        };
        if primary.is_empty() {
            self.title(locale)
        } else {
            primary
        }
    }
    pub fn caption(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.caption_en,
            Locale::Id => &self.caption_id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub slug: String,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub featured: bool,
    #[serde(default = "default_true")]
    pub published: bool,
    pub title_en: String,
    pub title_id: String,
    pub description_en: String,
    pub description_id: String,
    pub category_en: String,
    pub category_id: String,
    #[serde(default)]
    pub status_en: Option<String>,
    #[serde(default)]
    pub status_id: Option<String>,
    #[serde(default)]
    pub role_en: Option<String>,
    #[serde(default)]
    pub role_id: Option<String>,
    #[serde(default)]
    pub period_en: Option<String>,
    #[serde(default)]
    pub period_id: Option<String>,
    #[serde(default)]
    pub contribution_en: Option<String>,
    #[serde(default)]
    pub contribution_id: Option<String>,
    #[serde(default)]
    pub body_en: String,
    #[serde(default)]
    pub body_id: String,
    #[serde(default)]
    pub stack: Vec<String>,
    #[serde(default)]
    pub repo_url: Option<String>,
    #[serde(default)]
    pub live_url: Option<String>,
    #[serde(default = "default_accent_bg")]
    pub accent_bg: String,
    #[serde(default)]
    pub screens: Vec<ProjectScreen>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

fn default_true() -> bool {
    true
}

fn default_accent_bg() -> String {
    "#1c2433".to_string()
}

impl Project {
    pub fn title(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.title_en,
            Locale::Id => &self.title_id,
        }
    }
    pub fn description(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.description_en,
            Locale::Id => &self.description_id,
        }
    }
    pub fn category(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.category_en,
            Locale::Id => &self.category_id,
        }
    }
    pub fn status(&self, locale: Locale) -> Option<&str> {
        let val = match locale {
            Locale::En => self.status_en.as_deref(),
            Locale::Id => self.status_id.as_deref(),
        };
        val.filter(|s| !s.trim().is_empty())
    }
    pub fn role(&self, locale: Locale) -> Option<&str> {
        let val = match locale {
            Locale::En => self.role_en.as_deref(),
            Locale::Id => self.role_id.as_deref(),
        };
        val.filter(|s| !s.trim().is_empty())
    }
    pub fn period(&self, locale: Locale) -> Option<&str> {
        let val = match locale {
            Locale::En => self.period_en.as_deref(),
            Locale::Id => self.period_id.as_deref(),
        };
        val.filter(|s| !s.trim().is_empty())
    }
    pub fn contribution(&self, locale: Locale) -> Option<&str> {
        let val = match locale {
            Locale::En => self.contribution_en.as_deref(),
            Locale::Id => self.contribution_id.as_deref(),
        };
        val.filter(|s| !s.trim().is_empty())
    }
    pub fn body(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.body_en,
            Locale::Id => &self.body_id,
        }
    }
    pub fn href(&self, locale: Locale) -> String {
        match locale {
            Locale::En => format!("/projects/{}/", self.slug),
            Locale::Id => format!("/id/projects/{}/", self.slug),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInput {
    pub slug: String,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default)]
    pub featured: bool,
    #[serde(default = "default_true")]
    pub published: bool,
    pub title_en: String,
    pub title_id: String,
    pub description_en: String,
    pub description_id: String,
    pub category_en: String,
    pub category_id: String,
    #[serde(default)]
    pub status_en: Option<String>,
    #[serde(default)]
    pub status_id: Option<String>,
    #[serde(default)]
    pub role_en: Option<String>,
    #[serde(default)]
    pub role_id: Option<String>,
    #[serde(default)]
    pub period_en: Option<String>,
    #[serde(default)]
    pub period_id: Option<String>,
    #[serde(default)]
    pub contribution_en: Option<String>,
    #[serde(default)]
    pub contribution_id: Option<String>,
    #[serde(default)]
    pub body_en: String,
    #[serde(default)]
    pub body_id: String,
    #[serde(default)]
    pub stack: Vec<String>,
    #[serde(default)]
    pub repo_url: Option<String>,
    #[serde(default)]
    pub live_url: Option<String>,
    #[serde(default = "default_accent_bg")]
    pub accent_bg: String,
    #[serde(default)]
    pub screens: Vec<ProjectScreen>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactMessage {
    pub id: String,
    pub name: String,
    pub email: String,
    pub topic: String,
    pub message: String,
    pub read: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct ContactSubmission {
    pub name: String,
    pub email: String,
    #[serde(default)]
    pub topic: String,
    pub message: String,
    #[serde(default)]
    pub website: String, // honeypot field
}
