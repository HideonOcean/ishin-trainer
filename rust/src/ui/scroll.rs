use eframe::egui;

/// 固定最大高度的垂直滚动容器；内容超出时出现滚动条。
pub fn vertical<R>(
    ui: &mut egui::Ui,
    id: &str,
    max_height: f32,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .max_height(max_height)
        .show(ui, add)
        .inner
}
