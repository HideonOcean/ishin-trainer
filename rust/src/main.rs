#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod data;
mod i18n;
mod lang;
mod mem;
mod ui;

use eframe::egui;
use std::io::Write;

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "noto".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/NotoSansSC-subset.ttf"
        ))),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "noto".to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("noto".to_owned());
    ctx.set_fonts(fonts);
}

fn run_selftest() {
    let mut log = String::new();
    let mut child = match std::process::Command::new("cmd.exe")
        .args(["/c", "ping 127.0.0.1 -n 10 > nul"])
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            log.push_str(&format!("spawn failed: {e}\n"));
            write_log(&log);
            return;
        }
    };
    std::thread::sleep(std::time::Duration::from_millis(800));
    match mem::Mem::attach_test(child.id()) {
        Ok(m) => {
            log.push_str(&format!(
                "attach pid={} base=0x{:X}\n",
                m.pid, m.base
            ));
            let mz = m.read(0, 2);
            log.push_str(&format!(
                "module MZ={:?}\n",
                mz.as_ref().map(|b| String::from_utf8_lossy(b).to_string())
            ));
            let addr = m.alloc_rw(0x1000);
            log.push_str(&format!("alloc=0x{:X}\n", addr));
            if addr != 0 {
                let pattern = 0x1234_5678u32.to_le_bytes();
                log.push_str(&format!("write={}\n", m.write_at(addr, &pattern)));
                if let Some(back) = m.read_at(addr, 4) {
                    let v = u32::from_le_bytes([back[0], back[1], back[2], back[3]]);
                    log.push_str(&format!("read=0x{:X}\n", v));
                } else {
                    log.push_str("read failed\n");
                }
                m.free_mem(addr);
            }
        }
        Err(e) => log.push_str(&format!("attach failed: {e}\n")),
    }
    let _ = child.kill();
    let _ = child.wait();
    write_log(&log);
}

fn write_log(text: &str) {
    if let Ok(exe) = std::env::current_exe() {
        let path = exe.with_file_name("rust_selftest.log");
        if let Ok(mut f) = std::fs::File::create(path) {
            let _ = f.write_all(text.as_bytes());
        }
    }
}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--selftest") {
        run_selftest();
        return Ok(());
    }
    let lang_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("Language")));
    if let Some(dir) = lang_dir.as_deref() {
        i18n::init_slots(dir);
    }
    let lang = std::env::args()
        .find_map(|a| a.strip_prefix("--lang=").map(|v| v.to_owned()))
        .map(|v| i18n::Lang::from_code(&v))
        .unwrap_or(i18n::Lang::default());
    let title = i18n::title(lang);
    // 按物理像素 1280×720 创建窗口（egui 的尺寸单位是逻辑点，需除以系统缩放）。
    let scale = mem::system_dpi_scale();
    let inner = [1560.0 / scale, 878.0 / scale];
    let mut options = eframe::NativeOptions::default();
    options.viewport = egui::ViewportBuilder::default()
        .with_inner_size(inner)
        .with_min_inner_size([400.0, 300.0])
        .with_decorations(false)
        .with_title(title);

    eframe::run_native(
        "IshinTrainer",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            cc.egui_ctx.all_styles_mut(|style| {
                style.spacing.item_spacing = egui::vec2(6.0, 4.0);
                style.spacing.button_padding = egui::vec2(8.0, 4.0);
                // 整体字号略微放大（原 Body 15）。
                style
                    .text_styles
                    .insert(egui::TextStyle::Body, egui::FontId::proportional(16.0));
                style
                    .text_styles
                    .insert(egui::TextStyle::Button, egui::FontId::proportional(16.0));
                style
                    .text_styles
                    .insert(egui::TextStyle::Small, egui::FontId::proportional(13.0));
                style
                    .text_styles
                    .insert(egui::TextStyle::Heading, egui::FontId::proportional(20.0));
                style
                    .text_styles
                    .insert(egui::TextStyle::Monospace, egui::FontId::monospace(15.0));
            });
            Ok(Box::new(app::TrainerApp::new()))
        }),
    )
}
