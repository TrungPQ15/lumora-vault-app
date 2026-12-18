//! Safe Markdown rendering for model output.

use pulldown_cmark::{Event, Options, Parser, html};

/// Render Markdown to HTML. Raw HTML in the input is shown as text, never
/// interpreted, so model output cannot inject markup or scripts; links keep
/// only `http`, `https` and `mailto` targets.
pub fn to_html(markdown: &str) -> String {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let events = Parser::new_ext(markdown, options).map(|event| match event {
        Event::Html(text) | Event::InlineHtml(text) => Event::Text(text),
        Event::Start(pulldown_cmark::Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            let safe = ["http://", "https://", "mailto:"]
                .iter()
                .any(|scheme| dest_url.to_ascii_lowercase().starts_with(scheme));
            Event::Start(pulldown_cmark::Tag::Link {
                link_type,
                dest_url: if safe { dest_url } else { "#".into() },
                title,
                id,
            })
        }
        other => other,
    });
    let mut out = String::with_capacity(markdown.len() * 3 / 2);
    html::push_html(&mut out, events);
    out
}

#[cfg(test)]
mod tests {
    use super::to_html;

    #[test]
    fn renders_markdown() {
        let html = to_html("# Plan\n\n- **one**\n- `two`");
        assert!(html.contains("<h1>Plan</h1>"));
        assert!(html.contains("<strong>one</strong>"));
        assert!(html.contains("<code>two</code>"));
    }

    #[test]
    fn escapes_raw_html_and_unsafe_links() {
        let html = to_html(
            "<script>alert(1)</script>\n\nhi <img src=x onerror=alert(1)> [x](javascript:alert(1))",
        );
        assert!(!html.contains("<script>"));
        assert!(!html.contains("<img"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("javascript:"));
    }
}
