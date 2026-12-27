//! Last page of a sign-in, shown in the person's browser.

/// Builds the whole HTTP answer; every text comes from outside and is escaped.
pub fn answer(status: &str, title: &str, text: &str) -> String {
    let body = format!(
        "<!doctype html><meta charset=\"utf-8\"><title>{title}</title>\
         <style>:root{{color-scheme:light dark}}body{{font-family:system-ui,sans-serif;\
         display:grid;place-items:center;min-height:90vh;margin:0;text-align:center}}\
         main{{max-width:26rem;padding:1.5rem}}h1{{font-size:1.25rem}}</style>\
         <main><h1>{title}</h1><p>{text}</p></main>",
        title = escaped(title),
        text = escaped(text),
    );
    format!(
        "HTTP/1.1 {status}\r\ncontent-type: text/html; charset=utf-8\r\ncache-control: no-store\r\n\
         content-security-policy: default-src 'none'; style-src 'unsafe-inline'\r\n\
         referrer-policy: no-referrer\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    )
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::answer;

    #[test]
    fn texts_cannot_become_markup() {
        assert!(!answer("200 OK", "<script>", "a").contains("<script>"));
    }
}
