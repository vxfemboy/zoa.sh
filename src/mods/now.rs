//! Content for the `/now` page (nownownow.com style) — what Zoa is focused on
//! right now, rendered as responsive ASCII boxes. Update the date + content when
//! things change.

use crate::mods::about::section;
use crate::mods::{BoxSizes, Site};

/// Bump this when you update the page (nownownow convention shows a date).
const UPDATED: &str = "june 2026";

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Renders one paragraph's lines as `<p>`/`<br>`, leaving inline `<a>` tags
/// (already-escaped HTML from `Site::apply`) untouched.
fn render_paragraph(body: &str) -> String {
    body.split("\n\n")
        .map(|para| {
            let lines: Vec<String> = para
                .lines()
                .map(|line| {
                    if line.contains('<') {
                        line.to_string()
                    } else {
                        esc(line)
                    }
                })
                .collect();
            format!("<p>{}</p>", lines.join("<br>"))
        })
        .collect::<Vec<_>>()
        .join("")
}

/// The `/now` content embedded on `/about`, directly under the hyfetch/uses
/// box. Same `zoa ~ ❤ <cmd>` prompt convention as that box.
pub fn now_html(site: &Site) -> String {
    let cards: Vec<(&str, String)> = vec![
        (
            "BUILDING",
            "Femboy Cyber Networks -- the ISP. BGP peering, fiber, customer ops, upstream wrangling. the ASN is live and i think about routing in the shower.\n\n{domain} -- this site. rust, wasm, a curl/ansi mode, an auto-updating ansi pfp. always tinkering.".to_string(),
        ),
        (
            "RESEARCH",
            "applied AI on the side -- LLM fine-tuning, eval harnesses, training-observability infra. research is just breaking things on purpose and writing down what fell out.".to_string(),
        ),
        (
            "AVAILABLE",
            "open to interesting problems -- low-level, networking, kernels, AI infra, security. if it's weird and hard, even better.\n\n→ <a href=\"mailto:{email}\">{email}</a>".to_string(),
        ),
    ];

    let mut sections = String::new();
    for (title, body) in &cards {
        sections.push_str(&format!(
            "<div class=\"now-section\"><h3 class=\"now-section-title\">{}</h3>{}</div>",
            esc(title),
            render_paragraph(&site.apply(body))
        ));
    }

    format!(
        "<div class=\"hyfetch-prompt\">\
         <span class=\"hyfetch-user\">zoa</span> \
         <span class=\"hyfetch-path\">~</span> \
         <span class=\"hyfetch-heart\">❤</span> \
         <span class=\"hyfetch-cmd\">now</span></div>\
         <div class=\"now-inner\">\
         <div class=\"now-content\">updated: {UPDATED}{}</div>\
         </div>",
        sections
    )
}

pub fn now_boxes(site: &Site) -> Vec<BoxSizes> {
    let intro = format!(
        "what i'm actually doing right now. this is a /now page (see nownownow.com) -- it changes as i do.\n\nupdated: {UPDATED}"
    );

    let cards: Vec<(&str, String)> = vec![
        ("NOW", intro),
        (
            "BUILDING",
            "Femboy Cyber Networks -- the ISP. BGP peering, fiber, customer ops, upstream wrangling. the ASN is live and i think about routing in the shower.\n\n{domain} -- this site. rust, wasm, a curl/ansi mode, an auto-updating ansi pfp. always tinkering.".to_string(),
        ),
        (
            "RESEARCH",
            "applied AI on the side -- LLM fine-tuning, eval harnesses, training-observability infra. research is just breaking things on purpose and writing down what fell out.".to_string(),
        ),
        (
            "AVAILABLE",
            "open to interesting problems -- low-level, networking, kernels, AI infra, security. if it's weird and hard, even better.\n\n→ <a href=\"mailto:{email}\">{email}</a>".to_string(),
        ),
    ];
    cards
        .iter()
        .map(|(title, body)| section(title, &site.apply(body)))
        .collect()
}
