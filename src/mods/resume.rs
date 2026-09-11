//! Downloadable resume (PDF + DOCX), implementing the "Software engineering
//! resume" Claude Design project (`Resume.dc.html`) — a black-terminal-themed
//! one-pager set in the site's own Departure Mono, with its own curated
//! content (distinct from the friendlier `/about` bio; this is the ATS/
//! recruiter-facing document, not derived from `about::experience()`).
//!
//! Colors and type sizes are carried over from that design's
//! `_ds/.../tokens/{colors,typography}.css`. Identity is pinned to the
//! canonical zoa.sh persona regardless of which domain the request came in
//! on — a resume shouldn't fork per-vanity-domain.

use docx_rs::{Docx, Paragraph, Run, RunFonts};
use printpdf::*;
use std::io::{BufWriter, Cursor};

// ── content (from Resume.dc.html) ───────────────────────────────────────────

const NAME: &str = "ZOA HICKENLOOPER";
const TAGLINE: &str = "network & software & linux & ai engineer · low-level systems";
const EMAIL: &str = "zoa@zoa.sh";
const PHONE: &str = "+1 (872) 666-1337";
const WEB: &str = "zoa.sh";
const GITHUB_HANDLE: &str = "vxfemboy";
const LINKEDIN_HANDLE: &str = "vxfemboy";
const ASN: &str = "AS214806";

const WHOAMI: &str = "Systems and software engineer bridging carrier-grade networking (founder/operator of \
AS214806), high-throughput distributed systems in Rust and Go, autonomous AI agent runtimes, \
and offensive security. Proven track record designing fault-tolerant anycast infrastructure, \
enterprise breach-and-attack simulation engines, and cited RAG pipelines. Day-to-day I write \
Rust, Go, Python, and TypeScript from bare-metal edge nodes up to distributed application runtimes.";

const WHOAMI_ASIDE: &str =
    "// i run BGP in production and think about it in the shower. the routing tables are beautiful.";

pub(crate) const SKILLS: &[(&str, &str)] = &[
    (
        "languages",
        "Rust · Go · C/C++ · Python · TypeScript · JavaScript · WebAssembly · Bash · SQL",
    ),
    (
        "systems / infra",
        "Linux systems & low-level architecture · eBPF & XDP · ZFS storage pools · KVM & Incus containers · bare-metal Dell/Supermicro · Docker",
    ),
    (
        "networking",
        "BGP (BIRD/OpenBGPd) · Anycast traffic engineering & edge POPs · OSPF & BFD sub-second failover · WireGuard & GRE · Knot DNS · TCP/IP socket tuning",
    ),
    (
        "backend / dist",
        "Tokio async actor pipelines · Actix-web · PostgreSQL (streaming physical WAL replication & failover) · Redis caching/auth · Lock-free concurrency & MPSC messaging",
    ),
    (
        "agents / ai",
        "Autonomous multi-agent harnesses · MCP servers · Agentic RAG (hybrid BM25/semantic) · Claude Code skills & plugins · LLM fine-tuning (LoRA, evals)",
    ),
    (
        "security / crypto",
        "Offensive security & pentesting · Breach & attack simulation · Monero (XMR) RPC daemon failovers · secp256k1 & AES-GCM steganography · SOPS & age",
    ),
    (
        "cloud / devops",
        "Caddy reverse proxies · Ansible & Terraform IaC · GitHub Actions CI/CD · MinIO S3 · AWS · Prometheus observability",
    ),
];

struct Job {
    title: &'static str,
    period: &'static str,
    org: &'static str,
    bullets: &'static [&'static str],
}

const EXPERIENCE: &[Job] = &[
    Job {
        title: "Founder & Chief Technology Officer",
        period: "2024 — present",
        org: "FCN LLC · Autonomous System AS214806",
        bullets: &[
            "Architected a multi-homed BGP anycast network across edge POPs using BIRD, BFD sub-second failover, and WireGuard/GRE; maintained 99.999% availability and cut transit latency by 32%.",
            "Engineered high-throughput proxy routing engines and network translation daemons in Rust/Tokio, processing millions of concurrent packet streams with zero-copy buffer pooling.",
            "Designed and shipped autonomous LLM agent execution harnesses (kibble, collar) featuring permission-gated tool loops, MCP server interfaces, and hybrid BM25/vector cited RAG.",
        ],
    },
    Job {
        title: "Full-Stack & Security Software Engineer",
        period: "2023 — 2024",
        org: "OccamSec",
        bullets: &[
            "Engineered core components of InCenter, an enterprise breach-and-attack simulation platform covering web, network, and cloud security testing for Fortune 500 clients.",
            "Built automated vulnerability correlation and ML-assisted validation pipelines (+40% detection accuracy, -30% false positives); automated AWS deployments via Terraform/Ansible.",
        ],
    },
    Job {
        title: "Network Software Engineer",
        period: "2022 — 2023",
        org: "IPRoyal",
        bullets: &[
            "Built distributed connection pooling and dynamic load balancing across high-throughput proxy infrastructure serving 10M+ daily requests, with automated monitoring and failover.",
        ],
    },
    Job {
        title: "Embedded Linux Engineer",
        period: "2021 — 2022",
        org: "Filmtek Cloud",
        bullets: &[
            "Shipped custom embedded Linux / OpenWRT firmware (RK3399) and in-house VPN infrastructure; ran internal & external penetration testing and vulnerability remediation.",
        ],
    },
    Job {
        title: "earlier",
        period: "2019 — 2021",
        org: "IT Engineer, Goldman Sachs (UNIX/Linux, Citrix/VMware) · Server Engineer, AWS / Foxconn (data-center buildout + Python automation)",
        bullets: &[],
    },
];

pub(crate) struct Project {
    pub(crate) name: &'static str,
    pub(crate) desc: &'static str,
    pub(crate) url: &'static str,
}

pub(crate) const PROJECTS: &[Project] = &[
    Project { name: "yip", desc: "invisible low-latency P2P mesh VPN in Rust; Reed–Solomon FEC loss-recovery, DPI-silent obfuscation (nDPI-proven), NAT hole-punching.", url: "github.com/femboyisp/yip" },
    Project { name: "kibble", desc: "Rust knowledge/data platform; agentic cited RAG, hybrid BM25+semantic search, MCP server, SSRF-guarded ingestion.", url: "github.com/femboyisp/kibble" },
    Project { name: "collar", desc: "Rust TUI harness for a coding agent; permission-gated tool loop, multi-provider streaming (Anthropic / OpenAI-compatible).", url: "github.com/femboyisp/collar" },
    Project { name: "purroute", desc: "auto-detecting proxy router/gateway in Rust; sniffs SOCKS4/5 · HTTP(S) inbound, translates + multi-hop chains upstreams with tag-based exit selection and per-user auth/bandwidth.", url: "github.com/femboyisp/purroute" },
    Project { name: "ghostport", desc: "firewall & traffic-manipulation framework for security research and pentesting; custom packet crafting + protocol analysis.", url: "github.com/vxfemboy/ghostport" },
    Project { name: "socks.cat", desc: "privacy-first residential proxy service; zero-JS SSR frontend + JSON API, Monero payments, anonymous token accounts, reseller API.", url: "github.com/femboyisp/socks.cat-web" },
    Project { name: "purrcrypt", desc: "secp256k1 + AES-256-GCM crypto tool with steganographic encoding (ECDH key exchange) for plausible deniability.", url: "github.com/vxfemboy/purrcrypt" },
];

const EDUCATION: &[(&str, &str, &str)] = &[
    (
        "Salt Lake Community College",
        "Network Engineering",
        "2023 — 2025",
    ),
    (
        "Canyons Technical Education Center",
        "Computer Engineering Program",
        "2016 — 2018",
    ),
];

const FOOTER: &str =
    "(c) vxfemboy · open source / privacy advocate · authorized to work in the US // EOF";

// ── colors (tokens/colors.css, terminal theme) ──────────────────────────────

type Rgb32 = (f32, f32, f32);
const BG: Rgb32 = (0.0, 0.0, 0.0);
const INK: Rgb32 = (1.0, 1.0, 1.0);
const DIM: Rgb32 = (0.784, 0.784, 0.784); // #c8c8c8
const DIM2: Rgb32 = (0.671, 0.698, 0.749); // #abb2bf
const COMMENT: Rgb32 = (0.420, 0.455, 0.510); // #6b7482
const TREE: Rgb32 = (0.361, 0.388, 0.439); // #5c6370
const LINK: Rgb32 = (0.2, 0.667, 1.0); // #33aaff
const GREEN: Rgb32 = (0.596, 0.765, 0.475); // #98c379
const CYAN: Rgb32 = (0.337, 0.714, 0.761); // #56b6c2

// Departure Mono's measured advance (350/550 em units — confirmed monospace
// across the glyph set) rather than assuming Courier's 0.6.
const FONT_RATIO: f32 = 350.0 / 550.0;
const PT_TO_MM: f32 = 0.352_778;

const PAGE_W: f32 = 215.9; // US Letter
const PAGE_H: f32 = 279.4;
const MARGIN: f32 = 12.7; // 0.5in, matching the design's doc-page margin

/// Decoded once from `static/resume-assets/*-icon.png` (solid black
/// background matching the resume's page, so no alpha channel is needed).
struct LoadedIcon {
    w: u32,
    h: u32,
    rgb: Vec<u8>,
}

fn load_icon(path: &str) -> LoadedIcon {
    // `::image` (absolute crate path): `printpdf::*` glob-imports its own
    // `image` submodule, which would otherwise shadow the `image` crate.
    let img = ::image::open(path)
        .unwrap_or_else(|e| panic!("failed to load resume icon {path}: {e}"))
        .to_rgb8();
    let (w, h) = img.dimensions();
    LoadedIcon {
        w,
        h,
        rgb: img.into_raw(),
    }
}

enum RightPart<'a> {
    Text(&'a str, Rgb32),
    Icon(&'a LoadedIcon),
}

struct PdfWriter {
    doc: PdfDocumentReference,
    layer: PdfLayerReference,
    font: IndirectFontRef,
    y: f32,
    width: f32,
}

impl PdfWriter {
    fn new() -> Self {
        let (doc, page, layer) = PdfDocument::new(
            "Zoa Hickenlooper - Resume",
            Mm(PAGE_W),
            Mm(PAGE_H),
            "Layer 1",
        );
        let font_bytes = std::fs::read("static/fonts/DepartureMono-Regular.otf")
            .expect("Departure Mono font asset missing");
        let font = doc
            .add_external_font(Cursor::new(font_bytes))
            .expect("failed to embed Departure Mono");
        let layer_ref = doc.get_page(page).get_layer(layer);
        let mut w = Self {
            doc,
            layer: layer_ref,
            font,
            y: PAGE_H - MARGIN,
            width: PAGE_W - 2.0 * MARGIN,
        };
        w.fill_bg();
        w
    }

    fn fill_bg(&mut self) {
        self.layer
            .set_fill_color(Color::Rgb(Rgb::new(BG.0, BG.1, BG.2, None)));
        let rect =
            Rect::new(Mm(0.0), Mm(0.0), Mm(PAGE_W), Mm(PAGE_H)).with_mode(path::PaintMode::Fill);
        self.layer.add_rect(rect);
    }

    fn ensure_room(&mut self, needed: f32) {
        if self.y - needed < MARGIN {
            let (page, layer) = self.doc.add_page(Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
            self.layer = self.doc.get_page(page).get_layer(layer);
            self.y = PAGE_H - MARGIN;
            self.fill_bg();
        }
    }

    fn char_w(&self, size: f32) -> f32 {
        size * FONT_RATIO * PT_TO_MM
    }

    fn char_budget(&self, size: f32) -> usize {
        (self.width / self.char_w(size)).floor() as usize
    }

    fn line_h(&self, size: f32) -> f32 {
        size * PT_TO_MM * 1.5
    }

    /// One or more colored runs concatenated left-to-right on one baseline
    /// (monospace, so x-advance is a straight char count), then advance y.
    fn segs(&mut self, segments: &[(&str, Rgb32)], size: f32) {
        self.ensure_room(self.line_h(size));
        let cw = self.char_w(size);
        let mut x = MARGIN;
        for (text, color) in segments {
            self.layer
                .set_fill_color(Color::Rgb(Rgb::new(color.0, color.1, color.2, None)));
            self.layer
                .use_text(*text, size, Mm(x), Mm(self.y), &self.font);
            x += text.chars().count() as f32 * cw;
        }
        self.y -= self.line_h(size);
    }

    fn text(&mut self, s: &str, size: f32, color: Rgb32) {
        self.segs(&[(s, color)], size);
    }

    /// Left segments + one right-aligned segment on the same baseline.
    fn row(&mut self, left: &[(&str, Rgb32)], right: &str, right_color: Rgb32, size: f32) {
        self.ensure_room(self.line_h(size));
        let cw = self.char_w(size);
        let mut x = MARGIN;
        for (text, color) in left {
            self.layer
                .set_fill_color(Color::Rgb(Rgb::new(color.0, color.1, color.2, None)));
            self.layer
                .use_text(*text, size, Mm(x), Mm(self.y), &self.font);
            x += text.chars().count() as f32 * cw;
        }
        let right_x = MARGIN + self.width - right.chars().count() as f32 * cw;
        self.layer.set_fill_color(Color::Rgb(Rgb::new(
            right_color.0,
            right_color.1,
            right_color.2,
            None,
        )));
        self.layer
            .use_text(right, size, Mm(right_x), Mm(self.y), &self.font);
        self.y -= self.line_h(size);
    }

    /// Places `icon` so its vertical center roughly matches the text
    /// baseline of a `size`-pt line, `height_mm` tall, bottom-left at
    /// (x_mm, y_mm-ish). Returns the icon's rendered width in mm.
    fn draw_icon(&mut self, icon: &LoadedIcon, x_mm: f32, size: f32, height_mm: f32) -> f32 {
        let aspect = icon.w as f32 / icon.h as f32;
        let dpi = 300.0;
        let native_h_mm = icon.h as f32 / dpi * 25.4;
        let scale = height_mm / native_h_mm;
        let width_mm = height_mm * aspect;
        let y_mm = self.y - (height_mm - size * PT_TO_MM) / 2.0 - size * PT_TO_MM * 0.15;
        let xobject = ImageXObject {
            width: Px(icon.w as usize),
            height: Px(icon.h as usize),
            color_space: ColorSpace::Rgb,
            bits_per_component: ColorBits::Bit8,
            interpolate: true,
            image_data: icon.rgb.clone(),
            image_filter: None,
            smask: None,
            clipping_bbox: None,
        };
        Image::from(xobject).add_to_layer(
            self.layer.clone(),
            ImageTransform {
                translate_x: Some(Mm(x_mm)),
                translate_y: Some(Mm(y_mm)),
                scale_x: Some(scale),
                scale_y: Some(scale),
                dpi: Some(dpi),
                ..Default::default()
            },
        );
        width_mm
    }

    /// Right-aligned row mixing colored text runs and icon images.
    fn right_mixed(&mut self, parts: &[RightPart], size: f32) {
        self.ensure_room(self.line_h(size));
        let cw = self.char_w(size);
        let total: f32 = parts
            .iter()
            .map(|p| match p {
                RightPart::Text(s, _) => s.chars().count() as f32 * cw,
                RightPart::Icon(icon) => {
                    (size * PT_TO_MM * 1.15) * (icon.w as f32 / icon.h as f32)
                }
            })
            .sum();
        let mut x = MARGIN + self.width - total;
        for part in parts {
            match part {
                RightPart::Text(s, color) => {
                    self.layer
                        .set_fill_color(Color::Rgb(Rgb::new(color.0, color.1, color.2, None)));
                    self.layer.use_text(*s, size, Mm(x), Mm(self.y), &self.font);
                    x += s.chars().count() as f32 * cw;
                }
                RightPart::Icon(icon) => {
                    let h = size * PT_TO_MM * 1.15;
                    let w = self.draw_icon(icon, x, size, h);
                    x += w;
                }
            }
        }
        self.y -= self.line_h(size);
    }

    fn divider(&mut self) {
        let size = 8.5;
        let bar = "═".repeat(self.char_budget(size));
        self.text(&bar, size, TREE);
    }

    fn gap(&mut self, mm: f32) {
        self.y -= mm;
    }

    /// `$ <cmd>` section header in the design's green-prompt style.
    fn cmd(&mut self, cmd: &str) {
        self.gap(2.0);
        self.segs(&[("$ ", GREEN), (cmd, INK)], 8.5);
        self.gap(1.2);
    }

    /// Word-wrapped body text at a left indent, single color.
    fn wrapped(&mut self, s: &str, size: f32, indent: f32, color: Rgb32) {
        let cw = self.char_w(size);
        let max_chars = ((self.width - indent) / cw).floor() as usize;
        let mut cur = String::new();
        for word in s.split_whitespace() {
            if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > max_chars {
                self.emit_indented(&cur, size, indent, color);
                cur.clear();
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        if !cur.is_empty() {
            self.emit_indented(&cur, size, indent, color);
        }
    }

    fn emit_indented(&mut self, s: &str, size: f32, indent: f32, color: Rgb32) {
        self.ensure_room(self.line_h(size));
        self.layer
            .set_fill_color(Color::Rgb(Rgb::new(color.0, color.1, color.2, None)));
        self.layer
            .use_text(s, size, Mm(MARGIN + indent), Mm(self.y), &self.font);
        self.y -= self.line_h(size);
    }

    fn finish(self) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut writer = BufWriter::new(&mut buf);
            self.doc.save(&mut writer).unwrap();
        }
        buf
    }
}

pub fn render_pdf() -> Vec<u8> {
    let mut w = PdfWriter::new();

    // Prompt line
    w.segs(
        &[
            ("zoa@zoa.sh", GREEN),
            (":", COMMENT),
            ("~", LINK),
            ("$ curl zoa.sh/about", COMMENT),
        ],
        8.0,
    );
    w.gap(1.0);
    w.divider();

    // Header: name/tagline left, contact block right-ish (right-aligned rows)
    w.text(NAME, 19.0, INK);
    w.text(TAGLINE, 8.7, DIM2);
    w.gap(1.5);
    let gh_icon = load_icon("static/resume-assets/github-icon.png");
    let li_icon = load_icon("static/resume-assets/linkedin-icon.png");

    w.row(&[], &format!("{} · {}", EMAIL, PHONE), DIM, 8.0);
    w.right_mixed(
        &[
            RightPart::Text(&format!("{} · ", WEB), DIM),
            RightPart::Icon(&gh_icon),
            RightPart::Text(&format!(" {}", GITHUB_HANDLE), DIM),
        ],
        8.0,
    );
    w.right_mixed(
        &[
            RightPart::Icon(&li_icon),
            RightPart::Text(&format!(" {} · {}", LINKEDIN_HANDLE, ASN), DIM),
        ],
        8.0,
    );
    w.gap(1.0);
    w.divider();
    w.gap(2.5);

    // whoami
    w.cmd("whoami");
    w.wrapped(WHOAMI, 8.5, 0.0, DIM);
    w.gap(0.8);
    w.text(WHOAMI_ASIDE, 8.5, COMMENT);

    // skills — two-column: cyan label, wrapped dim value
    w.cmd("cat skills.txt");
    let label_w = 29.0;
    for (label, value) in SKILLS {
        w.ensure_room(w.line_h(8.5));
        w.layer
            .set_fill_color(Color::Rgb(Rgb::new(CYAN.0, CYAN.1, CYAN.2, None)));
        w.layer.use_text(*label, 8.5, Mm(MARGIN), Mm(w.y), &w.font);
        let saved_y = w.y;
        let cw = w.char_w(8.5);
        let max_chars = ((w.width - label_w) / cw).floor() as usize;
        let mut lines: Vec<String> = vec![String::new()];
        for word in value.split_whitespace() {
            let fits = {
                let cur = lines.last().unwrap();
                cur.is_empty() || cur.chars().count() + 1 + word.chars().count() <= max_chars
            };
            if !fits {
                lines.push(String::new());
            }
            let cur = lines.last_mut().unwrap();
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        w.y = saved_y;
        for (i, line) in lines.iter().enumerate() {
            if i > 0 {
                w.ensure_room(w.line_h(8.5));
            }
            w.layer
                .set_fill_color(Color::Rgb(Rgb::new(DIM.0, DIM.1, DIM.2, None)));
            w.layer
                .use_text(line.as_str(), 8.5, Mm(MARGIN + label_w), Mm(w.y), &w.font);
            w.y -= w.line_h(8.5);
        }
    }

    // experience
    w.cmd("git log --oneline experience/");
    for (i, job) in EXPERIENCE.iter().enumerate() {
        let connector = if i == EXPERIENCE.len() - 1 {
            "└─ "
        } else {
            "├─ "
        };
        w.row(
            &[(connector, TREE), (job.title, INK)],
            job.period,
            CYAN,
            8.5,
        );
        w.wrapped(job.org, 8.5, 3.0, GREEN);
        for bullet in job.bullets {
            w.wrapped(&format!("• {}", bullet), 8.5, 3.5, DIM);
        }
        w.gap(1.5);
    }

    // projects
    w.cmd("ls projects/ — selected open source");
    for p in PROJECTS {
        w.wrapped(&format!("{} — {} {}", p.name, p.desc, p.url), 8.5, 0.0, DIM);
        w.gap(0.5);
    }

    // education
    w.cmd("cat education.txt");
    for (school, program, period) in EDUCATION {
        w.row(
            &[(*school, INK), (" — ", DIM), (*program, DIM2)],
            period,
            CYAN,
            8.5,
        );
    }

    w.gap(2.0);
    w.text(FOOTER, 8.0, COMMENT);

    w.finish()
}

pub fn render_docx() -> Vec<u8> {
    let mono = || RunFonts::new().ascii("Consolas");
    let heading = |text: String| {
        Paragraph::new().add_run(
            Run::new()
                .add_text(text)
                .bold()
                .size(24)
                .color("33AAFF")
                .fonts(mono()),
        )
    };
    let body =
        |text: String| Paragraph::new().add_run(Run::new().add_text(text).size(19).fonts(mono()));
    let dim = |text: String| {
        Paragraph::new().add_run(
            Run::new()
                .add_text(text)
                .size(19)
                .color("666666")
                .fonts(mono()),
        )
    };

    let mut docx = Docx::new()
        .add_paragraph(
            Paragraph::new().add_run(Run::new().add_text(NAME).bold().size(40).fonts(mono())),
        )
        .add_paragraph(body(TAGLINE.to_string()))
        .add_paragraph(dim(format!("{} · {}", EMAIL, PHONE)))
        .add_paragraph(dim(format!(
            "{} · github.com/{} · linkedin.com/in/{} · {}",
            WEB, GITHUB_HANDLE, LINKEDIN_HANDLE, ASN
        )))
        .add_paragraph(Paragraph::new())
        .add_paragraph(heading("WHOAMI".to_string()))
        .add_paragraph(body(WHOAMI.to_string()))
        .add_paragraph(Paragraph::new())
        .add_paragraph(heading("SKILLS".to_string()));

    for (label, value) in SKILLS {
        docx = docx.add_paragraph(
            Paragraph::new()
                .add_run(
                    Run::new()
                        .add_text(format!("{}: ", label))
                        .bold()
                        .size(19)
                        .fonts(mono()),
                )
                .add_run(Run::new().add_text(*value).size(19).fonts(mono())),
        );
    }

    docx = docx
        .add_paragraph(Paragraph::new())
        .add_paragraph(heading("EXPERIENCE".to_string()));
    for job in EXPERIENCE {
        docx = docx
            .add_paragraph(
                Paragraph::new()
                    .add_run(Run::new().add_text(job.title).bold().size(21).fonts(mono()))
                    .add_run(
                        Run::new()
                            .add_text(format!("  ({})", job.period))
                            .italic()
                            .size(18)
                            .fonts(mono()),
                    ),
            )
            .add_paragraph(dim(job.org.to_string()));
        for bullet in job.bullets {
            docx = docx.add_paragraph(body(format!("• {}", bullet)));
        }
        docx = docx.add_paragraph(Paragraph::new());
    }

    docx = docx.add_paragraph(heading("PROJECTS".to_string()));
    for p in PROJECTS {
        docx = docx.add_paragraph(
            Paragraph::new()
                .add_run(
                    Run::new()
                        .add_text(format!("{} — ", p.name))
                        .bold()
                        .size(19)
                        .fonts(mono()),
                )
                .add_run(
                    Run::new()
                        .add_text(format!("{} ", p.desc))
                        .size(19)
                        .fonts(mono()),
                )
                .add_run(
                    Run::new()
                        .add_text(p.url)
                        .color("1657C7")
                        .size(19)
                        .fonts(mono()),
                ),
        );
    }

    docx = docx
        .add_paragraph(Paragraph::new())
        .add_paragraph(heading("EDUCATION".to_string()));
    for (school, program, period) in EDUCATION {
        docx = docx.add_paragraph(
            Paragraph::new()
                .add_run(
                    Run::new()
                        .add_text(format!("{} — {}", school, program))
                        .size(19)
                        .fonts(mono()),
                )
                .add_run(
                    Run::new()
                        .add_text(format!("  ({})", period))
                        .italic()
                        .size(18)
                        .fonts(mono()),
                ),
        );
    }

    let mut cursor = Cursor::new(Vec::new());
    docx.build().pack(&mut cursor).unwrap();
    cursor.into_inner()
}
