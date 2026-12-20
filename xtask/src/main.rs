use anyhow::{Context, Result, bail, ensure};
use std::env;
use std::path::Path;
use std::process::{Command, Stdio};

mod build;
mod replay;

const HELP: &str = "\
Run from the checkout with cargo xtask <command>
  replay DAY [WORD ...]   Play a deterministic puzzle and print JSON
  build                   Package the browser app in build/
  serve                   Build and serve on a free loopback port
  browser [FILTER]        Build and run Chromium scenarios, use --list for names
  artwork                 Render the icons and social card into target/artwork/
  check                   Run the code and browser checks used by CI";

fn main() -> Result<()> {
    env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())?;
    let args: Vec<_> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("--help" | "help" | "-h") => println!("{HELP}"),
        Some("build") if args.len() == 1 => build::site()?,
        Some("serve") if args.len() == 1 => {
            build::site()?;
            let preview = xtask::Preview::new()?;
            println!("{}", preview.url());
            preview.serve();
        }
        Some("browser") if args.len() <= 2 => browser(args.get(1).map(String::as_str))?,
        Some("replay") => replay::run(&args[1..])?,
        Some("artwork") if args.len() == 1 => run(
            "cargo",
            &[
                "run",
                "--locked",
                "-p",
                "xtask",
                "--features",
                "browser",
                "--example",
                "artwork",
            ],
        )?,
        Some("check") if args.len() == 1 => check()?,
        _ => bail!("{HELP}"),
    }
    Ok(())
}

fn check() -> Result<()> {
    run("cargo", &["fmt", "--all", "--check"])?;
    run(
        "cargo",
        &[
            "clippy",
            "--locked",
            "--workspace",
            "--all-features",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run(
        "cargo",
        &[
            "clippy",
            "--locked",
            "-p",
            "sutom-web",
            "--target",
            "wasm32-unknown-unknown",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run("cargo", &["test", "--locked", "--workspace"])?;
    browser(None)
}

fn run(name: &str, args: &[&str]) -> Result<()> {
    println!("> {name} {}", args.join(" "));
    let status = Command::new(name)
        .args(args)
        .status()
        .with_context(|| format!("start {name} in the Nix dev shell"))?;
    ensure!(
        status.success(),
        "{name} {} failed ({status})",
        args.join(" ")
    );
    Ok(())
}

fn browser(filter: Option<&str>) -> Result<()> {
    let mut args = vec![
        "test",
        "--locked",
        "-p",
        "xtask",
        "--features",
        "browser",
        "--test",
        "browser",
        "--",
        "--test-threads=1",
    ];
    if let Some("--list") = filter {
        args.push("--list");
        return run("cargo", &args);
    }
    if let Some(name) = filter {
        // libtest exits successfully on a typo that selects zero cases.
        let listing = Command::new("cargo")
            .args(&args)
            .arg("--list")
            .stderr(Stdio::inherit())
            .output()?;
        ensure!(
            listing.status.success(),
            "failed to list Chromium scenarios"
        );
        check_filter(std::str::from_utf8(&listing.stdout)?, name)?;
        args.push(name);
    }
    build::site()?;
    run("cargo", &args)
}

fn check_filter(listing: &str, name: &str) -> Result<()> {
    let matches = listing
        .lines()
        .filter_map(|line| line.strip_suffix(": test"))
        .any(|test| test.contains(name));
    ensure!(
        matches && !name.is_empty() && !name.starts_with('-'),
        "no Chromium scenario matches {name:?}, see cargo xtask browser --list"
    );
    Ok(())
}

#[test]
fn focused_checks_require_a_scenario_name_match() {
    let list = "browser::controls::skip_link: test\n\n1 test, 0 benchmarks";
    assert!(check_filter(list, "skip_link").is_ok());
    for filter in ["", "skip_link_typo", "test", "--ignored"] {
        assert!(check_filter(list, filter).is_err(), "{filter}");
    }
}
