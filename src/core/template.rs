use std::path::Path;

use crate::{Document, Metadata};

/// Share one copy of the offline template between the shell and the renderer.
pub static DEFAULT_TEMPLATE: &str = include_str!("../../assets/template.html");

/// Render a preview with its source and creation time in a leading comment.
pub fn render_page(template: &str, document: &Document, metadata: &Metadata) -> String {
    fill_template(
        template,
        document,
        Path::new(&metadata.filename),
        &metadata.comment(),
    )
}

/// Export HTML with relative links intact and no preview metadata.
pub fn render_export(template: &str, markdown: &str, source: &Path) -> String {
    let document = crate::markdown::render_with_base(markdown, None);
    fill_template(template, &document, source, "")
}

// Substitute only original placeholders, never ones in the title or content.
fn fill_template(mut template: &str, document: &Document, source: &Path, header: &str) -> String {
    let title = document.title.as_deref().unwrap_or_else(|| {
        source
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Preview")
    });
    let title = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;");

    // A user's copy of the default template is still a custom template.
    let mut footer = "";
    if !document.has_mermaid
        && std::ptr::eq(template, DEFAULT_TEMPLATE)
        && let Some((before, rest)) = template.split_once("<!-- mark:mermaid -->")
        && let Some((_, after)) = rest.rsplit_once("<!-- /mark:mermaid -->")
    {
        template = before;
        footer = after;
    }
    let mut page = String::with_capacity(
        header.len() + template.len() + footer.len() + title.len() + document.html.len(),
    );
    page.push_str(header);
    while let Some((before, after)) = template.split_once("{{") {
        page.push_str(before);
        if let Some(rest) = after.strip_prefix(" title }}") {
            page.push_str(&title);
            template = rest;
        } else if let Some(rest) = after.strip_prefix(" content }}") {
            page.push_str(&document.html);
            template = rest;
        } else {
            page.push_str("{{");
            template = after;
        }
    }
    page.push_str(template);
    page.push_str(footer);
    page
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(title: Option<&str>) -> String {
        let metadata = Metadata {
            filename: "/docs/README.md".into(),
            created_at: time::OffsetDateTime::UNIX_EPOCH,
        };
        let doc = Document {
            title: title.map(String::from),
            html: "<p>{{ title }}</p>".into(),
            has_mermaid: false,
        };
        render_page(
            "<title>{{ title }}</title>{{ content }}{{ other }}",
            &doc,
            &metadata,
        )
    }

    #[test]
    fn export_uses_the_filename_and_keeps_relative_urls_without_allowing_scripts() {
        let html = render_export(
            "<title>{{ title }}</title>{{ content }}",
            "![photo](images/photo.png) [link](../a.md#part) [bad](javascript:alert)",
            Path::new("/private/notes & drafts.md"),
        );
        assert!(html.starts_with("<title>notes &amp; drafts.md</title>"));
        assert!(html.contains("src=\"images/photo.png\""));
        assert!(html.contains("href=\"../a.md#part\""));
        assert!(!html.contains("javascript:"));
    }

    #[test]
    fn escapes_the_title_and_substitutes_only_original_placeholders() {
        let html = page(Some("<&> {{ content }}"));
        assert!(
            html.ends_with(
                "<title>&lt;&amp;&gt; {{ content }}</title><p>{{ title }}</p>{{ other }}"
            )
        );
    }

    #[test]
    fn preserves_the_mermaid_script_in_a_custom_copy_of_the_default_template() {
        let metadata = Metadata {
            filename: "/docs/README.md".into(),
            created_at: time::OffsetDateTime::UNIX_EPOCH,
        };
        let doc = crate::render_markdown("Plain text", Path::new(&metadata.filename));
        let custom = DEFAULT_TEMPLATE.to_owned();
        assert!(render_page(&custom, &doc, &metadata).contains("mermaid.render("));
    }

    #[test]
    fn uses_filename_without_a_title_and_writes_the_header_first() {
        assert!(page(None).starts_with(
            "<!--\nfilename: /docs/README.md\ncreated_at: 1970-01-01T00:00:00Z\n-->\n<title>README.md</title>"));
    }
}
