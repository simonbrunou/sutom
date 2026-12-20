use serde_json::json;
use xtask::browser::Page;

fn check_icons(page: &mut Page) {
    for (rel, file) in [
        ("icon", "favicon.svg"),
        ("icon", "favicon-512.png"),
        ("apple-touch-icon", "apple-touch-icon.png"),
    ] {
        let linked = page.eval(&format!(
            r#"[...document.querySelectorAll('link[rel="{rel}"]')]
                .some(link => link.href === new URL('{file}', location.href).href)"#
        ));
        assert_eq!(linked, true, "missing {rel} link to {file}");
    }
}

#[test]
fn the_missing_page_keeps_the_saved_or_system_theme_and_icons() {
    for (system_dark, saved) in [(false, Some("dark")), (true, None), (true, Some("light"))] {
        let mut page = Page::scenario();
        page.media(system_dark, true);
        if let Some(theme) = saved {
            page.init(&format!("localStorage['sutom-theme'] = '{theme}'"));
        }
        page.open();
        check_icons(&mut page);
        let colors = r#"(() => {
            const css = getComputedStyle(document.documentElement);
            return [css.colorScheme, css.backgroundColor, css.color];
        })()"#;
        let home = page.eval(colors);
        let missing = page.eval("new URL('missing-page', location.href).href");
        page.call("Page.navigate", json!({"url":missing}));
        page.wait("document.title.startsWith('404') && document.readyState === 'complete'");
        check_icons(&mut page);
        assert_eq!(
            page.eval(colors),
            home,
            "dark={system_dark}, saved={saved:?}"
        );
    }
}

#[test]
fn pages_wasm_and_words_have_the_expected_status_type_and_content() {
    let mut page = Page::scenario();
    page.open();
    let responses = page.eval(
        r#"(async () => {
            const wasm = document.querySelector('link[as=fetch][href$=".wasm"]').href;
            const urls = [location.href, wasm, document.body.dataset.dictionary, 'missing-page'];
            const results = [];
            for (const url of urls) {
                const response = await fetch(url);
                const type = response.headers.get('content-type').split(';')[0];
                const body = await response.text();
                const start = url === document.body.dataset.dictionary
                    ? body.split('\n', 1)[0] : body.slice(0, 4);
                results.push([response.status, type, start, body.includes('Page introuvable')]);
            }
            return results;
        })()"#,
    );
    assert_eq!(
        responses,
        json!([
            [200, "text/html", "<!do", false],
            [200, "application/wasm", "\0asm", false],
            [
                200,
                "text/plain",
                include_str!("../../../data/valid-guesses.txt")
                    .lines()
                    .next()
                    .unwrap(),
                false
            ],
            [404, "text/html", "<!do", true]
        ])
    );
}
