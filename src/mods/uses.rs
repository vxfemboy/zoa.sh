//! A static `hyfetch` system-info block: the Void Linux logo ASCII art is
//! transcribed verbatim (exact glyphs + exact RGB) from a real `hyfetch` run
//! captured through a pty (its true-color `\x1b[38;2;R;G;Bm` codes parsed
//! straight into `ART` below — not redrawn/approximated by hand). The info
//! panel values are a specific captured snapshot, matching the original
//! screenshot. Rendered as HTML (not a monospace `<pre>` ascii-box like the
//! rest of the site) so the art and info panel can sit side-by-side and
//! reflow on narrow viewports. Shared by `/about` (a box under Experience)
//! and `/uses` (the whole page) — both render this same static snapshot;
//! this is a vanity snapshot of Zoa's own machine, not live introspection.

const INFO: &[(&str, &str)] = &[
    ("Host", "zoa@scratchpad"),
    ("Machine", "Framework Laptop 13"),
    ("Distro", "Void Linux (Musl)"),
    ("WM", "niri (Wayland)"),
    ("Shell", "zsh"),
    ("Editor", "neovim"),
    ("Terminal", "kitty"),
    ("CPU", "AMD Ryzen 5 7640U"),
    ("GPU", "Radeon 760M Graphics (12)"),
    ("Memory", "32.2 GB"),
];

/// The Void Linux logo, transcribed verbatim (glyph-for-glyph, color-for-
/// color) from a real `hyfetch` run captured in a pty — see the module docs.
/// Not a hand-drawn approximation: every segment's text and RGB below is
/// exactly what hyfetch/neofetch emitted (`\x1b[38;2;R;G;Bm`).
#[derive(Clone, Copy)]
enum Tone {
    Purple,
    Grey,
    Yellow,
}

impl Tone {
    fn class(self) -> &'static str {
        match self {
            Tone::Purple => "hyfetch-purple",
            Tone::Grey => "hyfetch-grey",
            Tone::Yellow => "hyfetch-yellow",
        }
    }
}

type Seg = (&'static str, Tone);

const ART: &[&[Seg]] = &[
    &[(
        "                        ..........                        ",
        Tone::Purple,
    )],
    &[(
        "                   .::::::::::::::::::..                  ",
        Tone::Purple,
    )],
    &[(
        "               ..:::::::::::::::::::::::::.               ",
        Tone::Purple,
    )],
    &[(
        "                '::::::::::::::::::::::::::::.            ",
        Tone::Purple,
    )],
    &[(
        "                  ':::::''      '':::::::::::::.          ",
        Tone::Purple,
    )],
    &[
        ("         ..         ", Tone::Grey),
        ("'                '':::::::::.         ", Tone::Purple),
    ],
    &[
        ("        .||.                            ", Tone::Grey),
        ("':::::::::        ", Tone::Purple),
    ],
    &[
        ("       .|||||.                            ", Tone::Grey),
        ("'::::::::       ", Tone::Purple),
    ],
    &[
        ("      .|||||||:                             ", Tone::Grey),
        ("::::::::      ", Tone::Purple),
    ],
    &[
        ("      |||||||:          ", Tone::Grey),
        (".::::::::.           ::::::::     ", Tone::Purple),
    ],
    &[
        (" ######", Tone::Yellow),
        ("||||||'   ", Tone::Grey),
        ("##^ v##########v", Tone::Yellow),
        ("::. ", Tone::Purple),
        ("#####  #############v", Tone::Yellow),
    ],
    &[
        ("  ######", Tone::Yellow),
        ("||||| ", Tone::Grey),
        ("##^ v####", Tone::Yellow),
        ("::::::", Tone::Purple),
        ("####v", Tone::Yellow),
        ("::", Tone::Purple),
        ("#####  #####", Tone::Yellow),
        (":::::", Tone::Purple),
        ("#####", Tone::Yellow),
    ],
    &[
        ("   ######", Tone::Yellow),
        ("||", Tone::Grey),
        ("##^   #####", Tone::Yellow),
        ("::::::", Tone::Purple),
        ("#####", Tone::Yellow),
        ("::", Tone::Purple),
        ("#####  #####", Tone::Yellow),
        (":::::", Tone::Purple),
        ("######", Tone::Yellow),
    ],
    &[
        ("    ######^", Tone::Yellow),
        ("||    ", Tone::Grey),
        ("#####", Tone::Yellow),
        (":::::", Tone::Purple),
        ("####^", Tone::Yellow),
        ("::", Tone::Purple),
        ("#####  #####", Tone::Yellow),
        (":::::", Tone::Purple),
        ("#####^ ", Tone::Yellow),
    ],
    &[
        ("     ##^", Tone::Yellow),
        ("|||||    ", Tone::Grey),
        ("^###########^", Tone::Yellow),
        (":::", Tone::Purple),
        ("#####  ##############^   ", Tone::Yellow),
    ],
    &[
        ("      |||||||:          ", Tone::Grey),
        ("'::::::::'          .::::::::     ", Tone::Purple),
    ],
    &[
        ("      '|||||||:                            ", Tone::Grey),
        (".::::::::'     ", Tone::Purple),
    ],
    &[
        ("       '|||||||:.                           ", Tone::Grey),
        ("'::::::       ", Tone::Purple),
    ],
    &[
        ("        '||||||||:.                           ", Tone::Grey),
        ("':::        ", Tone::Purple),
    ],
    &[
        (
            "         ':|||||||||.                .          ",
            Tone::Grey,
        ),
        ("'         ", Tone::Purple),
    ],
    &[(
        "           '|||||||||||:...    ...:||||.                  ",
        Tone::Grey,
    )],
    &[(
        "             ':||||||||||||||||||||||||||.                ",
        Tone::Grey,
    )],
    &[(
        "                ':|||||||||||||||||||||||''               ",
        Tone::Grey,
    )],
    &[(
        "                   '':||||||||||||||:''                   ",
        Tone::Grey,
    )],
    &[(
        "                          ''''''                          ",
        Tone::Grey,
    )],
];

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn uses_html() -> String {
    let mut art = String::from("<pre class=\"hyfetch-art\">");
    for line in ART {
        for (text, tone) in *line {
            art.push_str(&format!(
                "<span class=\"{}\">{}</span>",
                tone.class(),
                esc(text)
            ));
        }
        art.push('\n');
    }
    art.push_str("</pre>");

    let mut info = String::from("<div class=\"hyfetch-info\">");
    for (label, value) in INFO {
        info.push_str(&format!(
            "<div class=\"hyfetch-row\"><span class=\"hyfetch-label\">{}</span> <span class=\"hyfetch-dash\">-</span> <span class=\"hyfetch-value\">{}</span></div>",
            esc(label),
            esc(value)
        ));
    }
    info.push_str("</div>");

    format!(
        "<div class=\"hyfetch-prompt\">\
         <span class=\"hyfetch-user\">zoa</span> \
         <span class=\"hyfetch-path\">~</span> \
         <span class=\"hyfetch-heart\">❤</span> \
         <span class=\"hyfetch-cmd\">uses</span></div>\
         <div class=\"hyfetch-inner\">{}{}</div>",
        art, info
    )
}
