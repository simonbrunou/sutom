use serde_json::json;
use xtask::browser::Page;

#[test]
fn the_full_board_and_keyboard_fit_phone_tablet_and_desktop_layouts() {
    for (day, word) in [(1, "SALLE"), (2, "VICTIME"), (3, "ARGENT"), (4, "PREMIERE")] {
        let mut page = Page::scenario();
        page.init(&format!(
            "window.now = Date.parse('2024-01-0{day}T11:00:00Z')"
        ));
        page.open();
        assert_eq!(page.state()["solution"], word);
        for (width, height, dark) in [
            (320, 568, false),
            (390, 844, true),
            (768, 1024, true),
            (1440, 900, false),
        ] {
            page.viewport(width, height);
            page.media(dark, true);
            page.eval("document.fonts.ready.then(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r(true)))))");
            let label = format!("{}-letters-{width}x{height}", word.len());
            page.screenshot(&label);
            assert_eq!(
                page.eval(
                    "[document.documentElement.scrollWidth,document.documentElement.scrollHeight]"
                ),
                json!([width, height]),
                "{label}"
            );
            assert_eq!(
                page.eval("document.querySelectorAll('[role=gridcell]').length"),
                6 * word.len()
            );
            assert_eq!(page.eval(r#"Array.from(document.querySelectorAll('header button,[role=gridcell],[data-key]')).every(node=>{
                const rect=node.getBoundingClientRect();
                return rect.width>0 && rect.height>0 && rect.left>=0 && rect.right<=innerWidth &&
                    rect.top>=0 && rect.bottom<=innerHeight;
            })"#),true,"{label}");
            assert_eq!(
                page.eval("getComputedStyle(document.documentElement).backgroundColor"),
                if dark {
                    "rgb(14, 19, 33)"
                } else {
                    "rgb(246, 248, 255)"
                }
            );
        }
    }
}

#[test]
fn the_accessibility_tree_exposes_the_game_or_the_open_dialog() {
    let mut page = Page::scenario();
    page.media(false, true);
    page.open();
    let tree = |page: &mut Page| {
        let ax = page.call("Accessibility.getFullAXTree", json!({}));
        ax["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|n| n["ignored"] == false)
            .map(|n| {
                (
                    n["role"]["value"].as_str().unwrap_or("").to_string(),
                    n["name"]["value"].as_str().unwrap_or("").to_string(),
                )
            })
            .collect::<Vec<_>>()
    };
    let game = tree(&mut page);
    for (role, label) in [
        ("heading", "SUTOM"),
        ("grid", "Grille de jeu"),
        ("group", "Clavier"),
        ("gridcell", "S, lettre donnée"),
        ("gridcell", "Vide"),
        ("button", "Point"),
        ("button", "Valider"),
        ("button", "Effacer"),
        ("button", "Statistiques"),
        ("button", "Règles du jeu"),
        ("link", "Aller au jeu"),
    ] {
        assert!(
            game.contains(&(role.into(), label.into())),
            "{role} {label} missing"
        );
    }
    assert_eq!(game.iter().filter(|(r, _)| r == "gridcell").count(), 30);
    assert!(!game.iter().any(|(r, _)| r == "dialog"));
    page.click("[data-action=rules]");
    let modal = tree(&mut page);
    assert!(modal.contains(&("dialog".into(), "Comment jouer".into())));
    assert!(modal.contains(&("button".into(), "Fermer".into())));
    assert!(!modal.iter().any(|(r, _)| r == "gridcell"));
    page.click("#close");
    assert_eq!(tree(&mut page), game);
}
