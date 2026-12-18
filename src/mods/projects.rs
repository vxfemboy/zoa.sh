//! Content for the `/projects` page — portfolio cards, rendered as responsive
//! ASCII boxes (reusing the `/about` section builder). Full voice retained.

use crate::mods::about::section;
use crate::mods::{BoxSizes, Site};

/// One bordered card per project, newest/most-notable first.
pub fn project_boxes(site: &Site) -> Vec<BoxSizes> {
    let projects: &[(&str, &str)] = &[
        (
            "FEMBOY CYBER NETWORKS",
            "an ISP that actually gives a damn. · live\n\n\
             BGP peering, fiber, upstream wrangling, customer ops. yes the name is real. yes the ASN is live. yes the routing tables are beautiful and i am very normal about them.\n\n\
             stack: BGP · fiber · linux · rust\n\
             → <a href=\"https://github.com/vxfemboy\" target=\"_blank\" rel=\"noopener\">github.com/vxfemboy</a>\n\n\
             deep dives:\n\
             • <a href=\"/post/blackwall-active-defense-anycast-firewall\">the anycast active-defense firewall</a>\n\
             • <a href=\"/post/debugging-dead-route-bgp-cutover-port-80-drop\">a BGP cutover that dropped port 80</a>\n\
             • <a href=\"/post/anycast-resilience-when-an-edge-pop-vanishes\">what happens when an edge POP vanishes</a>",
        ),
        (
            "PURROUTE & PROXY INFRASTRUCTURE",
            "auto-detecting multi-hop proxy router & residential gateway. · live\n\n\
             sniffs inbound protocols (SOCKS4/5, HTTP/HTTPS), translates, and multi-hop chains across residential upstreams. features tag-based exit node selection, bandwidth quotas, and automated Monero billing integration.\n\n\
             stack: rust · tokio · socks5 · anycast · monero\n\
             → <a href=\"https://github.com/femboyisp/purroute\" target=\"_blank\" rel=\"noopener\">github.com/femboyisp/purroute</a>",
        ),
        (
            "KIBBLE & COLLAR (AGENTIC SUITE)",
            "autonomous coding agent harness & cited RAG knowledge engine. · live\n\n\
             kibble delivers hybrid BM25 + semantic vector search with citation verification, MCP server endpoints, and SSRF-guarded scraping. collar provides a terminal TUI tool-execution harness with strict permission gating.\n\n\
             stack: rust · mcp · tokio · llm · rag\n\
             → <a href=\"https://github.com/femboyisp/kibble\" target=\"_blank\" rel=\"noopener\">github.com/femboyisp/kibble</a>\n\
             → <a href=\"https://github.com/femboyisp/collar\" target=\"_blank\" rel=\"noopener\">github.com/femboyisp/collar</a>",
        ),
        (
            "ZOA.SH",
            "the site you're looking at right now. · rust + wasm\n\n\
             actix-web rendering responsive ascii boxes, a wasm cat that chases your cursor, a markdown blog with syntax highlighting, and a curl/ansi mode -- run `curl {domain}` and the whole site renders in your terminal. the pfp is my github avatar converted to truecolor half-block ansi, from source.\n\n\
             stack: rust · actix-web · wasm · syntect\n\
             → <a href=\"https://github.com/vxfemboy/zoa.sh\" target=\"_blank\" rel=\"noopener\">github.com/vxfemboy/zoa.sh</a>\n\
             → or just: curl {domain}",
        ),
        (
            "AI AUTOMATION CO.",
            "solo-built + sold an AI automation + marketing company. · acquired\n\n\
             reverse-engineered platform APIs, ran stable diffusion pipelines before \"generative AI\" was a buzzword anyone used, conversational agents handling inbound DMs, hands-free multi-platform posting + automated payouts. ran it all from my bed until someone made an offer on the whole thing.\n\n\
             stack: python · stable diffusion · LLMs · automation\n\
             → details under NDA. \"before it was cool.\"",
        ),
        (
            "INCENTER @ OCCAMSEC",
            "automated breach-and-attack simulation platform. · shipped\n\n\
             frontend + backend for InCenter, covering web, network, and cloud security. deployed and configured the infra on AWS with terraform + ansible.\n\n\
             stack: typescript · rust · aws · terraform · ansible",
        ),
    ];
    projects
        .iter()
        .map(|(title, body)| section(title, &site.apply(body)))
        .collect()
}
