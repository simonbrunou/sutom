use super::{continuity::deny_reads, tabs::win};
use serde_json::{Value, json};
use xtask::browser::Page;

const DAY_ZERO: &str = "window.now = Date.parse('2024-01-01T11:00:00Z')";
const STATS: &str = "JSON.parse(localStorage['sutom-stats'] || 'null')";

fn open(page: &mut Page) {
    page.media(false, true);
    page.open();
    page.pause_after_dictionary();
}

#[test]
fn an_undated_loss_counts_once_when_the_same_word_returns() {
    for (read_first, full) in [(false, false), (true, false), (true, true)] {
        let mut page = Page::scenario();
        page.init(
            r#"
            window.now = Date.parse('2030-12-11T11:00:00Z');
            localStorage['sutom-state'] = JSON.stringify({
                solution:'SALLE', guesses:Array(6).fill('SALEP'), currentGuess:'',
                gameStatus:'lost', maxAttempts:6
            });
        "#,
        );
        page.init(&deny_reads("sutom-state"));
        open(&mut page);
        win(&mut page, "alle");
        assert_eq!(page.state()["gameStatus"], "lost");
        assert_eq!(page.eval(STATS), Value::Null);

        page.eval("allowReads()");
        if full {
            page.eval(r#"
                const set = Storage.prototype.setItem;
                Storage.prototype.setItem = () => { throw new DOMException('Full', 'QuotaExceededError'); };
                window.freeSpace = () => { Storage.prototype.setItem = set; };
            "#);
        }
        if read_first {
            page.advance(1100);
        }
        page.eval(DAY_ZERO);
        if full {
            assert_eq!(page.eval(STATS), Value::Null);
            assert!(page.state().get("completedDayIndex").is_none());
            page.eval("freeSpace()");
        }
        page.advance(2200);
        let stats = page.eval(STATS);
        assert_eq!(stats["lastDayIndex"], 2536);
        // A legacy board belongs to the matching day on the first successful read.
        let expected = if read_first {
            json!([1, 0])
        } else {
            json!([2, 1])
        };
        assert_eq!(json!([stats["played"], stats["won"]]), expected);
    }
}
