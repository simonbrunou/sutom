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
    let files = package_assets(&assets, Path::new("data/valid-guesses.txt"), &site)?;

    copy_files("static", &site)?;
    let head = fs::read_to_string("site/head.html")?;
    for name in ["index.html", "404.html"] {
        let template =
            fs::read_to_string(Path::new("site").join(name))?.replace("@HEAD@", head.trim_end());
        fs::write(site.join(name), page(&template, &origin, &base, &files)?)?;
    }
    // Keep serving the last preview until compilation and page generation succeed.
    let output = Path::new("build");
    if output.exists() {
        fs::rename(output, stage.path().join("previous"))?;
    }
    fs::rename(site, output)?;
    println!(
        "Built build/index.html with assets {} and dictionary {}",
        files.app, files.dictionary
    );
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

struct Assets {
    app: String,
    dictionary: String,
    dictionary_bytes: u64,
}

fn package_assets(assets: &Path, guesses: &Path, site: &Path) -> Result<Assets> {
    let immutable = site.join("_app/immutable");
    fs::create_dir_all(&immutable)?;
    let dictionary = site.join("dictionary");
    fs::create_dir(&dictionary)?;
    let dictionary_bytes = fs::copy(guesses, dictionary.join("valid-guesses.txt"))?;
    Ok(Assets {
        app: publish(assets, &immutable)?,
        dictionary: publish(&dictionary, &immutable)?,
        dictionary_bytes,
    })
}

// The generated loader resolves the WASM relative to itself. Version the entire
// directory together so neither file can be paired with a stale cached sibling.
fn publish(dir: &Path, immutable: &Path) -> Result<String> {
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
    let hash = hex::encode(&digest.finalize()[..16]);
    fs::rename(dir, immutable.join(&hash))?;
    Ok(hash)
}

fn page(template: &str, origin: &str, base: &str, files: &Assets) -> Result<String> {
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
    let immutable = format!("{base}/_app/immutable");
    Ok(template
        .replace("@SITE@", &format!("{}{base}", origin.trim_end_matches('/')))
        .replace("@BASE@", base)
        .replace("@ASSETS@", &format!("{immutable}/{}", files.app))
        .replace("@DICTIONARY@", &format!("{immutable}/{}", files.dictionary))
        .replace("@BYTES@", &files.dictionary_bytes.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packaged(css: &str, words: &str) -> Result<Assets> {
        let stage = tempfile::tempdir()?;
        let assets = stage.path().join("assets");
        let guesses = stage.path().join("guesses.txt");
        let site = stage.path().join("site");
        fs::create_dir(&assets)?;
        fs::write(assets.join("game.css"), css)?;
        fs::write(assets.join("sutom.js"), "loader")?;
        fs::write(assets.join("sutom_bg.wasm"), b"\0asm")?;
        fs::write(&guesses, words)?;
        let files = package_assets(&assets, &guesses, &site)?;
        let html = page(include_str!("../../site/index.html"), "", "/jeu", &files)?;
        let dictionary = format!("_app/immutable/{}/valid-guesses.txt", files.dictionary);
        assert!(html.contains(&format!(r#"data-dictionary="/jeu/{dictionary}""#)));
        assert!(html.contains(&format!(r#"data-dictionary-bytes="{}""#, words.len())));
        assert_eq!(fs::read_to_string(site.join(dictionary))?, words);
        for file in ["sutom.js", "sutom_bg.wasm"] {
            let path = format!("_app/immutable/{}/{file}", files.app);
            assert!(html.contains(&format!(r#"href="/jeu/{path}""#)));
            assert!(site.join(path).is_file());
        }
        Ok(files)
    }

    #[test]
    fn a_css_change_keeps_the_dictionary_url() -> Result<()> {
        let before = packaged("body { color: red }", "SALEP\nSALLE\n")?;
        let after = packaged("body { color: blue }", "SALEP\nSALLE\n")?;
        assert_ne!(before.app, after.app);
        assert_eq!(before.dictionary, after.dictionary);
        Ok(())
    }

    #[test]
    fn a_same_length_dictionary_edit_changes_only_its_url() -> Result<()> {
        let before = packaged("body {}", "SALLE\n")?;
        let after = packaged("body {}", "SALEP\n")?;
        assert_eq!(before.dictionary_bytes, after.dictionary_bytes);
        assert_ne!(before.dictionary, after.dictionary);
        assert_eq!(before.app, after.app);
        Ok(())
    }

    #[test]
    fn public_paths_are_local_or_an_http_origin_and_a_path_prefix() {
        let template = "@SITE@/ | @BASE@/icon | @ASSETS@/game.css | @BYTES@";
        let files = Assets {
            app: "hash".into(),
            dictionary: "words".into(),
            dictionary_bytes: 321,
        };
        let render = |url, prefix| page(template, url, prefix, &files);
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
