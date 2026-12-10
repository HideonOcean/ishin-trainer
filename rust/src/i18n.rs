/// 界面语言槽：运行时从 `Language/*.db` 的 meta 表发现，不再写死四种语言。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Lang(pub u8);

#[derive(Clone)]
struct LangSlot {
    code: String,
    name: String,
    order: i64,
}

fn slots() -> &'static RwLock<Vec<LangSlot>> {
    static S: OnceLock<RwLock<Vec<LangSlot>>> = OnceLock::new();
    S.get_or_init(|| RwLock::new(Vec::new()))
}

fn slots_inited() -> &'static OnceLock<()> {
    static I: OnceLock<()> = OnceLock::new();
    &I
}

/// 扫描 Language 目录下的 *.db（排除 UI.db），读取 meta(code/name/order)。
/// 没有任何语言库时保留一个占位槽，界面显示 UI ID。
pub fn init_slots(dir: &std::path::Path) {
    if slots_inited().set(()).is_err() {
        return;
    }
    let mut found: Vec<LangSlot> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for ent in rd.flatten() {
            let path = ent.path();
            if path.extension().and_then(|e| e.to_str()) != Some("db") {
                continue;
            }
            let file = path.file_name().and_then(|f| f.to_str()).unwrap_or("");
            if file.eq_ignore_ascii_case("UI.db") {
                continue;
            }
            let Ok(conn) = rusqlite::Connection::open_with_flags(
                &path,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY
                    | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
            ) else {
                continue;
            };
            let meta = |k: &str| -> Option<String> {
                conn.query_row("SELECT value FROM meta WHERE key=?1", [k], |r| r.get(0))
                    .ok()
            };
            let code = meta("code").unwrap_or_else(|| {
                file.strip_suffix(".db").unwrap_or(file).to_owned()
            });
            let name = meta("name").unwrap_or_else(|| code.clone());
            let order = meta("order")
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(999);
            found.push(LangSlot { code, name, order });
        }
    }
    found.sort_by(|a, b| a.order.cmp(&b.order).then(a.code.cmp(&b.code)));
    if found.is_empty() {
        found.push(LangSlot {
            code: "none".to_owned(),
            name: "UI".to_owned(),
            order: 0,
        });
    }
    if let Ok(mut m) = slots().write() {
        *m = found;
    }
}

impl Default for Lang {
    fn default() -> Self {
        Lang(0)
    }
}

impl Lang {
    pub fn count() -> usize {
        slots().read().map(|s| s.len()).unwrap_or(1)
    }

    pub fn all() -> Vec<Lang> {
        (0..Lang::count()).map(|i| Lang(i as u8)).collect()
    }

    pub fn from_code(v: &str) -> Lang {
        let v = v.to_ascii_lowercase();
        let v = match v.as_str() {
            "hant" | "zh-hant" | "tw" => "zh-hant",
            "hans" | "zh-hans" | "cn" | "zh" => "zh-hans",
            "en" | "english" => "en",
            "ja" | "jp" | "japanese" => "ja",
            _ => v.as_str(),
        };
        let idx = slots()
            .read()
            .ok()
            .and_then(|s| s.iter().position(|x| x.code.eq_ignore_ascii_case(v)))
            .unwrap_or(0);
        Lang(idx as u8)
    }

    pub fn code(self) -> String {
        slots()
            .read()
            .ok()
            .and_then(|s| s.get(self.0 as usize).map(|x| x.code.clone()))
            .unwrap_or_else(|| "none".to_owned())
    }

    pub fn label(self) -> String {
        slots()
            .read()
            .ok()
            .and_then(|s| s.get(self.0 as usize).map(|x| x.name.clone()))
            .unwrap_or_else(|| "UI".to_owned())
    }

    pub fn hans(self) -> bool {
        self.code().eq_ignore_ascii_case("zh-Hans")
    }
}

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// 从语言库的 ui_text/ui_strings 表载入的界面文案覆盖表。
/// key 统一使用简体中文原文；文案来自 DB，源码只保留 key。
fn ui_overrides() -> &'static RwLock<HashMap<String, &'static str>> {
    static M: OnceLock<RwLock<HashMap<String, &'static str>>> = OnceLock::new();
    M.get_or_init(|| RwLock::new(HashMap::new()))
}

pub fn set_ui_overrides(map: HashMap<String, String>) {
    let mut m = match ui_overrides().write() {
        Ok(m) => m,
        Err(p) => p.into_inner(),
    };
    m.clear();
    for (k, v) in map {
        // 文案数量固定且很少，按语言切换时只泄漏数 KB，换取 &'static str 的统一接口。
        let leaked: &'static str = Box::leak(v.into_boxed_str());
        m.insert(k, leaked);
    }
}

fn override_text(key: &str) -> Option<&'static str> {
    ui_overrides()
        .read()
        .ok()
        .and_then(|m| m.get(key).copied())
}

/// 界面文案：只按 UI ID 查当前语言库；没有语言库时返回 UI ID 本身。
pub fn text(_lang: Lang, id: &'static str) -> &'static str {
    override_text(id).unwrap_or(id)
}

pub fn title(_lang: Lang) -> String {
    const TITLE_ID: &str = "ui.app.title";
    override_text(TITLE_ID).unwrap_or("IshinTrainer").to_owned()
}

/// 用运行时模板替换 `{}`（tf! 宏使用）。
pub fn fill(template: &str, args: &[String]) -> String {
    let mut out = String::new();
    let mut rest = template;
    let mut it = args.iter();
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        if let Some(a) = it.next() {
            out.push_str(a);
        } else {
            out.push_str("{}");
        }
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}
