use super::Dialog;

/// Help ▸ About GridCraft: the app, its contributors and the AI models that helped. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog) {
    ui.horizontal(|ui| {
        for tab in ["About", "Contributors", "Models"] {
            if ui.selectable_label(d.tab == tab, crate::widgets::tr(ui, tab)).clicked() {
                d.tab = tab.to_string();
            }
        }
    });
    ui.separator();
    match d.tab.as_str() {
        "Contributors" => crate::credits::contributors_ui(ui),
        "Models" => crate::credits::models_ui(ui),
        _ => {
            ui.heading(crate::channel::name());
            ui.label(crate::widgets::tr_fill(ui, "Version {version}", &[("version", crate::channel::version())]));
            if let Some(commit) = crate::channel::commit() {
                ui.label(egui::RichText::new(crate::widgets::tr_fill(ui, "Built from {commit}", &[("commit", commit)])).small());
            }
            ui.add_space(4.0);
            ui.label(crate::widgets::tr(ui, "A personal spreadsheet based on GridCraft by the ArtCraft team."));
            ui.hyperlink_to(crate::widgets::tr(ui, "Grid releases and source"), "https://github.com/JeongEEE/gridcraft");
        }
    }
}
