use crate::run;
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::{env, fs};

const TARGET: &str = "wasm32-unknown-unknown";

pub fn site() -> Result<()> {
    let origin = env::var("PUBLIC_SITE_URL").unwrap_or_default();
    let base = env::var("BASE_PATH").unwrap_or_default();
    let stage = tempfile::tempdir_in(".")?;
    let assets = stage.path().join("assets");
    let site = stage.path().join("site");
    fs::create_dir(&assets)?;
    fs::create_dir(&site)?;

    compile(&assets)?;
    let mut css = String::new();
    for sheet in [
        "theme", "layout", "board", "keyboard", "dialogs", "feedback",
    ] {
        css.push_str(&fs::read_to_string(format!("site/styles/{sheet}.css"))?);
    }
    fs::write(assets.join("game.css"), css)?;
    copy_files("site/fonts", &assets)?;
    let bytes = fs::copy("data/valid-guesses.txt", assets.join("valid-guesses.txt"))?;
    let hash = fingerprint(&assets)?;
    fs::create_dir_all(site.join("_app/immutable"))?;
    fs::rename(&assets, site.join("_app/immutable").join(&hash))?;

    copy_files("static", &site)?;
    let head = fs::read_to_string("site/head.html")?;
    for name in ["index.html", "404.html"] {
        let template =
            fs::read_to_string(Path::new("site").join(name))?.replace("@HEAD@", head.trim_end());
        fs::write(
            site.join(name),
            page(&template, &origin, &base, &hash, bytes)?,
        )?;
    }
    // Keep serving the last preview until compilation and page generation succeed.
    let output = Path::new("build");
    if output.exists() {
        fs::rename(output, stage.path().join("previous"))?;
    }
    fs::rename(site, output)?;
    println!("Built build/index.html with assets {hash}");
    Ok(())
}

fn compile(assets: &Path) -> Result<()> {
    let dir = env::var("CARGO_TARGET_DIR").unwrap_or_else(|_| "target".into());
    run(
        "cargo",
        &[
            "build",
            "--locked",
            "-p",
            "sutom-web",
            "--release",
            "--target",
            TARGET,
            "--target-dir",
            &dir,
        ],
    )?;
    run(
        "wasm-bindgen",
        &[
            "--target",
            "web",
            "--no-typescript",
            "--out-name",
            "sutom",
            "--out-dir",
            assets.to_str().context("output path is not UTF-8")?,
            &format!("{dir}/{TARGET}/release/sutom_web.wasm"),
        ],
    )
}

fn copy_files(from: &str, to: &Path) -> Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        fs::copy(entry.path(), to.join(entry.file_name()))?;
    }
    Ok(())
}

// The generated loader resolves the WASM relative to itself. Version the entire
// directory together so neither file can be paired with a stale cached sibling.
fn fingerprint(dir: &Path) -> Result<String> {
    let mut names = fs::read_dir(dir)?
        .map(|e| e.map(|e| e.file_name()))
        .collect::<Result<Vec<_>, _>>()?;
    names.sort();
    let mut digest = Sha256::new();
    for name in names {
        digest.update(name.as_encoded_bytes());
        digest.update([0]);
        digest.update(Sha256::digest(fs::read(dir.join(name))?));
    }
    Ok(hex::encode(&digest.finalize()[..16]))
}

fn page(template: &str, origin: &str, base: &str, hash: &str, bytes: u64) -> Result<String> {
    if !origin.is_empty() {
        let uri = origin
            .parse::<http::Uri>()
            .context("PUBLIC_SITE_URL must be an HTTP origin")?;
        ensure!(
            matches!(uri.scheme_str(), Some("https" | "http"))
                && uri.host().is_some()
                && uri.path() == "/"
                && uri.query().is_none()
                && !origin.contains(['@', '#', '"', '<', '>', '&']),
            "PUBLIC_SITE_URL must be an HTTP origin such as https://sutom.sbrn.eu"
        );
    }
    ensure!(
        base.is_empty()
            || (base.starts_with('/')
                && base[1..]
                    .split('/')
                    .all(|segment| !matches!(segment, "" | "." | "..")
                        && segment
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"-._~".contains(&c)))),
        "BASE_PATH must be empty or a path such as /jeu"
    );
    Ok(template
        .replace("@SITE@", &format!("{}{base}", origin.trim_end_matches('/')))
        .replace("@BASE@", base)
        .replace("@ASSETS@", &format!("{base}/_app/immutable/{hash}"))
        .replace("@BYTES@", &bytes.to_string()))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_paths_are_local_or_an_http_origin_and_a_path_prefix() {
        let template = "@SITE@/ | @BASE@/icon | @ASSETS@/game.css | @BYTES@";
        let render = |url, prefix| page(template, url, prefix, "hash", 321);
        assert_eq!(
            render("", "").unwrap(),
            "/ | /icon | /_app/immutable/hash/game.css | 321"
        );
        assert_eq!(
            render("https://sutom.sbrn.eu", "/jeu").unwrap(),
            "https://sutom.sbrn.eu/jeu/ | /jeu/icon | /jeu/_app/immutable/hash/game.css | 321"
        );
        assert!(render("http://localhost:9000", "/a/b").is_ok());
        for url in [
            "not-a-url",
            "ftp://example.org",
            "https://host/path",
            "https://host?x",
            "https://foo@bar",
            "https://host\"",
        ] {
            assert!(render(url, "").is_err(), "{url}");
        }
        for prefix in ["one", "//two", "/.", "/a/..", "/a?b", "/a\"", "/a/"] {
            assert!(render("", prefix).is_err(), "{prefix}");
        }
    }
}
