use std::fmt::Write;
use std::path::Path;

use pulldown_cmark::{
    CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html,
};

/// Rendered Markdown and the plain text of its first H1, if present.
pub struct Document {
    pub title: Option<String>,
    pub html: String,
    pub has_mermaid: bool,
}

/// Render a document whose source path is absolute. The HTML will live in another directory.
pub fn render_markdown(markdown: &str, source: &Path) -> Document {
    render_with_base(markdown, Some(&directory_url(source)))
}

pub(crate) fn render_with_base(markdown: &str, base: Option<&str>) -> Document {
    let markdown = markdown.trim_start_matches('\u{feff}');
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_GFM
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS;
    let mut title = String::new();
    let mut in_title = false;
    let mut has_mermaid = false;
    let events = Parser::new_ext(markdown, options).map(|mut event| {
        match &mut event {
            Event::Start(Tag::Heading {
                level: HeadingLevel::H1,
                ..
            }) if title.is_empty() => in_title = true,
            Event::End(TagEnd::Heading(_)) => in_title = false,
            Event::Text(text) | Event::Code(text) if in_title => {
                title.push_str(text);
            }
            Event::SoftBreak | Event::HardBreak if in_title => title.push(' '),
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                has_mermaid |= info.split_ascii_whitespace().next() == Some("mermaid");
            }
            Event::Start(Tag::Link { dest_url, .. }) => resolve_url(dest_url, base, false),
            Event::Start(Tag::Image { dest_url, .. }) => resolve_url(dest_url, base, true),
            // Only the trusted template supplies executable HTML.
            Event::Html(raw) | Event::InlineHtml(raw) => return Event::Text(raw.clone()),
            _ => {}
        }
        event
    });
    let mut html = String::new();
    html::push_html(&mut html, events);
    Document {
        title: (!title.trim().is_empty()).then_some(title),
        html,
        has_mermaid,
    }
}

// Validate schemes in both modes. Only previews need a source directory URL.
fn resolve_url(url: &mut CowStr<'_>, base: Option<&str>, image: bool) {
    let dest = url.trim();
    if dest.is_empty() || dest.starts_with(['/', '#', '?']) {
        return;
    }
    let first = dest.split(['/', '?', '#']).next().unwrap_or_default();
    if let Some((scheme, _)) = first.split_once(':') {
        let scheme = scheme.to_ascii_lowercase();
        let allowed = matches!(
            scheme.as_str(),
            "http" | "https" | "file" | "mailto" | "tel"
        ) || (image && scheme == "data");
        if !allowed {
            *url = "".into();
        }
    } else if let Some(base) = base {
        *url = format!("{base}{dest}").into();
    }
}

// Encode the directory only. Markdown destinations can already contain escapes and fragments.
fn directory_url(source: &Path) -> String {
    let parent = source.parent().unwrap_or(Path::new("")).to_string_lossy();
    #[cfg(windows)]
    let parent = parent.trim_start_matches(r"\\?\").replace('\\', "/");
    let mut url = String::from("file://");
    if !parent.starts_with('/') {
        url.push('/');
    }
    for b in parent.bytes() {
        match b {
            b'/' | b':' | b'.' | b'-' | b'_' | b'~' => url.push(b as char),
            b if b.is_ascii_alphanumeric() => url.push(b as char),
            _ => write!(url, "%{b:02X}").unwrap(),
        }
    }
    if !url.ends_with('/') {
        url.push('/');
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(text: &str) -> Document {
        render_markdown(text, Path::new("/docs #1/résumé/intro.md"))
    }

    #[test]
    fn extracts_only_the_first_real_h1() {
        let doc = render(
            "~~~md\n# Example\n~~~\n\n## Subtitle\n\n# *Hello* [world](url) `&` me\n\n# Second",
        );
        assert_eq!(doc.title.as_deref(), Some("Hello world & me"));
        assert!(doc.html.contains("<h1>Second</h1>"));
        assert_eq!(render("Setext\n======").title.as_deref(), Some("Setext"));
        assert!(render("## Heading").title.is_none());
    }

    #[test]
    fn detects_only_fences_with_the_mermaid_language() {
        let doc = render("~~~mermaid title\ngraph LR\n~~~\n\n```rust\nfn main() {}\n```");
        assert!(doc.has_mermaid);
        assert!(doc.html.contains("<code class=\"language-mermaid\">"));
        assert!(!render("Use `mermaid`.\n\n~~~md\n```mermaid\n```\n~~~").has_mermaid);
        assert!(!render("```mermaid-example\ntext\n```").has_mermaid);
    }

    #[test]
    fn hides_frontmatter_and_keeps_the_body() {
        for block in ["---\ntitle: ignored\n---", "+++\ntitle = 'ignored'\n+++"] {
            let doc = render(&format!("{block}\n\n# Visible\n\n~~old~~"));
            assert_eq!(doc.title.as_deref(), Some("Visible"));
            assert!(!doc.html.contains("ignored"));
            assert!(doc.html.contains("<del>old</del>"));
        }
    }

    #[test]
    fn resolves_relative_links_without_rewriting_fragments_or_web_urls() {
        let doc = render("![a](pic.png) [b](../ref.md#here) [c](#here) [d](https://example.org/)");
        assert!(
            doc.html
                .contains("file:///docs%20%231/r%C3%A9sum%C3%A9/pic.png")
        );
        assert!(doc.html.contains("/../ref.md#here"));
        assert!(doc.html.contains("href=\"#here\""));
        assert!(doc.html.contains("href=\"https://example.org/\""));
    }

    #[test]
    fn escapes_embedded_scripts_and_drops_executable_links() {
        let doc = render("<script>alert(1)</script>\n\n[bad](javascript:alert)");
        assert!(!doc.html.contains("<script>"));
        assert!(!doc.html.contains("javascript:"));
    }
}
