use crate::mods::image_converter::ImageConverter;
use crate::mods::markdown;
use serde::Serialize;

#[derive(Serialize)]
pub struct NavItem {
    pub text: String,
    pub href: String,
}

#[derive(Serialize, Clone)]
pub struct Post {
    pub title: String,
    pub short_title: Option<String>,
    pub subtitle: Option<String>,
    pub date: String,
    pub slug: String,
    pub tags: Vec<String>,
    pub content: String,
    pub content_html: String,
    pub href: String,
    pub series: Option<String>,
    pub series_order: Option<u32>,
}

impl Post {
    #[allow(dead_code)]
    pub fn display_title(&self) -> &str {
        self.short_title.as_deref().unwrap_or(&self.title)
    }
}

pub const FOOTER_TEXT: &str = "🄯 vxfemboy | meow <3";

pub fn navigation_items() -> Vec<NavItem> {
    vec![
        NavItem {
            text: "HOME".to_string(),
            href: "/".to_string(),
        },
        NavItem {
            text: "ABOUT".to_string(),
            href: "/about".to_string(),
        },
        NavItem {
            text: "PROJECTS".to_string(),
            href: "/projects".to_string(),
        },
        NavItem {
            text: "BLOG".to_string(),
            href: "/blog".to_string(),
        },
        NavItem {
            text: "CONTACT".to_string(),
            href: "#".to_string(),
        },
    ]
}

pub struct SiteData {
    pub posts: Vec<Post>,
    pub categories: Vec<String>,
    pub about_content: String,
    pub about_ascii_art: String,
    pub welcome_content: String,
}

impl Default for SiteData {
    fn default() -> Self {
        Self::new()
    }
}

impl SiteData {
    pub fn new() -> Self {
        Self::with_post_loader(markdown::load_all_posts)
    }

    pub(crate) fn with_post_loader(load: fn(&str) -> Vec<markdown::MarkdownPost>) -> Self {
        // Convert profile image to ASCII art
        let image_converter = ImageConverter::new();
        let profile_ascii = image_converter
            .convert_profile_image("static/profile.png")
            .unwrap_or_else(|_| "ASCII profile image not available".to_string());

        // Load posts from markdown files
        let md_posts = load("posts");
        let posts: Vec<Post> = md_posts
            .into_iter()
            .map(|mp| Post {
                title: mp.title,
                short_title: mp.short_title,
                subtitle: mp.subtitle,
                date: mp.date,
                slug: mp.slug.clone(),
                tags: mp.tags,
                content: mp.excerpt,
                content_html: mp.content_html,
                href: format!("/post/{}", mp.slug),
                series: mp.series,
                series_order: mp.series_order,
            })
            .collect();

        Self {
            posts,
            categories: vec![
                "Software".to_string(),
                "Network".to_string(),
                "Security".to_string(),
                "Hardware".to_string(),
            ],
            about_content: "I press buttons.".to_string(),
            about_ascii_art: profile_ascii,
            welcome_content: "Haiiiiiii welcome to my site lol".to_string(),
        }
    }
}
