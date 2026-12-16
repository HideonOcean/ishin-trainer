use eframe::egui::{self, Color32, RichText, Ui};

pub fn body_font(ui: &Ui) -> egui::FontId {
    ui.style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .cloned()
        .unwrap_or_else(|| egui::FontId::proportional(16.0))
}

pub fn row_height(ui: &Ui) -> f32 {
    ui.text_style_height(&egui::TextStyle::Body) + 8.0
}

/// 两行高度：物品/装备/队士名称可能超出单元格，允许在格内换行。
pub fn tall_row_height(ui: &Ui) -> f32 {
    ui.text_style_height(&egui::TextStyle::Body) * 2.0 + 8.0
}

/// 按各列实际换行后的行数计算整行高度，供非虚拟化表格自适应使用。
pub fn wrapped_row_height(ui: &Ui, widths: &[f32], cells: &[String]) -> f32 {
    let font = body_font(ui);
    let line_h = ui.text_style_height(&egui::TextStyle::Body).max(1.0);
    let mut lines = 1.0f32;
    for (w, text) in widths.iter().skip(1).zip(cells.iter()) {
        let galley = ui.painter().layout(
            text.clone(),
            font.clone(),
            Color32::BLACK,
            (w - 10.0).max(24.0),
        );
        lines = lines.max((galley.size().y / line_h).ceil());
    }
    (lines * line_h + 8.0).max(row_height(ui))
}

/// 无填充、底部下划线的数值输入框：表示此处有数据、可点击修改。

pub const LOCK_BG: Color32 = Color32::from_rgb(58, 70, 86);
pub const LOCK_FG: Color32 = Color32::from_rgb(248, 249, 252);

/// 表格文本单元格；`locked` 时使用深底亮字，`clickable` 时响应左右键。
pub fn cell_ui(
    ui: &mut Ui,
    w: f32,
    h: f32,
    text: &str,
    strong: bool,
    locked: bool,
    clickable: bool,
) -> egui::Response {
    let sense = if clickable {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), sense);
    if locked {
        // 向左右各扩 3px，填满单元格之间的 6px 间距，避免深色块被列线切断。
        ui.painter()
            .rect_filled(rect.expand2(egui::vec2(3.0, 0.0)), 0.0, LOCK_BG);
    } else if clickable && resp.hovered() {
        ui.painter()
            .rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(60, 120, 200, 16));
    }
    let mut font = body_font(ui);
    if strong {
        font.size += 0.5;
    }
    let color = if locked {
        LOCK_FG
    } else {
        ui.visuals().text_color()
    };
    // 单元格内换行，避免长物品名溢出到相邻列；高度不足时由 clip_rect 裁切。
    let galley = ui
        .painter()
        .layout(text.to_owned(), font, color, (w - 10.0).max(24.0));
    let painter = ui.painter().with_clip_rect(rect);
    painter.galley(
        egui::pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
    resp
}

pub fn paint_cell(ui: &mut Ui, w: f32, h: f32, text: &str, strong: bool) {
    cell_ui(ui, w, h, text, strong, false, false);
}

pub fn paint_cell_state(ui: &mut Ui, w: f32, h: f32, text: &str, strong: bool, locked: bool) {
    cell_ui(ui, w, h, text, strong, locked, false);
}

/// 自绘锁定勾选框：描边更深、选中时为实心蓝底白色对勾；`partial` 画横线。
pub fn lock_toggle(
    ui: &mut Ui,
    checked: bool,
    partial: bool,
    enabled: bool,
    hint: &str,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
    let clicked = enabled && resp.clicked();
    if !hint.is_empty() {
        let _ = resp.clone().on_hover_text(hint);
    }
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    let hovered = enabled && resp.hovered();
    let (bg, border) = if !enabled {
        (Color32::from_gray(236), Color32::from_gray(178))
    } else if checked || partial {
        (
            Color32::from_rgb(36, 96, 176),
            Color32::from_rgb(22, 64, 120),
        )
    } else {
        (
            Color32::WHITE,
            if hovered {
                Color32::from_gray(32)
            } else {
                Color32::from_gray(78)
            },
        )
    };
    ui.painter().rect_filled(rect, 3.0, bg);
    ui.painter().rect_stroke(
        rect,
        3.0,
        egui::Stroke::new(1.6, border),
        egui::StrokeKind::Inside,
    );
    if checked || partial {
        let c = rect.center();
        if partial && !checked {
            ui.painter().line_segment(
                [c + egui::vec2(-4.5, 0.0), c + egui::vec2(4.5, 0.0)],
                egui::Stroke::new(2.2, Color32::WHITE),
            );
        } else {
            ui.painter().line_segment(
                [c + egui::vec2(-4.5, 0.5), c + egui::vec2(-1.0, 4.0)],
                egui::Stroke::new(2.2, Color32::WHITE),
            );
            ui.painter().line_segment(
                [c + egui::vec2(-1.0, 4.0), c + egui::vec2(5.0, -4.0)],
                egui::Stroke::new(2.2, Color32::WHITE),
            );
        }
    }
    clicked
}

/// 在固定宽度单元格中居中放置锁定勾选框。
pub fn lock_toggle_cell(
    ui: &mut Ui,
    w: f32,
    h: f32,
    checked: bool,
    partial: bool,
    enabled: bool,
    hint: &str,
) -> bool {
    let mut clicked = false;
    ui.allocate_ui_with_layout(
        egui::vec2(w, h),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            // 子 UI 默认按内容收缩；必须撑满整格，否则后面的列会整体左移。
            ui.set_min_width(w);
            ui.add_space(((w - 18.0) * 0.5).max(0.0));
            clicked = lock_toggle(ui, checked, partial, enabled, hint);
        },
    );
    clicked
}

#[derive(Default)]
pub struct RowHit {
    /// 左键点击（进入编辑）。
    pub click: bool,
    /// 点击行首勾选框。
    pub toggle_lock: bool,
    /// 右键的文本列序号（不含首列锁定列）。
    pub right_cell: Option<usize>,
}

/// 通用表格行：首列为锁定勾选框，其余为文本列。
pub fn data_row(
    ui: &mut Ui,
    widths: &[f32],
    cells: &[String],
    cell_locks: &[bool],
    checked: bool,
    partial: bool,
    enabled: bool,
    hint: &str,
    h: f32,
) -> RowHit {
    let mut hit = RowHit::default();
    let resp = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if lock_toggle_cell(ui, widths[0], h, checked, partial, enabled, hint) {
                hit.toggle_lock = true;
            }
            for (k, (w, c)) in widths.iter().skip(1).zip(cells.iter()).enumerate() {
                let locked = cell_locks.get(k).copied().unwrap_or(false);
                let r = cell_ui(ui, *w, h, c, false, locked, true);
                if r.clicked() {
                    hit.click = true;
                }
                if r.secondary_clicked() {
                    hit.right_cell = Some(k);
                }
            }
        })
        .response;
    grid_row(ui, resp.rect, widths);
    hit
}

/// 表格列头：首列是锁定勾选框 + 文字，其余为普通表头。
pub fn lock_header(
    ui: &mut Ui,
    widths: &[f32],
    columns: &[&str],
    checked: bool,
    partial: bool,
    enabled: bool,
    hint: &str,
) -> bool {
    // 表头允许两行，长列名（英文/UI ID）不会被裁掉。
    let h = tall_row_height(ui);
    let mut toggle = false;
    let resp = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let w = widths[0];
            ui.allocate_ui_with_layout(
                egui::vec2(w, h),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_min_width(w);
                    // 勾选框与数据行的勾选框同列居中，标签向右延伸。
                    ui.add_space(((w - 18.0) * 0.5).max(0.0));
                    if lock_toggle(ui, checked, partial, enabled, hint) {
                        toggle = true;
                    }
                    ui.add_space(3.0);
                    ui.label(RichText::new(columns[0]).strong());
                },
            );
            for (w, c) in widths.iter().skip(1).zip(columns.iter().skip(1)) {
                paint_cell(ui, *w, h, c, true);
            }
        })
        .response;
    grid_row(ui, resp.rect, widths);
    toggle
}

/// 按表头文字计算最小列宽，再把剩余宽度按权重分配；避免「锁定」列文字超出表格。
pub fn fill_widths_req(ui: &Ui, weights: &[f32], headers: &[&str], lock_first: bool) -> Vec<f32> {
    let n = weights.len();
    let spacing = 6.0 * n.saturating_sub(1) as f32;
    let avail = (ui.available_width() - spacing).max(320.0);
    let font = body_font(ui);
    let mut mins: Vec<f32> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let tw = ui
                .painter()
                .layout_no_wrap((*h).to_owned(), font.clone(), Color32::BLACK)
                .size()
                .x;
            let mut m = tw + 14.0;
            if i == 0 && lock_first {
                // 勾选框与行内勾选框居中对齐，标签放在右侧；宽度需容纳两者。
                m = m.max(34.0 + 2.0 * tw);
            }
            m.max(30.0)
        })
        .collect();
    let minsum: f32 = mins.iter().sum();
    if minsum > avail {
        let s = avail / minsum;
        for m in &mut mins {
            *m *= s;
        }
    }
    let extra = (avail - mins.iter().sum::<f32>()).max(0.0);
    let total: f32 = weights.iter().sum();
    weights
        .iter()
        .zip(mins)
        .map(|(w, m)| m + extra * (w / total))
        .collect()
}

/// 给一行表格画横线 + 列分隔竖线。
pub fn grid_row(ui: &Ui, rect: egui::Rect, widths: &[f32]) {
    let line = egui::Stroke::new(1.0, Color32::from_gray(224));
    let vline = egui::Stroke::new(1.0, Color32::from_gray(232));
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, line);
    let mut x = rect.left();
    for w in widths {
        x += w + 3.0;
        ui.painter().vline(x, rect.y_range(), vline);
        x += 3.0;
    }
}
