use std::{env, process::Command, thread};
use xtask::browser::Page;

#[test]
fn caught_errors_and_strings_reach_stderr_without_failing_the_scenario() {
    // Run this one test in a child to capture the driver's real stderr.
    let current = thread::current();
    let name = current.name().unwrap();
    if env::var("SUTOM_CONSOLE_PROBE").as_deref() == Ok(name) {
        let mut page = Page::blank();
        page.eval("try { throw new Error('module failed') } catch (e) { console.error(e) }");
        page.eval("console.error('test string'); console.warn('test warning')");
        return;
    }

    let output = Command::new(env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("SUTOM_CONSOLE_PROBE", name)
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{log}");
    assert!(
        log.contains("Browser console: Error: module failed"),
        "{log}"
    );
    assert!(log.contains("Browser console: test string"), "{log}");
    assert!(!log.contains("Browser console: test warning"), "{log}");
}
