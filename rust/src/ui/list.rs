use eframe::egui::{self, Ui};

/// 选择列表项：id、显示文本、是否可用、是否选中。
pub struct Entry {
    pub id: u32,
    pub text: String,
    pub enabled: bool,
    pub selected: bool,
}

/// 可滚动、自动换行的选择列表；返回被点击的 id。
pub fn pick(
    ui: &mut Ui,
    id: &str,
    width: f32,
    max_height: f32,
    entries: &[Entry],
) -> Option<u32> {
    let mut picked = None;
    egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .max_height(max_height)
        .show(ui, |ui| {
            for e in entries {
                let resp = ui.add_enabled(
                    e.enabled,
                    egui::Button::selectable(e.selected, e.text.as_str())
                        .wrap()
                        .min_size(egui::vec2(width, 0.0)),
                );
                if resp.clicked() {
                    picked = Some(e.id);
                }
            }
        });
    picked
}
