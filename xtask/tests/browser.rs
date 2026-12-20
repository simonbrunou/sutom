mod browser {
    const NEXT_MIDNIGHT: &str = "window.now = Date.parse('2024-01-01T23:00:00Z')";

    mod clock;
    mod continuity;
    mod controls;
    mod dictionary;
    mod driver;
    mod layout;
    mod package;
    mod recovery;
    mod results;
    mod sharing;
    mod tabs;
}
