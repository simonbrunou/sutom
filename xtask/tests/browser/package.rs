use serde_json::json;
use xtask::browser::Page;

#[test]
fn the_missing_page_keeps_the_saved_or_system_theme_and_icons() {
    for (system_dark, saved) in [(false, Some("dark")), (true, None), (true, Some("light"))] {
        let mut page = Page::scenario();
        page.media(system_dark, true);
        if let Some(theme) = saved {
            page.init(&format!("localStorage['sutom-theme'] = '{theme}'"));
        }
        page.open();
        let colors = r#"(() => {
            const css = getComputedStyle(document.documentElement);
            return [css.colorScheme, css.backgroundColor, css.color,
                    document.querySelectorAll('link[rel=icon]').length];
        })()"#;
        let home = page.eval(colors);
        let missing = page.eval("new URL('missing-page', location.href).href");
        page.call("Page.navigate", json!({"url":missing}));
        page.wait("document.title.startsWith('404') && document.readyState === 'complete'");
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
            return Promise.all(urls.map(async url => {
                const response = await fetch(url);
                const type = response.headers.get('content-type').split(';')[0];
                const body = await response.text();
                const start = url === document.body.dataset.dictionary
                    ? body.split('\n', 1)[0] : body.slice(0, 4);
                return [response.status, type, start, body.includes('Page introuvable')];
            }));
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
