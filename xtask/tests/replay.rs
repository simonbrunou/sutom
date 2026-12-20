use std::process::Command;

#[test]
fn replay_drives_the_game_and_reports_invalid_input() {
    let replay = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("replay")
            .args(args)
            .output()
            .unwrap()
    };
    let result = replay(&["0", "salep", "SALLE"]);
    assert!(result.status.success());
    let json: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(json["state"]["gameStatus"], "won");
    assert_eq!(json["rows"][0], "🟦🟦🟦🟡⬛");
    assert_eq!(json["day"], 0);
    for args in [
        vec![],
        vec!["a"],
        vec!["0", "SUR"],
        vec!["0", "SXXXX"],
        vec!["0", "TARTE"],
        vec!["0", "SALLE", "SALEP"],
    ] {
        let invalid = replay(&args);
        assert!(!invalid.status.success(), "{args:?}");
        assert!(!invalid.stderr.is_empty());
    }
}
