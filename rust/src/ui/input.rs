use eframe::egui::{self, Color32, Ui};

pub fn title_button(ui: &mut Ui, close: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(30.0, 22.0), egui::Sense::click());
    let hover = resp.hovered();
    let color = if close {
        Color32::from_rgb(80, 80, 80)
    } else {
        Color32::from_gray(80)
    };
    if hover {
        let bg = if close {
            Color32::from_rgb(214, 74, 74)
        } else {
            Color32::from_gray(214)
        };
        ui.painter().rect_filled(rect, 4.0, bg);
    }
    let stroke = egui::Stroke::new(
        1.6,
        if close && hover {
            Color32::WHITE
        } else {
            color
        },
    );
    let c = rect.center();
    let r = 5.5;
    if close {
        ui.painter()
            .line_segment([c + egui::vec2(-r, -r), c + egui::vec2(r, r)], stroke);
        ui.painter()
            .line_segment([c + egui::vec2(-r, r), c + egui::vec2(r, -r)], stroke);
    } else {
        ui.painter()
            .line_segment([c + egui::vec2(-r, 0.0), c + egui::vec2(r, 0.0)], stroke);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}


pub fn underline_drag(ui: &mut Ui, dv: egui::DragValue<'_>) -> egui::Response {
    ui.scope(|ui| {
        {
            let widgets = &mut ui.style_mut().visuals.widgets;
            for w in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active] {
                w.weak_bg_fill = Color32::TRANSPARENT;
                w.bg_fill = Color32::TRANSPARENT;
                w.bg_stroke = egui::Stroke::NONE;
                w.corner_radius = egui::CornerRadius::same(0);
                w.expansion = 0.0;
            }
        }
        let resp = ui.add(dv);
        let rect = resp.rect;
        let color = if resp.hovered() {
            Color32::from_gray(70)
        } else {
            Color32::from_gray(150)
        };
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - 1.0,
            egui::Stroke::new(1.0, color),
        );
        resp
    })
    .inner
}


/// 单行搜索输入框。
pub fn search(ui: &mut Ui, value: &mut String, width: f32) {
    ui.add(egui::TextEdit::singleline(value).desired_width(width));
}

/// 绿色开关；返回是否被点击切换。
pub fn switch(ui: &mut Ui, on: &mut bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(42.0, 20.0), egui::Sense::click());
    let changed = resp.clicked();
    if changed {
        *on = !*on;
    }
    let t = ui.ctx().animate_bool(resp.id, *on);
    let bg = if *on {
        Color32::from_rgb(70, 160, 90)
    } else {
        Color32::from_gray(165)
    };
    ui.painter().rect_filled(rect, 10.0, bg);
    let cx = rect.left() + 10.0 + t * (rect.width() - 20.0);
    ui.painter()
        .circle_filled(egui::pos2(cx, rect.center().y), 7.5, Color32::WHITE);
    if resp.hovered() {
        let _ = resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    resp
}
