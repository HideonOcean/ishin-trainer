use rusqlite::Connection;
use std::collections::HashMap;
use std::path::Path;

/// 启动/切换语言时一次性载入的名称表，避免 UI 每帧查 SQLite。
#[derive(Default)]
pub struct Names {
    items: HashMap<u32, String>,
    members: HashMap<u32, String>,
    skills: HashMap<usize, String>,
    weapons: HashMap<usize, String>,
    quality: HashMap<u8, String>,
    seal_rank: HashMap<u8, String>,
}

impl Names {
    pub fn item(&self, idx: u32) -> Option<&str> {
        self.items.get(&idx).map(String::as_str)
    }
    pub fn member(&self, id: u32) -> Option<&str> {
        self.members.get(&id).map(String::as_str)
    }
    pub fn skill(&self, id: usize) -> Option<&str> {
        self.skills.get(&id).map(String::as_str)
    }
    pub fn weapon(&self, idx: usize) -> Option<&str> {
        self.weapons.get(&idx).map(String::as_str)
    }
    pub fn quality(&self, v: u8) -> Option<&str> {
        self.quality.get(&v).map(String::as_str)
    }
    pub fn seal_rank(&self, v: u8) -> Option<&str> {
        // 内存里是印字节（01/02/03/0B），表里是 0..3 的等级索引。
        let idx = match v {
            1 => 0,
            2 => 1,
            3 => 2,
            0x0B => 3,
            _ => return None,
        };
        self.seal_rank.get(&idx).map(String::as_str)
    }
}

/// 独立的 UI 文案 ID 注册表（`Language/UI.db`）：
/// id → (源文本 key, 英文默认文本)。语言库只保存 id → 本地化文本。
pub struct UiDb {
    pub entries: Vec<(String, String, String)>,
}

impl UiDb {
    pub fn open(path: &Path) -> Option<Self> {
        let conn = Connection::open_with_flags(
            path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .ok()?;
        let mut st = conn
            .prepare("SELECT id, key, en FROM ui_ids ORDER BY id")
            .ok()?;
        let rows = st
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .ok()?;
        let mut entries = Vec::new();
        for row in rows.flatten() {
            entries.push(row);
        }
        Some(Self { entries })
    }
}

/// 读取 `Language/<code>.db` 中的游戏文本。
pub struct LangDb {
    conn: Connection,
}

impl LangDb {
    pub fn open(path: &Path) -> Option<Self> {
        let conn = Connection::open_with_flags(
            path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .ok()?;
        Some(Self { conn })
    }

    /// 一次性把名称表载入内存。失败或表缺失时返回空表，调用方回退到内置文本。
    pub fn load_names(&self) -> Names {
        let mut n = Names::default();
        if let Ok(mut st) = self.conn.prepare("SELECT idx, text FROM item_names") {
            if let Ok(rows) = st.query_map([], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            }) {
                for (k, v) in rows.flatten() {
                    if let Ok(k) = u32::try_from(k) {
                        n.items.insert(k, v);
                    }
                }
            }
        }
        if let Ok(mut st) = self.conn.prepare("SELECT id, text FROM members") {
            if let Ok(rows) = st.query_map([], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            }) {
                for (k, v) in rows.flatten() {
                    if let Ok(k) = u32::try_from(k) {
                        n.members.insert(k, v);
                    }
                }
            }
        }
        if let Ok(mut st) = self.conn.prepare("SELECT id, text FROM skills") {
            if let Ok(rows) = st.query_map([], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            }) {
                for (k, v) in rows.flatten() {
                    if let Ok(k) = usize::try_from(k) {
                        n.skills.insert(k, v);
                    }
                }
            }
        }
        if let Ok(mut st) = self.conn.prepare("SELECT id, text FROM weapons") {
            if let Ok(rows) = st.query_map([], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            }) {
                for (k, v) in rows.flatten() {
                    if let Ok(k) = usize::try_from(k) {
                        n.weapons.insert(k, v);
                    }
                }
            }
        }
        for (sql, dest) in [
            ("SELECT id, text FROM quality", &mut n.quality),
            ("SELECT id, text FROM seal_rank", &mut n.seal_rank),
        ] {
            if let Ok(mut st) = self.conn.prepare(sql) {
                if let Ok(rows) = st.query_map([], |r| {
                    Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
                }) {
                    for (k, v) in rows.flatten() {
                        if let Ok(k) = u8::try_from(k) {
                            dest.insert(k, v);
                        }
                    }
                }
            }
        }
        n
    }

    /// UI 文案表（旧格式，key 为简体中文原文）：用于没有 UI.db 时的兼容回退。
    pub fn ui_strings(&self) -> HashMap<String, String> {
        let mut m = HashMap::new();
        if let Ok(mut st) = self.conn.prepare("SELECT key, text FROM ui_strings") {
            if let Ok(rows) = st.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            }) {
                for (k, v) in rows.flatten() {
                    m.insert(k, v);
                }
            }
        }
        m
    }

    /// 新格式：id → 当前语言文本。
    pub fn ui_text_map(&self) -> HashMap<String, String> {
        let mut m = HashMap::new();
        if let Ok(mut st) = self.conn.prepare("SELECT id, text FROM ui_text") {
            if let Ok(rows) = st.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            }) {
                for (k, v) in rows.flatten() {
                    m.insert(k, v);
                }
            }
        }
        m
    }
}
