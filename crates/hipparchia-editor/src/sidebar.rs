use crate::library::{BundledExample, BundledTemplate, BUNDLED_EXAMPLES, BUNDLED_TEMPLATES};
use eframe::egui::{self, Color32, RichText, ScrollArea, TextEdit};
use std::path::{Path, PathBuf};

/// Actions requested by user interaction in the left sidebar.
#[derive(Debug, Clone)]
pub enum SidebarAction {
    PickMySketchesFolder,
    RefreshMySketches,
    OpenUserSketch(PathBuf),
    CreateFromTemplate(&'static BundledTemplate),
    OpenExample(&'static BundledExample),
    DuplicateExample(&'static BundledExample),
}

/// Active document identity used to highlight the selected row in the sidebar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveSidebarItem<'a> {
    UserFile(&'a Path),
    Example(&'static str),
    None,
}

/// Renders the three-section sidebar: My Sketches, Templates, and Examples.
pub fn show_sidebar(
    ui: &mut egui::Ui,
    filter: &mut String,
    my_sketches_dir: Option<&Path>,
    user_sketches: &[PathBuf],
    active: ActiveSidebarItem<'_>,
) -> Option<SidebarAction> {
    let mut action: Option<SidebarAction> = None;

    egui::Panel::left("library_sidebar")
        .resizable(true)
        .default_size(235.0)
        .min_size(180.0)
        .max_size(360.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Sketches").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !filter.is_empty() && ui.small_button("×").on_hover_text("Clear filter").clicked() {
                        filter.clear();
                    }
                });
            });
            ui.add(
                TextEdit::singleline(filter)
                    .hint_text("Filter sketches & examples...")
                    .desired_width(f32::INFINITY),
            );
            ui.separator();

            let query = filter.trim().to_ascii_lowercase();

            ScrollArea::vertical()
                .id_salt("hipparchia_sidebar_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // 1. My Sketches
                    let my_header = match my_sketches_dir {
                        Some(_) => format!("My Sketches ({})", user_sketches.len()),
                        None => "My Sketches".to_string(),
                    };
                    egui::CollapsingHeader::new(RichText::new(my_header).strong())
                        .id_salt("sidebar_my_sketches")
                        .default_open(true)
                        .show(ui, |ui| {
                            if let Some(dir) = my_sketches_dir {
                                let dir_label = dir
                                    .file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| dir.display().to_string());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(dir_label).small().weak())
                                        .on_hover_text(dir.display().to_string());
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .small_button("Change")
                                                .on_hover_text("Pick a different My Sketches folder")
                                                .clicked()
                                            {
                                                action = Some(SidebarAction::PickMySketchesFolder);
                                            }
                                            if ui
                                                .small_button("Refresh")
                                                .on_hover_text("Rescan folder for .rs files")
                                                .clicked()
                                            {
                                                action = Some(SidebarAction::RefreshMySketches);
                                            }
                                        },
                                    );
                                });

                                let filtered_user: Vec<&PathBuf> = user_sketches
                                    .iter()
                                    .filter(|p| {
                                        if query.is_empty() {
                                            return true;
                                        }
                                        p.file_name()
                                            .map(|n| n.to_string_lossy().to_ascii_lowercase())
                                            .is_some_and(|n| n.contains(&query))
                                    })
                                    .collect();

                                if filtered_user.is_empty() {
                                    ui.label(
                                        RichText::new(if user_sketches.is_empty() {
                                            "No .rs sketches yet. Create one from a template or duplicate an example."
                                        } else {
                                            "No matching sketches."
                                        })
                                        .small()
                                        .weak(),
                                    );
                                } else {
                                    for path in filtered_user {
                                        let name = path
                                            .file_name()
                                            .map(|n| n.to_string_lossy().into_owned())
                                            .unwrap_or_else(|| path.display().to_string());
                                        let selected = matches!(
                                            active,
                                            ActiveSidebarItem::UserFile(cur) if cur == path.as_path()
                                        );
                                        if ui
                                            .selectable_label(selected, name)
                                            .on_hover_text(path.display().to_string())
                                            .clicked()
                                        {
                                            action = Some(SidebarAction::OpenUserSketch(path.clone()));
                                        }
                                    }
                                }
                            } else {
                                ui.label(
                                    RichText::new("Pick a folder to store your own sketches.")
                                        .small()
                                        .weak(),
                                );
                                if ui.button("Choose Folder...").clicked() {
                                    action = Some(SidebarAction::PickMySketchesFolder);
                                }
                            }
                        });

                    ui.add_space(4.0);

                    // 2. Templates (5 boilerplates from docs/content/boilerplates.md)
                    let matching_templates: Vec<&'static BundledTemplate> = BUNDLED_TEMPLATES
                        .iter()
                        .filter(|t| {
                            query.is_empty()
                                || t.title.to_ascii_lowercase().contains(&query)
                                || t.id.contains(&query)
                                || t.description.to_ascii_lowercase().contains(&query)
                        })
                        .collect();

                    egui::CollapsingHeader::new(
                        RichText::new(format!("Templates ({})", matching_templates.len())).strong(),
                    )
                    .id_salt("sidebar_templates")
                    .default_open(true)
                    .show(ui, |ui| {
                        if matching_templates.is_empty() {
                            ui.label(RichText::new("No matching templates.").small().weak());
                        } else {
                            for tpl in matching_templates {
                                ui.horizontal(|ui| {
                                    ui.label(tpl.title).on_hover_text(tpl.description);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .small_button("New")
                                                .on_hover_text(format!(
                                                    "New sketch from '{}' template in My Sketches",
                                                    tpl.title
                                                ))
                                                .clicked()
                                            {
                                                action = Some(SidebarAction::CreateFromTemplate(tpl));
                                            }
                                        },
                                    );
                                });
                            }
                        }
                    });

                    ui.add_space(4.0);

                    // 3. Examples (65 bundled framework examples, read-only)
                    let matching_examples: Vec<&'static BundledExample> = BUNDLED_EXAMPLES
                        .iter()
                        .filter(|ex| query.is_empty() || ex.id.to_ascii_lowercase().contains(&query))
                        .collect();

                    egui::CollapsingHeader::new(
                        RichText::new(format!("Examples ({})", matching_examples.len())).strong(),
                    )
                    .id_salt("sidebar_examples")
                    .default_open(true)
                    .show(ui, |ui| {
                        if matching_examples.is_empty() {
                            ui.label(RichText::new("No matching examples.").small().weak());
                        } else {
                            for ex in matching_examples {
                                let selected = matches!(
                                    active,
                                    ActiveSidebarItem::Example(id) if id == ex.id
                                );
                                ui.horizontal(|ui| {
                                    let row_resp = ui.selectable_label(selected, ex.id);
                                    if row_resp.clicked() {
                                        action = Some(SidebarAction::OpenExample(ex));
                                    }
                                    row_resp.context_menu(|ui| {
                                        if ui.button("Duplicate to My Sketches").clicked() {
                                            action = Some(SidebarAction::DuplicateExample(ex));
                                            ui.close();
                                        }
                                    });
                                    if !ex.assets.is_empty() {
                                        ui.label(
                                            RichText::new("img")
                                                .small()
                                                .color(Color32::from_rgb(130, 175, 225)),
                                        )
                                        .on_hover_text(format!(
                                            "Uses bundled asset: {}",
                                            ex.assets.join(", ")
                                        ));
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .small_button("Duplicate")
                                                .on_hover_text(
                                                    "Copy into My Sketches (with assets) to edit",
                                                )
                                                .clicked()
                                            {
                                                action = Some(SidebarAction::DuplicateExample(ex));
                                            }
                                        },
                                    );
                                });
                            }
                        }
                    });
                });
        });

    action
}
