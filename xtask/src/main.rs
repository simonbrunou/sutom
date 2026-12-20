use anyhow::{Context, Result, bail, ensure};
use std::env;
use std::num::NonZeroU16;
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
  browser --port PORT     Run the suite against a site already on 127.0.0.1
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
        Some("browser") => browser(&args[1..])?,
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
    browser(&[])
}

fn run(name: &str, args: &[&str]) -> Result<()> {
    execute(Command::new(name), args)
}

fn execute(mut command: Command, args: &[&str]) -> Result<()> {
    let name = command.get_program().to_string_lossy().into_owned();
    let display = format!("{name} {}", args.join(" "));
    println!("> {display}");
    let status = command
        .args(args)
        .status()
        .with_context(|| format!("start {name} in the Nix dev shell"))?;
    ensure!(status.success(), "{display} failed ({status})");
    Ok(())
}

fn browser(options: &[String]) -> Result<()> {
    const PORT_ERROR: &str = "expected a port from 1 to 65535 after --port";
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
    let mut cargo = Command::new("cargo");
    match options {
        [arg] if arg == "--list" => {
            args.push("--list");
            return run("cargo", &args);
        }
        [flag] if flag == "--port" => bail!(PORT_ERROR),
        [flag, port] if flag == "--port" => {
            let port = port.parse::<NonZeroU16>().context(PORT_ERROR)?;
            println!("Testing http://127.0.0.1:{port}/");
            cargo.env("SUTOM_TEST_PORT", port.to_string());
            return execute(cargo, &args);
        }
        [] => {}
        [name] => {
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
        _ => bail!("{HELP}"),
    }
    // A normal check must always exercise the site it builds.
    cargo.env_remove("SUTOM_TEST_PORT");
    build::site()?;
    execute(cargo, &args)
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

#[test]
fn a_missing_port_reports_the_required_value() {
    let error = browser(&["--port".into()]).unwrap_err();
    assert!(error.to_string().contains("expected a port"), "{error}");
}

#[test]
fn an_invalid_browser_target_cannot_silently_run_the_local_suite() {
    for arg in ["0", "65536", "127.0.0.1:8080", "abc", ""] {
        let error = browser(&["--port".into(), arg.into()]).unwrap_err();
        assert!(error.to_string().contains("expected a port"), "{error}");
    }
}
