use std::path::Path;

use crate::{Document, Metadata};

/// Complete offline template compiled into the executable.
pub const DEFAULT_TEMPLATE: &str = include_str!("../../assets/template.html");

/// Insert the escaped title and rendered HTML without interpreting placeholders in either value.
pub fn render_page(mut template: &str, document: &Document, metadata: &Metadata) -> String {
    let title = document.title.as_deref().unwrap_or_else(|| {
        Path::new(&metadata.filename)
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
    let mut page = String::with_capacity(template.len() + document.html.len() + 256);
    page.push_str(&metadata.comment());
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
        };
        render_page(
            "<title>{{ title }}</title>{{ content }}{{ other }}",
            &doc,
            &metadata,
        )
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
    fn uses_filename_without_a_title_and_writes_the_header_first() {
        assert!(page(None).starts_with(
            "<!--\nfilename: /docs/README.md\ncreated_at: 1970-01-01T00:00:00Z\n-->\n<title>README.md</title>"));
    }
}
