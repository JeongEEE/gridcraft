//! The macOS menu bar as AppKit sees it, on the main thread (`harness = false`): install it through
//! the real muda backend (`src/native_menu.rs`) and read NSApp back. The Window menu must be NSApp's
//! `windowsMenu`: that is where macOS adds Move & Resize, Fill and Center, the targets of the system
//! window tiling shortcuts (Fn+Ctrl+arrows, Fn+F), and lists the open windows (#716).

// The app's own module, built into this test (cargo builds harness = false tests with cfg(test), so its
// unit tests compile here too without a harness to run them).
#[cfg(target_os = "macos")]
#[path = "../src/native_menu.rs"]
mod native_menu;

#[cfg(target_os = "macos")]
fn main() {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;

    let mtm = MainThreadMarker::new().expect("harness = false runs on the main thread");
    let nsapp = NSApplication::sharedApplication(mtm);
    nsapp.finishLaunching();

    let ctx = egui::Context::default();
    let mut menu = native_menu::NativeMenu::install(&ctx);

    let bar = nsapp.mainMenu().expect("a main menu");
    let tops: Vec<String> = (0..bar.numberOfItems()).filter_map(|i| bar.itemAtIndex(i)?.submenu()).map(|m| m.title().to_string()).collect();
    assert_eq!(tops, ["Grid", "File", "Edit", "View", "Insert", "Format", "Tools", "Data", "Window", "Help"]);
    let windows_menu = nsapp.windowsMenu().expect("AppKit knows the Window menu");
    assert_eq!(windows_menu.title().to_string(), "Window");

    // A poll lists the open workbook windows at the end of the Window menu (#716).
    let mut session = gridcraft_engine::Session::new();
    session.new_workbook();
    let mut app = gridcraft_ui_egui::SheetApp::new(session, Default::default());
    menu.poll(&mut app, &ctx, egui::ViewportId::ROOT);
    let open = app.open_windows();
    assert_eq!(open.len(), 1, "one workbook window");
    let last = windows_menu.itemAtIndex(windows_menu.numberOfItems() - 1).expect("a Window menu item");
    assert_eq!(last.title().to_string(), open[0].label(), "the Window menu lists the open workbook");

    // The menus follow the interface language, and back.
    let titles = || -> Vec<String> {
        let menus: Vec<_> = (0..bar.numberOfItems()).filter_map(|i| bar.itemAtIndex(i)?.submenu()).collect();
        let items = menus.iter().flat_map(|m| (0..m.numberOfItems()).filter_map(|i| m.itemAtIndex(i)));
        menus.iter().map(|m| m.title().to_string()).chain(items.map(|i| i.title().to_string())).filter(|t| !t.is_empty()).collect()
    };
    let english = titles();
    app.ui.language = gridcraft_ui_egui::i18n::Language::Ko;
    menu.poll(&mut app, &ctx, egui::ViewportId::ROOT);
    let hangul = |t: &String| t.chars().any(|c| ('가'..='힣').contains(&c));
    // AppKit adds these to an Edit menu itself, in the language it picked for the process.
    let appkit = ["AutoFill", "Start Dictation…", "Emoji & Symbols"];
    let ours = |t: &String| *t != "Grid" && *t != open[0].label() && !appkit.contains(&t.as_str());
    let untranslated: Vec<String> = titles().into_iter().filter(|t| ours(t) && !hangul(t)).collect();
    assert!(untranslated.is_empty(), "menu titles left in English: {untranslated:?}");
    app.ui.language = gridcraft_ui_egui::i18n::Language::En;
    menu.poll(&mut app, &ctx, egui::ViewportId::ROOT);
    assert_eq!(titles(), english);

    println!("mac_menu_appkit: ok");
}

#[cfg(not(target_os = "macos"))]
fn main() {}
