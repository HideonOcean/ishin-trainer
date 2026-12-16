use crate::{data, mem::Mem};
use eframe::egui::{self, Color32, RichText, Ui};
use std::time::{Duration, Instant};

use crate::i18n::{title as ui_title, text as ui_text, Lang};

macro_rules! t {
    ($self:expr, $id:expr) => {
        ui_text($self.lang, $id)
    };
}

macro_rules! tf {
    ($self:expr, $id:expr $(, $arg:expr)* $(,)?) => {
        crate::i18n::fill(ui_text($self.lang, $id), &[$( ($arg).to_string() ),*])
    };
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Basic,
    Styles,
    Items,
    Members,
    Weapons,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatKind {
    U32,
    U16,
    F32,
}

#[derive(Clone, Copy)]
enum Num {
    U(u64),
    F(f32),
}

struct StatRow {
    name_id: &'static str,
    off: usize,
    kind: StatKind,
    now: Option<Num>,
    staged: Option<Num>,
    dirty: bool,
    /// 锁定：玩家不可编辑，游戏改写后被动写回。
    lock: bool,
    lock_val: Num,
}

impl StatRow {
    fn name(&self, lang: Lang) -> &'static str {
        ui_text(lang, self.name_id)
    }
    /// 当前表格里显示的数值：优先显示尚未写入的暂存值。
    fn shown(&self) -> Option<Num> {
        self.staged.or(self.now)
    }
}

#[derive(Clone, Copy)]
struct StyleRow {
    level: u8,
    orbs: u8,
    level_now: u8,
    orbs_now: u8,
    staged_level: Option<u8>,
    staged_orbs: Option<u8>,
    dirty: bool,
    lock_level: bool,
    lock_orbs: bool,
    lock_level_val: u8,
    lock_orbs_val: u8,
}

impl StyleRow {
    fn new() -> Self {
        Self {
            level: 0,
            orbs: 0,
            level_now: 0,
            orbs_now: 0,
            staged_level: None,
            staged_orbs: None,
            dirty: false,
            lock_level: false,
            lock_orbs: false,
            lock_level_val: 0,
            lock_orbs_val: 0,
        }
    }
    fn shown_level(&self) -> u8 {
        self.staged_level.unwrap_or(self.level)
    }
    fn shown_orbs(&self) -> u8 {
        self.staged_orbs.unwrap_or(self.orbs)
    }
}

#[derive(Clone, Copy)]
struct ItemSlot {
    raw: [u8; data::ITEM_STRIDE],
    id: u32,
    qty: u32,
    orig_id: u32,
    orig_qty: u32,
    dirty: bool,
    /// 锁定「物品 ID」：玩家无法修改，游戏改动后被动写回。
    lock_id: bool,
    /// 锁定「数量」：玩家无法修改，游戏改动后被动写回。
    lock_qty: bool,
    /// 锁定时的目标值（解除锁定前始终以它为准）。
    lock_id_val: u32,
    lock_qty_val: u32,
}

impl ItemSlot {
    fn new() -> Self {
        Self {
            raw: [0; data::ITEM_STRIDE],
            id: 0,
            qty: 0,
            orig_id: 0,
            orig_qty: 0,
            dirty: false,
            lock_id: false,
            lock_qty: false,
            lock_id_val: 0,
            lock_qty_val: 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CatKind {
    /// 持有物品：每格固定 1 个道具，只能换道具，不能改数量。
    Held,
    /// 农作物 / 鱼类 / 装备材料：道具固定，只能改数量。
    Inline,
    /// 仓库：可换道具、可改数量。
    Warehouse,
}

struct ItemCat {
    name_id: &'static str,
    /// 该分类应有的 item.bin KIND；None 表示可混合（持有物品/仓库）。
    expected_kind: Option<u8>,
    base: usize,
    count: usize,
    slots: Vec<ItemSlot>,
    loaded: bool,
    kind: CatKind,
}

#[derive(Clone, Copy)]
struct MemberSlot {
    char_id: u32,
    level: u32,
    exp: u32,
    cd: u32,
    reborn: u32,
    crew: u32,
    corporal: u32,
    orig: [u32; 7],
    dirty: bool,
    /// 7 个字段各占一位：0 人物、1 等级、2 经验、3 技能槽、4 转生、5 队员技、6 伍长技。
    lock_mask: u8,
    lock_vals: [u32; 7],
}

impl MemberSlot {
    fn new() -> Self {
        Self {
            char_id: 0,
            level: 0,
            exp: 0,
            cd: 0,
            reborn: 0,
            crew: 0,
            corporal: 0,
            orig: [0; 7],
            dirty: false,
            lock_mask: 0,
            lock_vals: [0; 7],
        }
    }
    fn current(&self) -> [u32; 7] {
        [self.char_id, self.level, self.exp, self.cd, self.reborn, self.crew, self.corporal]
    }
    fn set_field(&mut self, k: usize, v: u32) {
        match k {
            0 => self.char_id = v,
            1 => self.level = v,
            2 => self.exp = v,
            3 => self.cd = v,
            4 => self.reborn = v,
            5 => self.crew = v,
            6 => self.corporal = v,
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
struct WeaponSlot {
    raw: [u8; data::WEAPON_STRIDE],
    orig: [u8; data::WEAPON_STRIDE],
    dirty: bool,
    /// 整格锁定（24 bytes 全部按锁定值写回）。
    lock_all: bool,
    lock_id: bool,
    lock_level: bool,
    lock_seals: bool,
    lock_vals: [u8; data::WEAPON_STRIDE],
}

impl WeaponSlot {
    fn new() -> Self {
        Self {
            raw: [0; data::WEAPON_STRIDE],
            orig: [0; data::WEAPON_STRIDE],
            dirty: false,
            lock_all: false,
            lock_id: false,
            lock_level: false,
            lock_seals: false,
            lock_vals: [0; data::WEAPON_STRIDE],
        }
    }
    fn any_lock(&self) -> bool {
        self.lock_all || self.lock_id || self.lock_level || self.lock_seals
    }
    fn nonempty(&self) -> bool {
        let id16 = (self.raw[0] as u32) | ((self.raw[1] as u32) << 8);
        id16 != 0 && id16 != 0xFFFF
    }
}

struct WeaponCat {
    base: usize,
    slots: Vec<WeaponSlot>,
    loaded: bool,
}


#[derive(Clone, Copy)]
enum EditTarget {
    Item(usize, usize),
    Member(usize),
    Weapon(usize, usize),
}

struct EditState {
    target: EditTarget,
    title: String,
    item_id: u32,
    item_qty: i64,
    qty_editable: bool,
    item_search: String,
    weapon_search: String,
    item_lock_id: bool,
    item_lock_qty: bool,
    just_opened: bool,
    member_idx: usize,
    member_vals: [i64; 6],
    member_lock_mask: u8,
    wid: String,
    wlevel: i64,
    weapon_qty: i64,
    weapon_ammo: bool,
    wskill: [i32; 7],
    wseal: [i64; 7],
    weapon_lock_all: bool,
    weapon_lock_id: bool,
    weapon_lock_level: bool,
    weapon_lock_seals: bool,
    weapon_orig_id: u32,
    weapon_orig_slots: u8,
    error: String,
}

pub struct TrainerApp {
    tab: Tab,
    lang: Lang,
    mem: Option<Mem>,
    lang_db: Option<crate::lang::LangDb>,
    names: crate::lang::Names,
    /// 是否加载到语言库；否则界面显示 UI ID、名称显示原始数组/字节。
    lang_available: bool,
    off: data::Offsets,
    status: String,
    status_ok: bool,
    message: Option<(String, bool)>,
    instant: bool,
    auto_attach: bool,
    last_attach_try: Instant,

    stats: Vec<StatRow>,
    styles: [StyleRow; 5],
    focus_stat: Option<usize>,
    focus_style: Option<(usize, u8)>,
    frames: u32,
    shot_path: Option<String>,

    item_cats: Vec<ItemCat>,
    item_cat: usize,
    warehouse_search: String,
    /// 锁定值的被动回写节流：每 1000ms 检查一次，检测到游戏改写才写回。
    last_lock_check: Instant,

    members: Vec<MemberSlot>,
    members_loaded: bool,
    crew_count: i64,
    gauge_value: i64,

    weapon_cats: Vec<WeaponCat>,
    weapon_cat: usize,

    edit: Option<EditState>,
}

impl TrainerApp {
    pub fn new() -> Self {
        let lang_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("Language")));
        if let Some(dir) = lang_dir.as_deref() {
            crate::i18n::init_slots(dir);
        }
        let mut app = Self {
            tab: Tab::Basic,
            lang: Lang::default(),
            mem: None,
            lang_db: None,
            names: crate::lang::Names::default(),
            lang_available: false,
            off: data::DEFAULT_EDITION.off,
            status: ui_text(Lang::default(), "ui.msg.not-attached").to_owned(),
            status_ok: false,
            message: None,
            instant: true,
            auto_attach: true,
            last_attach_try: Instant::now() - Duration::from_secs(10),
            stats: Self::make_stats(),
            styles: [StyleRow::new(); 5],
            focus_stat: None,
            focus_style: None,
            frames: 0,
            shot_path: None,
            item_cats: Self::make_item_cats(),
            item_cat: 0,
            warehouse_search: String::new(),
            last_lock_check: Instant::now(),
            members: (0..data::MEMBER_COUNT).map(|_| MemberSlot::new()).collect(),
            members_loaded: false,
            crew_count: 0,
            gauge_value: 100,
            weapon_cats: Self::make_weapon_cats(),
            weapon_cat: 0,
            edit: None,
        };
        #[cfg(debug_assertions)]
        if std::env::args().any(|a| a == "--demo-locks") {
            app.demo_locks();
        }
        for a in std::env::args() {
            if let Some(v) = a.strip_prefix("--shot=") {
                app.shot_path = Some(v.to_owned());
            }
            if let Some(v) = a.strip_prefix("--lang=") {
                app.lang = Lang::from_code(&v);
            }
            if let Some(v) = a.strip_prefix("--tab=") {
                app.tab = match v {
                    "1" => Tab::Styles,
                    "2" => Tab::Items,
                    "3" => Tab::Members,
                    "4" => Tab::Weapons,
                    _ => Tab::Basic,
                };
            }
            if let Some(v) = a.strip_prefix("--edit-item=") {
                let p: Vec<usize> = v.split(',').filter_map(|x| x.parse().ok()).collect();
                if p.len() == 2 {
                    app.open_edit(EditTarget::Item(p[0], p[1]));
                }
            }
            if let Some(v) = a.strip_prefix("--edit-member=") {
                if let Ok(i) = v.parse::<usize>() {
                    app.open_edit(EditTarget::Member(i));
                }
            }
            if let Some(v) = a.strip_prefix("--weaponcat=") {
                if let Ok(i) = v.parse::<usize>() {
                    app.weapon_cat = i.min(app.weapon_cats.len().saturating_sub(1));
                }
            }
            if let Some(v) = a.strip_prefix("--itemsearch=") {
                app.warehouse_search = v.to_owned();
                app.item_cat = 1;
                app.tab = Tab::Items;
            }
            if let Some(v) = a.strip_prefix("--itemcat=") {
                if let Ok(i) = v.parse::<usize>() {
                    app.item_cat = i.min(app.item_cats.len().saturating_sub(1));
                }
            }
            if let Some(v) = a.strip_prefix("--edit-weapon=") {
                let p: Vec<usize> = v.split(',').filter_map(|x| x.parse().ok()).collect();
                if p.len() == 2 {
                    app.open_edit(EditTarget::Weapon(p[0], p[1]));
                }
            }
        }
        app.reload_lang_db();
        app.try_attach(true);
        app
    }

    /// 按当前语言加载 Language/<code>.db；文件不存在时回退到内置数据。
    fn reload_lang_db(&mut self) {
        let code = self.lang.code();
        let dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("Language")));
        let path = dir.as_ref().map(|d| d.join(format!("{code}.db")));
        let ui_path = dir.as_ref().map(|d| d.join("UI.db"));
        self.lang_db = path.as_deref().and_then(crate::lang::LangDb::open);
        self.lang_available = self.lang_db.is_some();
        if let Some(db) = &self.lang_db {
            self.names = db.load_names();
            let mut overrides = std::collections::HashMap::new();
            if let Some(ui) = ui_path.as_deref().and_then(crate::lang::UiDb::open) {
                let lang_map = db.ui_text_map();
                let legacy = db.ui_strings();
                for (id, key, en) in ui.entries {
                    let text = lang_map
                        .get(&id)
                        .cloned()
                        .or_else(|| legacy.get(&key).cloned())
                        .or_else(|| {
                            if self.lang.code().eq_ignore_ascii_case("en") {
                                Some(en)
                            } else {
                                None
                            }
                        });
                    if let Some(text) = text {
                        overrides.insert(id, text);
                    }
                }
            } else {
                // 没有 UI.db 时无法把 ID 映射到文案，保留编译期行为。
                overrides = db.ui_strings();
            }
            crate::i18n::set_ui_overrides(overrides);
        } else {
            // 没有任何 <Language>.db：不显示源码回退文本，而是显示 UI.db 的 ID 占位符。
            self.names = crate::lang::Names::default();
            let mut overrides = std::collections::HashMap::new();
            if let Some(ui) = ui_path.as_deref().and_then(crate::lang::UiDb::open) {
                for (id, _key, _en) in ui.entries {
                    overrides.insert(id.clone(), id);
                }
            }
            crate::i18n::set_ui_overrides(overrides);
        }
    }

    /// 仓库/特殊弹的唯一 ID 检查：返回同分类中其他占用该 ID 的槽位。
    fn item_used_elsewhere(&self, c: usize, slot: usize, id: u32) -> Option<usize> {
        if id == 0 {
            return None;
        }
        self.item_cats[c]
            .slots
            .iter()
            .enumerate()
            .position(|(j, s)| j != slot && s.id == id)
    }

    fn weapon_used_elsewhere(&self, c: usize, slot: usize, id16: u32) -> Option<usize> {
        if id16 == 0 || id16 == 0xFFFF {
            return None;
        }
        self.weapon_cats[c].slots.iter().enumerate().position(|(j, s)| {
            j != slot
                && ((s.raw[0] as u32) | ((s.raw[1] as u32) << 8)) == (id16 & 0xFFFF)
        })
    }

    // ---- 文本查询：优先内存名称缓存（启动时从 SQLite 载入），缺失时回退内置数据 ----
    fn item_name(&self, id: u32) -> String {
        if !self.lang_available {
            return format!("0x{:04X}", id);
        }
        if id == 0 {
            return ui_text(self.lang, "ui.msg.empty").to_owned();
        }
        if let Some(s) = self.names.item(id & 0xFFFF) {
            return s.to_owned();
        }
        format!("0x{:04X}", id)
    }

    fn item_cat_name(&self, i: usize) -> &'static str {
        let c = &self.item_cats[i];
        ui_text(self.lang, c.name_id)
    }

    fn member_category(&self, cat: &str) -> String {
        let id = match cat {
            "金卡" => Some("ui.msg.gold-card"),
            "紫卡" => Some("ui.msg.purple-card"),
            "師傅" | "师傅" => Some("ui.msg.master"),
            _ => None,
        };
        match id {
            Some(id) => ui_text(self.lang, id).to_owned(),
            None => cat.to_owned(),
        }
    }

    fn member_name(&self, id: u32) -> String {
        if !self.lang_available {
            return format!("0x{:03X}", id);
        }
        if id == 0 {
            return ui_text(self.lang, "ui.msg.empty").to_owned();
        }
        if let Some(s) = self.names.member(id) {
            return s.to_owned();
        }
        format!("0x{:03X}", id)
    }

    fn skill_name(&self, id: usize) -> String {
        if !self.lang_available {
            return format!("0x{:02X}", id);
        }
        if let Some(s) = self.names.skill(id) {
            return s.to_owned();
        }
        format!("0x{:02X}", id)
    }

    fn weapon_name(&self, id16: u32) -> String {
        if !self.lang_available {
            return format!("0x{:04X}", id16);
        }
        if id16 == 0 || id16 == 0xFFFF {
            ui_text(self.lang, "ui.msg.empty").to_owned()
        } else {
            self.item_name(id16)
        }
    }

    fn weapon_cat_name(&self, idx: usize) -> String {
        if !self.lang_available {
            return format!("[{idx}]");
        }
        if let Some(s) = self.names.weapon(idx) {
            return s.to_owned();
        }
        format!("[{idx}]")
    }

    fn quality_name(&self, v: u8) -> String {
        if !self.lang_available {
            return format!("0x{:02X}", v);
        }
        if let Some(s) = self.names.quality(v) {
            return s.to_owned();
        }
        format!("0x{:02X}", v)
    }

    fn seal_rank_short(&self, v: u8) -> Option<String> {
        if !self.lang_available {
            return None;
        }
        self.names.seal_rank(v).map(|s| s.to_owned())
    }

    fn seal_rank_text(&self, v: u8) -> String {
        if v == 0 {
            return ui_text(self.lang, "ui.msg.none").to_owned();
        }
        self.seal_rank_short(v).unwrap_or_else(|| format!("0x{:02X}", v))
    }

    /// 武器 ID 候选：内置游戏静态表 + 当前 7 个装备分类里实际出现的 ID。
    /// 后者是运行时探测，可发现静态表遗漏的 DLC/特殊武器（标记为「检测」）。
    fn weapon_choices(&self, cat: usize) -> Vec<(u16, bool)> {
        let expected = weapon_cat_kind(cat);
        let mut map = std::collections::BTreeMap::new();
        for &(id, _) in data::WEAPON_SEAL_SLOTS {
            if item_kind(id as u32) == Some(expected) {
                map.insert(id, false);
            }
        }
        if expected == 9 {
            // 特殊弹不在 item_weapon_parameter 里；使用 item.bin 中已知的弹种范围。
            for &(id, _kind) in data::ITEM_KINDS {
                if (0x020B..=0x0210).contains(&id) {
                    map.insert(id, false);
                }
            }
        }
        if let Some(wcat) = self.weapon_cats.get(cat) {
            for slot in &wcat.slots {
                if slot.nonempty() {
                    let id = ((slot.raw[0] as u16) | ((slot.raw[1] as u16) << 8)) as u16;
                    // 只把本分类的运行时 ID 并入候选；其他分类的可能是数据错位。
                    // 特殊弹按已知 ID 段处理（item.bin 对 0x020B 的 KIND 标注不同）。
                    let kind_ok = if expected == 9 {
                        is_ammo_id(id as u32) || item_kind(id as u32) == Some(9)
                    } else {
                        item_kind(id as u32).map_or(true, |k| k == expected)
                    };
                    if kind_ok {
                        map.entry(id).or_insert(true);
                    }
                }
            }
        }
        map.into_iter().collect()
    }

    fn seal_list(&self, raw: &[u8]) -> String {
        let id16 = (raw[0] as u32) | ((raw[1] as u32) << 8);
        // 静态 slot_num 对部分特殊武器为 0（吉行/旋风等），但记录里已有
        // 实际使用的印槽；取两者较大值，避免表格显示“无印”。
        let slots = known_seal_slots(id16)
            .unwrap_or(0)
            .max(raw_used_seal_slots(raw))
            .min(7);
        let mut parts: Vec<String> = Vec::new();
        for k in 0..slots as usize {
            let sid = raw[10 + k * 2] as usize;
            let lvl = raw[11 + k * 2];
            // 等级 0 表示该槽未装备印；部分武器会残留技能 ID（如 1=教育），
            // 只看等级，避免空槽仍显示「玉印:教育」。
            if sid == 0 || lvl == 0 {
                continue;
            }
            let mut s = self.skill_name(sid);
            if let Some(r) = self.seal_rank_short(lvl) {
                s.push('·');
                s.push_str(&r);
            }
            parts.push(s);
        }
        if parts.is_empty() {
            "—".to_owned()
        } else {
            parts.join("  ")
        }
    }

    /// 与 `make_stats` 的顺序一一对应。
    fn stat_offsets(off: data::Offsets) -> [usize; 10] {
        [
            off.money,
            off.virtue,
            off.wood_tag,
            off.shogi,
            off.fighting_orb,
            off.lottery,
            off.heat,
            off.heat_max,
            off.hp,
            off.hp_max,
        ]
    }

    fn make_stats() -> Vec<StatRow> {
        let offs = Self::stat_offsets(data::DEFAULT_EDITION.off);
        let d: [(&'static str, StatKind); 10] = [
            ("ui.stat.money", StatKind::U32),
            ("ui.stat.virtue", StatKind::U32),
            ("ui.stat.wood-tag", StatKind::U32),
            ("ui.stat.shogi-pts", StatKind::U32),
            ("ui.stat.fighting-orb", StatKind::U32),
            ("ui.stat.lottery", StatKind::U16),
            ("ui.stat.heat", StatKind::F32),
            ("ui.stat.heat-max", StatKind::F32),
            ("ui.stat.hp", StatKind::U16),
            ("ui.stat.hp-max", StatKind::U16),
        ];
        d.iter()
            .zip(offs)
            .map(|((name_id, kind), off)| StatRow {
                name_id,
                off,
                kind: *kind,
                now: None,
                staged: None,
                dirty: false,
                lock: false,
                lock_val: Num::U(0),
            })
            .collect()
    }

    /// 仅调试构建：填充示例数据并预置若干锁定，用于截图检查锁定配色。
    #[cfg(debug_assertions)]
    fn demo_locks(&mut self) {
        self.stats[0].now = Some(Num::U(123456));
        self.stats[0].lock = true;
        self.stats[0].lock_val = Num::U(123456);
        self.stats[8].now = Some(Num::U(500));
        self.stats[8].lock = true;
        self.stats[8].lock_val = Num::U(500);
        self.styles[0].level = 10;
        self.styles[0].orbs = 3;
        self.styles[0].level_now = 10;
        self.styles[0].orbs_now = 3;
        self.styles[0].lock_level = true;
        self.styles[0].lock_level_val = 10;
        self.styles[1].level = 8;
        self.styles[1].orbs = 2;
        self.styles[1].level_now = 8;
        self.styles[1].orbs_now = 2;
        self.styles[1].lock_orbs = true;
        self.styles[1].lock_orbs_val = 2;
        self.item_cats[1].loaded = true;
        for (i, id) in [2u32, 3, 4, 5, 6, 7].into_iter().enumerate() {
            let s = &mut self.item_cats[1].slots[i];
            s.id = id;
            s.qty = 5;
            s.orig_id = id;
            s.orig_qty = 5;
        }
        self.weapon_cats[3].loaded = true;
        {
            let s = &mut self.weapon_cats[3].slots[0];
            s.raw[0] = 0x0B;
            s.raw[1] = 0x02;
            s.raw[6] = 5;
            s.raw[9] = 0;
            s.orig = s.raw;
        }
        self.weapon_cats[0].loaded = true;
        {
            let s = &mut self.weapon_cats[0].slots[0];
            let id = 340u16;
            s.raw[0] = (id & 0xFF) as u8;
            s.raw[1] = (id >> 8) as u8;
            s.raw[6] = 1;
            s.raw[9] = 2;
            s.raw[10] = 1;
            s.raw[11] = 1;
            s.orig = s.raw;
            s.lock_all = false;
            s.lock_vals = s.raw;
        }
    }

    fn warehouse_base(off: data::Offsets) -> usize {
        off.bag + data::BAG_SLOTS * data::ITEM_STRIDE
    }

    fn item_bases(off: data::Offsets) -> [usize; 5] {
        [
            off.bag,
            Self::warehouse_base(off),
            off.crop - data::ITEM_QTY_OFF,
            off.fish - data::ITEM_QTY_OFF,
            off.material - data::ITEM_QTY_OFF,
        ]
    }

    fn make_item_cats() -> Vec<ItemCat> {
        let bases = Self::item_bases(data::DEFAULT_EDITION.off);
        let defs: [(&'static str, usize, CatKind, Option<u8>); 5] = [
            ("ui.cat.held", data::BAG_SLOTS, CatKind::Held, None),
            ("ui.msg.storage", data::WAREHOUSE_SLOTS, CatKind::Warehouse, None),
            ("ui.cat.crops", data::CROP_SLOTS, CatKind::Inline, Some(1)),
            ("ui.cat.fish", data::FISH_SLOTS, CatKind::Inline, Some(2)),
            ("ui.cat.materials", data::MATERIAL_SLOTS, CatKind::Inline, Some(12)),
        ];
        defs.iter()
            .zip(bases)
            .map(|((name_id, count, kind, expected_kind), base)| ItemCat {
                name_id,
                expected_kind: *expected_kind,
                base,
                count: *count,
                slots: (0..*count).map(|_| ItemSlot::new()).collect(),
                loaded: false,
                kind: *kind,
            })
            .collect()
    }

    fn make_weapon_cats() -> Vec<WeaponCat> {
        (0..data::WEAPON_NAMES_HANT.len())
            .map(|i| WeaponCat {
                base: data::DEFAULT_EDITION.off.weapons[i],
                slots: (0..data::WEAPON_SLOTS).map(|_| WeaponSlot::new()).collect(),
                loaded: false,
            })
            .collect()
    }

    /// 附加成功后，把界面用到的所有地址切到实际版本。
    fn apply_offsets(&mut self, off: data::Offsets) {
        self.off = off;
        for (row, o) in self.stats.iter_mut().zip(Self::stat_offsets(off)) {
            row.off = o;
            row.now = None;
            row.staged = None;
            row.dirty = false;
        }
        for (cat, base) in self.item_cats.iter_mut().zip(Self::item_bases(off)) {
            cat.base = base;
            cat.loaded = false;
        }
        for (cat, base) in self.weapon_cats.iter_mut().zip(off.weapons) {
            cat.base = base;
            cat.loaded = false;
        }
        self.members_loaded = false;
    }

    fn set_msg(&mut self, text: impl Into<String>, err: bool) {
        self.message = Some((text.into(), err));
    }

    fn try_attach(&mut self, silent: bool) {
        if self.mem.is_some() {
            return;
        }
        match Mem::attach(self.lang) {
            Ok(m) => {
                self.status = tf!(self, "ui.msg.attached-pid", m.edition.name, m.pid);
                self.status_ok = true;
                self.apply_offsets(m.off);
                self.mem = Some(m);
                self.reset_loaded();
                self.read_stats();
                if !silent {
                    self.set_msg(t!(self, "ui.msg.attached"), false);
                }
            }
            Err(e) => {
                self.status = t!(self, "ui.msg.not-attached").to_owned();
                self.status_ok = false;
                if !silent {
                    self.set_msg(e, true);
                }
            }
        }
    }

    fn refresh_status(&mut self) {
        if let Some(m) = &self.mem {
            self.status = tf!(self, "ui.msg.attached-pid", m.edition.name, m.pid);
            self.status_ok = true;
        } else {
            self.status = t!(self, "ui.msg.not-attached").to_owned();
            self.status_ok = false;
        }
    }

    fn reset_loaded(&mut self) {
        for c in &mut self.item_cats {
            c.loaded = false;
        }
        self.members_loaded = false;
        for c in &mut self.weapon_cats {
            c.loaded = false;
        }
    }

    fn check_alive(&mut self) {
        let dead = match &self.mem {
            Some(m) => !m.alive(),
            None => false,
        };
        if dead {
            self.mem = None;
            self.status = t!(self, "ui.msg.game-exited").to_owned();
            self.status_ok = false;
            self.reset_loaded();
        }
    }

    // ---------------- reading ----------------
    fn read_stats(&mut self) {
        let Some(m) = &self.mem else { return; };
        for row in &mut self.stats {
            if row.lock {
                row.now = Some(row.lock_val);
                row.staged = None;
                row.dirty = false;
                continue;
            }
            let v = match row.kind {
                StatKind::U32 => m.u32(row.off).map(|v| Num::U(v as u64)),
                StatKind::U16 => m.u16(row.off).map(|v| Num::U(v as u64)),
                StatKind::F32 => m.f32(row.off).map(Num::F),
            };
            row.now = v;
            if v.is_some() {
                row.staged = None;
                row.dirty = false;
            }
        }
        self.read_styles();
    }

    fn read_styles(&mut self) {
        let lv = self.mem.as_ref().and_then(|m| m.read(self.off.style_levels, 5));
        let ob = self.mem.as_ref().and_then(|m| m.read(self.off.style_orbs, 5));
        if let Some(a) = lv {
            for i in 0..5 {
                if self.styles[i].lock_level {
                    self.styles[i].level = self.styles[i].lock_level_val;
                    self.styles[i].level_now = self.styles[i].lock_level_val;
                } else {
                    self.styles[i].level = a[i];
                    self.styles[i].level_now = a[i];
                }
                self.styles[i].staged_level = None;
                self.styles[i].dirty = false;
            }
        }
        if let Some(a) = ob {
            for i in 0..5 {
                if self.styles[i].lock_orbs {
                    self.styles[i].orbs = self.styles[i].lock_orbs_val;
                    self.styles[i].orbs_now = self.styles[i].lock_orbs_val;
                } else {
                    self.styles[i].orbs = a[i];
                    self.styles[i].orbs_now = a[i];
                }
                self.styles[i].staged_orbs = None;
                self.styles[i].dirty = false;
            }
        }
    }

    fn read_items(&mut self, c: usize) {
        // 持有物品 / 仓库：刷新时按内存中的实际数组探测格数。
        if c == 0 || c == 1 {
            // 仓库上限默认 = 可携带道具的种类数；持有物品上限 40。
            let (max, fallback, min) = if c == 0 {
                (data::BAG_SLOTS, data::BAG_SLOTS, 20)
            } else {
                (data::ITEMS.len(), data::ITEMS.len(), 20)
            };
            // 存档尚未载入时内存多为 0/未初始化，探测结果不可信：
            // 要求至少见过一个非空道具，且容量不低于最小可信值。
            let cap = self
                .detect_item_capacity(c, max)
                .filter(|&n| n >= min)
                .unwrap_or(fallback);
            let cap = cap.clamp(1, max);
            let cat = &mut self.item_cats[c];
            if cat.count != cap {
                cat.count = cap;
                cat.slots.resize_with(cap, ItemSlot::new);
                cat.loaded = false;
            }
        }
        let Some(m) = &self.mem else { return; };
        let (base, count) = (self.item_cats[c].base, self.item_cats[c].count);
        let Some(buf) = m.read(base, count * data::ITEM_STRIDE) else {
            self.set_msg(tf!(self, "ui.msg.failed-to-read", self.item_cat_name(c)), true);
            return;
        };
        for i in 0..count {
            let o = i * data::ITEM_STRIDE;
            let mut raw = [0u8; data::ITEM_STRIDE];
            raw.copy_from_slice(&buf[o..o + data::ITEM_STRIDE]);
            let mem_id = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
            let mem_qty = (raw[6] as u32) | ((raw[7] as u32) << 8) | ((raw[8] as u32) << 16);
            // 已锁定的字段以锁定目标值为准：刷新不会被游戏里的临时改动带偏。
            let old = self.item_cats[c].slots.get(i).copied().unwrap_or_else(ItemSlot::new);
            let id = if old.lock_id { old.lock_id_val } else { mem_id };
            let qty = if old.lock_qty { old.lock_qty_val } else { mem_qty };
            raw[0..4].copy_from_slice(&id.to_le_bytes());
            raw[6] = (qty & 0xFF) as u8;
            raw[7] = ((qty >> 8) & 0xFF) as u8;
            raw[8] = ((qty >> 16) & 0xFF) as u8;
            self.item_cats[c].slots[i] = ItemSlot {
                raw,
                id,
                qty,
                orig_id: id,
                orig_qty: qty,
                dirty: false,
                ..old
            };
        }
        self.item_cats[c].loaded = true;
        if let Some(expect) = self.item_cats[c].expected_kind {
            let bad = self.item_cats[c]
                .slots
                .iter()
                .filter(|s| s.id != 0 && item_kind(s.id).map_or(false, |k| k != expect))
                .count();
            if bad > 0 {
                let name = self.item_cat_name(c);
                self.set_msg(
                    tf!(
                        self,
                        "ui.msg.category-mismatch",
                        name,
                        bad
                    ),
                    true,
                );
            }
        }
    }

    /// 从数组实际内容推断格数：连续 8 格既不是空槽、也不是已知道具，视为数组结束。
    fn detect_item_capacity(&self, c: usize, max: usize) -> Option<usize> {
        let m = self.mem.as_ref()?;
        let base = self.item_cats[c].base;
        let buf = m.read(base, max * data::ITEM_STRIDE)?;
        let mut bad = 0usize;
        let mut seen_item = false;
        for i in 0..max {
            let o = i * data::ITEM_STRIDE;
            let raw = &buf[o..o + data::ITEM_STRIDE];
            let empty = raw.iter().all(|&b| b == 0);
            let id = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
            let qty = (raw[6] as u32) | ((raw[7] as u32) << 8) | ((raw[8] as u32) << 16);
            let known = data::ITEMS.iter().any(|d| d.id == id)
                || (id & 0xFFFF_0000) == data::ITEM_HIGH_BASE;
            let valid = empty || (known && qty <= 999_999);
            if !empty && valid {
                seen_item = true;
            }
            if valid {
                bad = 0;
            } else {
                bad += 1;
                if bad >= 8 {
                    // 一个道具都没见过就遇到“数组结束”，说明还没载入存档。
                    return if seen_item { Some(i + 1 - 8) } else { None };
                }
            }
        }
        None
    }

    fn read_members(&mut self) {
        let Some(m) = &self.mem else { return; };
        let total = data::MEMBER_COUNT * data::MEMBER_STRIDE;
        let Some(buf) = m.read(self.off.member_base, total) else {
            self.set_msg(t!(self, "ui.msg.failed-to-read-crew-data"), true);
            return;
        };
        for i in 0..data::MEMBER_COUNT {
            let o = i * data::MEMBER_STRIDE;
            let rd = |rel: usize| {
                let p = o + rel;
                u32::from_le_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]])
            };
            let old = self.members[i];
            let mut s = MemberSlot::new();
            s.char_id = rd(data::MEMBER_CHAR_ID);
            s.level = rd(data::MEMBER_LEVEL);
            s.exp = rd(data::MEMBER_EXP);
            s.cd = rd(data::MEMBER_CD);
            s.reborn = rd(data::MEMBER_REBORN);
            s.crew = rd(data::MEMBER_CREW_SKILL);
            s.corporal = rd(data::MEMBER_CORPORAL_SKILL);
            s.lock_mask = old.lock_mask;
            s.lock_vals = old.lock_vals;
            for k in 0..7 {
                if s.lock_mask & (1 << k) != 0 {
                    s.set_field(k, s.lock_vals[k]);
                }
            }
            s.orig = s.current();
            self.members[i] = s;
        }
        self.members_loaded = true;
        if let Some(v) = m.u8(self.off.crew_count) {
            self.crew_count = v as i64;
        }
    }

    fn read_weapons(&mut self, c: usize) {
        let Some(m) = &self.mem else { return; };
        let base = self.weapon_cats[c].base;
        let Some(buf) = m.read(base, data::WEAPON_SLOTS * data::WEAPON_STRIDE) else {
            self.set_msg(tf!(self, "ui.msg.failed-to-read", self.weapon_cat_name(c)), true);
            return;
        };
        for i in 0..data::WEAPON_SLOTS {
            let o = i * data::WEAPON_STRIDE;
            let mut raw = [0u8; data::WEAPON_STRIDE];
            raw.copy_from_slice(&buf[o..o + data::WEAPON_STRIDE]);
            let old = self.weapon_cats[c].slots[i];
            apply_weapon_lock_values(&mut raw, &old);
            self.weapon_cats[c].slots[i] = WeaponSlot {
                raw,
                orig: raw,
                dirty: false,
                ..old
            };
        }
        self.weapon_cats[c].loaded = true;
        let expect = weapon_cat_kind(c);
        let bad = self.weapon_cats[c]
            .slots
            .iter()
            .filter(|s| {
                if !s.nonempty() {
                    return false;
                }
                let id = (s.raw[0] as u32) | ((s.raw[1] as u32) << 8);
                if expect == 9 && is_ammo_id(id) {
                    return false;
                }
                item_kind(id).map_or(false, |k| k != expect)
            })
            .count();
        if bad > 0 {
            let name = self.weapon_cat_name(c);
            self.set_msg(tf!(self, "ui.msg.category-mismatch", name, bad), true);
        }
    }

    /// 切页时在已附加的情况下强制刷新当前页数据。
    fn refresh_current_tab(&mut self) {
        if self.mem.is_none() {
            return;
        }
        match self.tab {
            Tab::Basic => self.read_stats(),
            Tab::Styles => self.read_styles(),
            Tab::Items => {
                let c = self.item_cat;
                self.read_items(c);
            }
            Tab::Members => self.read_members(),
            Tab::Weapons => {
                let c = self.weapon_cat;
                self.read_weapons(c);
            }
        }
    }

    fn ensure_tab_loaded(&mut self) {
        if self.mem.is_none() {
            return;
        }
        match self.tab {
            Tab::Items => {
                if !self.item_cats[self.item_cat].loaded {
                    let c = self.item_cat;
                    self.read_items(c);
                }
            }
            Tab::Members => {
                if !self.members_loaded {
                    self.read_members();
                }
            }
            Tab::Weapons => {
                if !self.weapon_cats[self.weapon_cat].loaded {
                    let c = self.weapon_cat;
                    self.read_weapons(c);
                }
            }
            _ => {}
        }
    }

    // ---------------- writing ----------------
    fn write_stat_value(&self, i: usize, v: Num) -> bool {
        let Some(m) = &self.mem else { return false; };
        let row = &self.stats[i];
        match (row.kind, v) {
            (StatKind::U32, Num::U(u)) => m.write_u32(row.off, u as u32),
            (StatKind::U16, Num::U(u)) => m.write_u16(row.off, u as u16),
            (StatKind::F32, Num::F(f)) => m.write_f32(row.off, f),
            _ => false,
        }
    }

    fn apply_inline_stat(&mut self, i: usize, v: Num) {
        if self.instant {
            if self.write_stat_value(i, v) {
                self.stats[i].now = Some(v);
                self.stats[i].staged = None;
                self.stats[i].dirty = false;
                self.set_msg(tf!(self, "ui.msg.written", self.stats[i].name(self.lang)), false);
            } else {
                self.set_msg(t!(self, "ui.msg.write-failed"), true);
            }
        } else {
            self.stats[i].staged = Some(v);
            self.stats[i].dirty = true;
        }
    }

    fn apply_inline_style(&mut self, i: usize, lv: u8, ob: u8) {
        if self.instant {
            if let Some(m) = &self.mem {
                let ok = m.write_u8(self.off.style_levels + i, lv)
                    && m.write_u8(self.off.style_orbs + i, ob);
                if ok {
                    self.styles[i].level = lv;
                    self.styles[i].orbs = ob;
                    self.styles[i].level_now = lv;
                    self.styles[i].orbs_now = ob;
                    self.styles[i].staged_level = None;
                    self.styles[i].staged_orbs = None;
                    self.styles[i].dirty = false;
                    self.set_msg(tf!(self, "ui.msg.written", style_name(i, self.lang)), false);
                } else {
                    self.set_msg(t!(self, "ui.msg.write-failed"), true);
                }
            }
        } else {
            self.styles[i].staged_level = Some(lv);
            self.styles[i].staged_orbs = Some(ob);
            self.styles[i].dirty = true;
        }
    }

    fn write_item_slot(&mut self, c: usize, s: usize) -> bool {
        let (base, raw, mut id, qty) = {
            let slot = &self.item_cats[c].slots[s];
            (self.item_cats[c].base, slot.raw, slot.id, slot.qty)
        };
        let Some(m) = &self.mem else { return false; };
        // 以当前内存记录为基底，只覆盖 ID/数量；避免把旧快照里的未知字节写回去，
        // 也降低与游戏同时修改同一格时的互相覆盖。
        // 「删除」会把 raw 全清零，此时按整格清零处理，而不是保留旧未知字节。
        let wipe = raw.iter().all(|&b| b == 0) && id == 0 && qty == 0;
        let mut out = if wipe {
            raw
        } else {
            m.read(base + s * data::ITEM_STRIDE, data::ITEM_STRIDE)
                .map(|b| {
                    let mut a = [0u8; data::ITEM_STRIDE];
                    a.copy_from_slice(&b);
                    a
                })
                .unwrap_or(raw)
        };
        // 固定格写入有效数量时补上 0x10000 高位，让游戏把该物品视为已知。
        if self.item_cats[c].kind == CatKind::Inline {
            id = inline_id_with_discovery(id, qty);
        }
        out[0..4].copy_from_slice(&id.to_le_bytes());
        out[6] = (qty & 0xFF) as u8;
        out[7] = ((qty >> 8) & 0xFF) as u8;
        out[8] = ((qty >> 16) & 0xFF) as u8;
        if !m.write(base + s * data::ITEM_STRIDE, &out) {
            return false;
        }
        let slot = &mut self.item_cats[c].slots[s];
        slot.id = id;
        slot.raw = out;
        slot.orig_id = id;
        slot.orig_qty = qty;
        slot.dirty = false;
        true
    }

    /// 固定道具格的行内数量编辑。
    fn set_inline_item_qty(&mut self, c: usize, s: usize, qty: u32) {
        {
            let slot = &mut self.item_cats[c].slots[s];
            if slot.qty == qty {
                return;
            }
            slot.qty = qty;
            // 有效数量会把低 16 位索引补成 0x10000 + 索引，
            // 游戏据此把图鉴标为已知；否则仍显示「?」图标。
            let new_id = inline_id_with_discovery(slot.id, qty);
            if new_id != slot.id {
                slot.id = new_id;
                slot.raw[0..4].copy_from_slice(&new_id.to_le_bytes());
            }
            slot.dirty = qty != slot.orig_qty || slot.id != slot.orig_id;
        }
        if self.instant && !self.write_item_slot(c, s) {
            self.set_msg(
                t!(self, "ui.msg.write-failed-no-attach"),
                true,
            );
        }
    }

    // ---------------- 锁定 ----------------
    /// 行首勾选框是否勾上：Inline 只看数量，其余看 ID + 数量。
    fn slot_row_locked(&self, c: usize, s: usize) -> bool {
        let cat = &self.item_cats[c];
        let slot = &cat.slots[s];
        if cat.kind == CatKind::Inline {
            slot.lock_qty
        } else {
            slot.lock_id && slot.lock_qty
        }
    }

    /// 勾选/取消整行：勾选时把当前显示值记为目标值。
    fn set_row_lock(&mut self, c: usize, s: usize, on: bool) {
        if on && self.item_cats[c].slots[s].id == 0 {
            return;
        }
        let inline = self.item_cats[c].kind == CatKind::Inline;
        let slot = &mut self.item_cats[c].slots[s];
        if on {
            if !slot.lock_id {
                slot.lock_id_val = slot.id;
            }
            if !slot.lock_qty {
                slot.lock_qty_val = slot.qty;
            }
            slot.lock_id = !inline;
            slot.lock_qty = true;
        } else {
            slot.lock_id = false;
            slot.lock_qty = false;
        }
    }

    /// 右键单个数值：切换该字段的锁定。返回切换后是否处于锁定状态。
    fn toggle_field_lock(&mut self, c: usize, s: usize, id: bool) -> bool {
        let inline = self.item_cats[c].kind == CatKind::Inline;
        let empty = self.item_cats[c].slots[s].id == 0;
        let slot = &mut self.item_cats[c].slots[s];
        if empty && !(slot.lock_id || slot.lock_qty) {
            return false;
        }
        if id && !inline {
            let want = !slot.lock_id;
            if want {
                slot.lock_id_val = slot.id;
            }
            slot.lock_id = want;
            want
        } else {
            let want = !slot.lock_qty;
            if want {
                slot.lock_qty_val = slot.qty;
            }
            slot.lock_qty = want;
            want
        }
    }

    fn all_rows_locked(&self, c: usize) -> bool {
        let cat = &self.item_cats[c];
        let mut any = false;
        for (s, slot) in cat.slots.iter().enumerate() {
            let locked = self.slot_row_locked(c, s);
            let relevant = slot.id != 0 || slot.lock_id || slot.lock_qty;
            if !relevant {
                continue;
            }
            any = true;
            if !locked {
                return false;
            }
        }
        any
    }

    fn any_row_locked(&self, c: usize) -> bool {
        let cat = &self.item_cats[c];
        cat.slots.iter().any(|s| s.lock_id || s.lock_qty)
    }

    /// 列头勾选框：锁定本子项所有「有数据」的行；解除时清空全部锁定。
    fn set_all_row_locks(&mut self, c: usize, on: bool) {
        let inline = self.item_cats[c].kind == CatKind::Inline;
        for slot in &mut self.item_cats[c].slots {
            if on {
                if slot.id == 0 {
                    continue; // 空行不锁定
                }
                if !slot.lock_id {
                    slot.lock_id_val = slot.id;
                }
                if !slot.lock_qty {
                    slot.lock_qty_val = slot.qty;
                }
                slot.lock_id = !inline;
                slot.lock_qty = true;
            } else {
                slot.lock_id = false;
                slot.lock_qty = false;
            }
        }
    }

    // ---------------- 基础数值 / 修行 / 队士 / 装备 锁定 ----------------
    fn set_stat_lock(&mut self, i: usize, on: bool) {
        let row = &mut self.stats[i];
        if on {
            if let Some(v) = row.shown() {
                row.lock_val = v;
            }
        }
        row.lock = on;
    }

    fn stats_all_locked(&self) -> bool {
        self.stats.iter().all(|r| r.lock)
    }

    fn stats_any_locked(&self) -> bool {
        self.stats.iter().any(|r| r.lock)
    }

    fn set_all_stat_locks(&mut self, on: bool) {
        for i in 0..self.stats.len() {
            self.set_stat_lock(i, on);
        }
    }

    fn set_style_field_lock(&mut self, i: usize, level: bool, on: bool) -> bool {
        let st = &mut self.styles[i];
        if level {
            if on {
                st.lock_level_val = st.shown_level();
            }
            st.lock_level = on;
            st.lock_level
        } else {
            if on {
                st.lock_orbs_val = st.shown_orbs();
            }
            st.lock_orbs = on;
            st.lock_orbs
        }
    }

    fn set_style_row_lock(&mut self, i: usize, on: bool) {
        let st = &mut self.styles[i];
        if on {
            st.lock_level_val = st.shown_level();
            st.lock_orbs_val = st.shown_orbs();
        }
        st.lock_level = on;
        st.lock_orbs = on;
    }

    fn style_row_locked(&self, i: usize) -> bool {
        self.styles[i].lock_level && self.styles[i].lock_orbs
    }

    fn styles_all_locked(&self) -> bool {
        self.styles.iter().all(|s| s.lock_level && s.lock_orbs)
    }

    fn styles_any_locked(&self) -> bool {
        self.styles.iter().any(|s| s.lock_level || s.lock_orbs)
    }

    fn set_all_style_locks(&mut self, on: bool) {
        for i in 0..5 {
            self.set_style_row_lock(i, on);
        }
    }

    fn member_nonempty(&self, i: usize) -> bool {
        self.members[i].char_id != 0
    }

    fn set_member_field_lock(&mut self, i: usize, k: usize, on: bool) -> bool {
        if on && !self.member_nonempty(i) {
            return false;
        }
        let m = &mut self.members[i];
        if on {
            m.lock_vals[k] = m.current()[k];
            m.lock_mask |= 1 << k;
        } else {
            m.lock_mask &= !(1 << k);
        }
        m.lock_mask & (1 << k) != 0
    }

    fn set_member_row_lock(&mut self, i: usize, on: bool) {
        if on && !self.member_nonempty(i) {
            return;
        }
        let m = &mut self.members[i];
        if on {
            m.lock_vals = m.current();
            m.lock_mask = 0x7F;
        } else {
            m.lock_mask = 0;
        }
    }

    fn set_all_member_locks(&mut self, on: bool) {
        for i in 0..self.members.len() {
            if on {
                if self.member_nonempty(i) {
                    self.set_member_row_lock(i, true);
                }
            } else {
                self.members[i].lock_mask = 0;
            }
        }
    }

    fn members_all_locked(&self) -> bool {
        let mut any = false;
        for i in 0..self.members.len() {
            let m = &self.members[i];
            if m.char_id == 0 && m.lock_mask == 0 {
                continue;
            }
            any = true;
            if m.lock_mask != 0x7F {
                return false;
            }
        }
        any
    }

    fn members_any_locked(&self) -> bool {
        self.members.iter().any(|m| m.lock_mask != 0)
    }

    fn weapon_nonempty(&self, c: usize, s: usize) -> bool {
        self.weapon_cats[c].slots[s].nonempty()
    }

    fn set_weapon_field_lock(&mut self, c: usize, s: usize, k: usize, on: bool) -> bool {
        if on && !self.weapon_nonempty(c, s) {
            return false;
        }
        let slot = &mut self.weapon_cats[c].slots[s];
        if on {
            slot.lock_vals = slot.raw;
        }
        match k {
            0 => slot.lock_id = on,
            1 => slot.lock_level = on,
            2 => slot.lock_seals = on,
            _ => slot.lock_all = on,
        }
        match k {
            0 => slot.lock_id,
            1 => slot.lock_level,
            2 => slot.lock_seals,
            _ => slot.lock_all,
        }
    }

    fn set_weapon_row_lock(&mut self, c: usize, s: usize, on: bool) {
        if on && !self.weapon_nonempty(c, s) {
            return;
        }
        let slot = &mut self.weapon_cats[c].slots[s];
        if on {
            slot.lock_vals = slot.raw;
            slot.lock_all = true;
        } else {
            slot.lock_all = false;
            slot.lock_id = false;
            slot.lock_level = false;
            slot.lock_seals = false;
        }
    }

    fn set_all_weapon_locks(&mut self, c: usize, on: bool) {
        for s in 0..self.weapon_cats[c].slots.len() {
            if on {
                if self.weapon_nonempty(c, s) {
                    self.set_weapon_row_lock(c, s, true);
                }
            } else {
                let slot = &mut self.weapon_cats[c].slots[s];
                slot.lock_all = false;
                slot.lock_id = false;
                slot.lock_level = false;
                slot.lock_seals = false;
            }
        }
    }

    fn weapons_all_locked(&self, c: usize) -> bool {
        let mut any = false;
        for s in 0..self.weapon_cats[c].slots.len() {
            let slot = &self.weapon_cats[c].slots[s];
            if !slot.nonempty() && !slot.any_lock() {
                continue;
            }
            any = true;
            if !slot.lock_all {
                return false;
            }
        }
        any
    }

    fn weapons_any_locked(&self, c: usize) -> bool {
        self.weapon_cats[c].slots.iter().any(|s| s.any_lock())
    }

    fn clear_all_locks(&mut self) {
        for cat in &mut self.item_cats {
            for slot in &mut cat.slots {
                slot.lock_id = false;
                slot.lock_qty = false;
            }
        }
        for row in &mut self.stats {
            row.lock = false;
        }
        for st in &mut self.styles {
            st.lock_level = false;
            st.lock_orbs = false;
        }
        for m in &mut self.members {
            m.lock_mask = 0;
        }
        for cat in &mut self.weapon_cats {
            for slot in &mut cat.slots {
                slot.lock_all = false;
                slot.lock_id = false;
                slot.lock_level = false;
                slot.lock_seals = false;
            }
        }
        // 打开的编辑窗口里保存的是旧锁定快照，直接关闭，避免仍然显示为只读。
        self.edit = None;
    }

    fn any_lock_active(&self) -> bool {
        self.stats_any_locked()
            || self.styles_any_locked()
            || self.members_any_locked()
            || self
                .item_cats
                .iter()
                .any(|cat| cat.slots.iter().any(|s| s.lock_id || s.lock_qty))
            || self.weapon_cats.iter().any(|cat| cat.slots.iter().any(|s| s.any_lock()))
    }

    /// 被动锁定：不持续强制写入。约每 1000ms 读取一次，只有发现游戏改写时才写回。
    fn reapply_locks(&mut self) {
        if self.mem.is_none() {
            return;
        }
        self.reapply_item_locks();
        self.reapply_stat_locks();
        self.reapply_style_locks();
        self.reapply_member_locks();
        self.reapply_weapon_locks();
    }

    fn reapply_stat_locks(&self) {
        let Some(m) = &self.mem else { return; };
        for (i, row) in self.stats.iter().enumerate() {
            if !row.lock {
                continue;
            }
            let same = match (row.kind, row.lock_val) {
                (StatKind::U32, Num::U(u)) => {
                    m.u32(row.off).map_or(true, |v| v as u64 == u)
                }
                (StatKind::U16, Num::U(u)) => {
                    m.u16(row.off).map_or(true, |v| v as u64 == u)
                }
                (StatKind::F32, Num::F(f)) => {
                    m.f32(row.off).map_or(true, |v| v.to_bits() == f.to_bits())
                }
                _ => true,
            };
            if !same {
                self.write_stat_value(i, row.lock_val);
            }
        }
    }

    fn reapply_style_locks(&self) {
        let Some(m) = &self.mem else { return; };
        if let Some(a) = m.read(self.off.style_levels, 5) {
            for i in 0..5 {
                let st = &self.styles[i];
                if st.lock_level && a[i] != st.lock_level_val {
                    m.write_u8(self.off.style_levels + i, st.lock_level_val);
                }
            }
        }
        if let Some(a) = m.read(self.off.style_orbs, 5) {
            for i in 0..5 {
                let st = &self.styles[i];
                if st.lock_orbs && a[i] != st.lock_orbs_val {
                    m.write_u8(self.off.style_orbs + i, st.lock_orbs_val);
                }
            }
        }
    }

    fn reapply_member_locks(&self) {
        if !self.members_loaded {
            return;
        }
        let Some(m) = &self.mem else { return; };
        let total = data::MEMBER_COUNT * data::MEMBER_STRIDE;
        let Some(buf) = m.read(self.off.member_base, total) else { return; };
        if buf.iter().all(|&b| b == 0) {
            return;
        }
        let offs = [
            data::MEMBER_CHAR_ID,
            data::MEMBER_LEVEL,
            data::MEMBER_EXP,
            data::MEMBER_CD,
            data::MEMBER_REBORN,
            data::MEMBER_CREW_SKILL,
            data::MEMBER_CORPORAL_SKILL,
        ];
        for i in 0..self.members.len().min(data::MEMBER_COUNT) {
            let slot = &self.members[i];
            if slot.lock_mask == 0 {
                continue;
            }
            let o = i * data::MEMBER_STRIDE;
            for k in 0..7 {
                if slot.lock_mask & (1 << k) == 0 {
                    continue;
                }
                let p = o + offs[k];
                let cur = u32::from_le_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]);
                if cur != slot.lock_vals[k] {
                    m.write_u32(self.off.member_base + p, slot.lock_vals[k]);
                }
            }
        }
    }

    fn reapply_weapon_locks(&mut self) {
        if self.mem.is_none() {
            return;
        }
        let mut writes: Vec<(usize, usize, [u8; data::WEAPON_STRIDE])> = Vec::new();
        if let Some(m) = &self.mem {
            for c in 0..self.weapon_cats.len() {
                let cat = &self.weapon_cats[c];
                if !cat.loaded {
                    continue;
                }
                let Some(buf) = m.read(cat.base, data::WEAPON_SLOTS * data::WEAPON_STRIDE) else {
                    continue;
                };
                if buf.iter().all(|&b| b == 0) {
                    continue;
                }
                for s in 0..cat.slots.len().min(data::WEAPON_SLOTS) {
                    let slot = &cat.slots[s];
                    if !slot.any_lock() {
                        continue;
                    }
                    let o = s * data::WEAPON_STRIDE;
                    let mut cur = [0u8; data::WEAPON_STRIDE];
                    cur.copy_from_slice(&buf[o..o + data::WEAPON_STRIDE]);
                    let mut out = cur;
                    apply_weapon_lock_values(&mut out, slot);
                    if out != cur {
                        writes.push((c, s, out));
                    }
                }
            }
        }
        for (c, s, out) in writes {
            if let Some(m) = &self.mem {
                if m.write(
                    self.weapon_cats[c].base + s * data::WEAPON_STRIDE,
                    &out,
                ) {
                    self.weapon_cats[c].slots[s].raw = out;
                }
            }
        }
    }

    fn reapply_item_locks(&mut self) {
        if self.mem.is_none() {
            return;
        }
        let any = self
            .item_cats
            .iter()
            .any(|cat| cat.slots.iter().any(|s| s.lock_id || s.lock_qty));
        if !any {
            return;
        }
        let mut writes: Vec<(usize, usize, [u8; data::ITEM_STRIDE])> = Vec::new();
        if let Some(m) = &self.mem {
            for c in 0..self.item_cats.len() {
                let cat = &self.item_cats[c];
                if !cat.loaded {
                    continue;
                }
                let count = cat.count.min(cat.slots.len());
                if count == 0 {
                    continue;
                }
                let Some(buf) = m.read(cat.base, count * data::ITEM_STRIDE) else {
                    continue;
                };
                // 读档/载入界面可能把数组暂时清零；此时不要用锁定值去覆盖未初始化内存。
                if buf.iter().all(|&b| b == 0) {
                    continue;
                }
                for s in 0..count {
                    let slot = &cat.slots[s];
                    if !slot.lock_id && !slot.lock_qty {
                        continue;
                    }
                    let o = s * data::ITEM_STRIDE;
                    let mut cur = [0u8; data::ITEM_STRIDE];
                    cur.copy_from_slice(&buf[o..o + data::ITEM_STRIDE]);
                    let cur_id = u32::from_le_bytes([cur[0], cur[1], cur[2], cur[3]]);
                    let cur_qty = (cur[6] as u32) | ((cur[7] as u32) << 8) | ((cur[8] as u32) << 16);
                    let want_id = if slot.lock_id { slot.lock_id_val } else { cur_id };
                    let want_qty = if slot.lock_qty { slot.lock_qty_val } else { cur_qty };
                    if want_id == cur_id && want_qty == cur_qty {
                        continue;
                    }
                    let mut out = cur;
                    out[0..4].copy_from_slice(&want_id.to_le_bytes());
                    out[6] = (want_qty & 0xFF) as u8;
                    out[7] = ((want_qty >> 8) & 0xFF) as u8;
                    out[8] = ((want_qty >> 16) & 0xFF) as u8;
                    writes.push((c, s, out));
                }
            }
        }
        for (c, s, out) in writes {
            if let Some(m) = &self.mem {
                if m.write(self.item_cats[c].base + s * data::ITEM_STRIDE, &out) {
                    self.item_cats[c].slots[s].raw = out;
                }
            }
        }
    }

    fn write_member_slot(&mut self, i: usize) -> bool {
        let (base, cur, orig) = {
            let s = &self.members[i];
            (self.off.member_base + i * data::MEMBER_STRIDE, s.current(), s.orig)
        };
        let offs = [
            data::MEMBER_CHAR_ID,
            data::MEMBER_LEVEL,
            data::MEMBER_EXP,
            data::MEMBER_CD,
            data::MEMBER_REBORN,
            data::MEMBER_CREW_SKILL,
            data::MEMBER_CORPORAL_SKILL,
        ];
        let Some(m) = &self.mem else { return false; };
        let mut ok = true;
        for k in 0..7 {
            if cur[k] != orig[k] {
                if m.write_u32(base + offs[k], cur[k]) {
                    // update orig later
                } else {
                    ok = false;
                }
            }
        }
        if ok {
            self.members[i].orig = cur;
            self.members[i].dirty = false;
        }
        ok
    }

    fn write_weapon_slot(&mut self, c: usize, s: usize) -> bool {
        let (base, raw) = (self.weapon_cats[c].base, self.weapon_cats[c].slots[s].raw);
        let Some(m) = &self.mem else { return false; };
        if !m.write(base + s * data::WEAPON_STRIDE, &raw) {
            return false;
        }
        let slot = &mut self.weapon_cats[c].slots[s];
        slot.orig = raw;
        slot.dirty = false;
        true
    }

    fn dirty_stats(&self) -> usize {
        self.stats.iter().filter(|r| r.dirty).count()
    }

    fn dirty_styles(&self) -> usize {
        self.styles.iter().filter(|r| r.dirty).count()
    }

    fn write_dirty_stats(&mut self) {
        let mut n = 0;
        for i in 0..self.stats.len() {
            if !self.stats[i].dirty {
                continue;
            }
            let v = self.stats[i].staged;
            if let Some(v) = v {
                if self.write_stat_value(i, v) {
                    self.stats[i].now = Some(v);
                    self.stats[i].staged = None;
                    self.stats[i].dirty = false;
                    n += 1;
                }
            }
        }
        self.set_msg(tf!(self, "ui.msg.saved-changes", n), false);
    }

    fn write_dirty_styles(&mut self) {
        let mut n = 0;
        for i in 0..5 {
            let st = self.styles[i];
            if let Some(v) = st.staged_level {
                if let Some(m) = &self.mem {
                    if m.write_u8(self.off.style_levels + i, v) {
                        self.styles[i].level = v;
                        self.styles[i].level_now = v;
                        self.styles[i].staged_level = None;
                        n += 1;
                    }
                }
            }
            if let Some(v) = st.staged_orbs {
                if let Some(m) = &self.mem {
                    if m.write_u8(self.off.style_orbs + i, v) {
                        self.styles[i].orbs = v;
                        self.styles[i].orbs_now = v;
                        self.styles[i].staged_orbs = None;
                        n += 1;
                    }
                }
            }
            if self.styles[i].staged_level.is_none() && self.styles[i].staged_orbs.is_none() {
                self.styles[i].dirty = false;
            }
        }
        self.set_msg(tf!(self, "ui.msg.saved-changes", n), false);
    }

    fn dirty_items(&self) -> usize {
        self.item_cats[self.item_cat]
            .slots
            .iter()
            .filter(|s| s.dirty)
            .count()
    }

    fn write_dirty_items(&mut self) {
        let c = self.item_cat;
        let mut n = 0;
        for s in 0..self.item_cats[c].slots.len() {
            if self.item_cats[c].slots[s].dirty && self.write_item_slot(c, s) {
                n += 1;
            }
        }
        self.set_msg(tf!(self, "ui.item.wrote-item-slot-changes", n), false);
        if n > 0 {
            let c = self.item_cat;
            self.read_items(c);
        }
    }

    fn dirty_members(&self) -> usize {
        self.members.iter().filter(|s| s.dirty).count()
    }

    fn write_dirty_members(&mut self) {
        let mut n = 0;
        for i in 0..self.members.len() {
            if self.members[i].dirty && self.write_member_slot(i) {
                n += 1;
            }
        }
        self.set_msg(tf!(self, "ui.msg.wrote-crew-changes", n), false);
        if n > 0 {
            self.read_members();
        }
    }

    fn dirty_weapons(&self) -> usize {
        self.weapon_cats[self.weapon_cat]
            .slots
            .iter()
            .filter(|s| s.dirty)
            .count()
    }

    fn write_dirty_weapons(&mut self) {
        let c = self.weapon_cat;
        let mut n = 0;
        for s in 0..self.weapon_cats[c].slots.len() {
            if self.weapon_cats[c].slots[s].dirty && self.write_weapon_slot(c, s) {
                n += 1;
            }
        }
        let name = self.weapon_cat_name(c);
        self.set_msg(tf!(self, "ui.msg.wrote-slot-changes", name, n), false);
        if n > 0 {
            let c = self.weapon_cat;
            self.read_weapons(c);
        }
    }

    // ---------------- edit dialog ----------------
    fn open_edit(&mut self, target: EditTarget) {
        let mut ed = EditState {
            target,
            title: String::new(),
            item_id: 0,
            item_qty: 1,
            qty_editable: false,
            item_search: String::new(),
            weapon_search: String::new(),
            item_lock_id: false,
            item_lock_qty: false,
            just_opened: true,
            member_idx: 0,
            member_vals: [0; 6],
            member_lock_mask: 0,
            wid: String::new(),
            wlevel: 0,
            weapon_qty: 0,
            weapon_ammo: false,
            wskill: [0; 7],
            wseal: [0; 7],
            weapon_lock_all: false,
            weapon_lock_id: false,
            weapon_lock_level: false,
            weapon_lock_seals: false,
            weapon_orig_id: 0,
            weapon_orig_slots: 0,
            error: String::new(),
        };
        match target {
            EditTarget::Item(c, s) => {
                let slot = &self.item_cats[c].slots[s];
                ed.title = tf!(self, "ui.dlg.edit-slot", self.item_cat_name(c), s + 1);
                ed.item_id = slot.id;
                ed.item_qty = slot.qty as i64;
                ed.qty_editable = self.item_cats[c].kind == CatKind::Warehouse;
                ed.item_lock_id = slot.lock_id;
                ed.item_lock_qty = slot.lock_qty;
            }
            EditTarget::Member(i) => {
                let m = &self.members[i];
                ed.title = tf!(self, "ui.dlg.edit-crew", i + 1);
                ed.member_idx = data::MEMBERS
                    .iter()
                    .position(|d| d.id == m.char_id)
                    .unwrap_or(0);
                ed.member_vals = [
                    m.level as i64,
                    m.exp as i64,
                    m.cd as i64,
                    m.reborn as i64,
                    m.crew as i64,
                    m.corporal as i64,
                ];
                ed.member_lock_mask = m.lock_mask;
            }
            EditTarget::Weapon(c, s) => {
                let wslot = self.weapon_cats[c].slots[s];
                let raw = wslot.raw;
                ed.weapon_orig_id = (raw[0] as u32) | ((raw[1] as u32) << 8);
                ed.weapon_ammo = weapon_cat_kind(c) == 9;
                ed.weapon_qty = weapon_qty(&raw) as i64;
                ed.weapon_orig_slots = if ed.weapon_ammo {
                    0
                } else {
                    raw_used_seal_slots(&raw)
                };
                ed.weapon_lock_all = wslot.lock_all;
                ed.weapon_lock_id = wslot.lock_id;
                ed.weapon_lock_level = wslot.lock_level;
                ed.weapon_lock_seals = wslot.lock_seals;
                ed.title = tf!(self, "ui.dlg.edit-slot", self.weapon_cat_name(c), s + 1);
                let mut id = String::new();
                for k in 0..6 {
                    if k > 0 {
                        id.push(' ');
                    }
                    id.push_str(&format!("{:02X}", raw[k]));
                }
                ed.wid = id;
                ed.wlevel = raw[9] as i64;
                for k in 0..7 {
                    let sid = raw[10 + k * 2] as i32;
                    ed.wskill[k] = if (sid as usize) < data::SKILLS_HANT.len() { sid } else { 0 };
                    ed.wseal[k] = raw[11 + k * 2] as i64;
                }
            }
        }
        self.edit = Some(ed);
    }

    /// 清空一格的全部属性（物品/装备写 24 字节 0；队士字段归 0）。
    fn clear_target(&mut self, target: EditTarget) {
        match target {
            EditTarget::Item(c, s) => {
                {
                    let slot = &mut self.item_cats[c].slots[s];
                    slot.raw = [0; data::ITEM_STRIDE];
                    slot.id = 0;
                    slot.qty = 0;
                    slot.dirty = true;
                }
                if self.instant && !self.write_item_slot(c, s) {
                    self.set_msg(t!(self, "ui.msg.write-failed-no-attach"), true);
                } else {
                    self.set_msg(t!(self, "ui.msg.slot-cleared"), false);
                }
            }
            EditTarget::Weapon(c, s) => {
                {
                    let slot = &mut self.weapon_cats[c].slots[s];
                    slot.raw = [0; data::WEAPON_STRIDE];
                    slot.dirty = true;
                }
                if self.instant && !self.write_weapon_slot(c, s) {
                    self.set_msg(t!(self, "ui.msg.write-failed-no-attach"), true);
                } else {
                    self.set_msg(t!(self, "ui.msg.slot-cleared"), false);
                }
            }
            EditTarget::Member(i) => {
                {
                    let m = &mut self.members[i];
                    m.char_id = 0;
                    m.level = 0;
                    m.exp = 0;
                    m.cd = 0;
                    m.reborn = 0;
                    m.crew = 0;
                    m.corporal = 0;
                    m.dirty = m.current() != m.orig;
                }
                if self.instant && !self.write_member_slot(i) {
                    self.set_msg(t!(self, "ui.msg.write-failed-no-attach"), true);
                } else {
                    self.set_msg(t!(self, "ui.msg.slot-cleared"), false);
                }
            }
        }
    }

    fn apply_edit(&mut self, ed: &mut EditState) -> bool {
        match ed.target {
            EditTarget::Item(c, s) => {
                let id = ed.item_id;
                let kind = self.item_cats[c].kind;
                // 持有物品每格固定 1 个：换道具时数量归 1；没换道具则保持原数量。
                if kind == CatKind::Warehouse
                    && id != self.item_cats[c].slots[s].id
                {
                    if let Some(other) = self.item_used_elsewhere(c, s, id) {
                        ed.error = tf!(self, "ui.msg.item-duplicate", other + 1);
                        return false;
                    }
                }
                let qty = if kind == CatKind::Held {
                    if id == 0 { 0 } else { 1 }
                } else {
                    ed.item_qty.clamp(0, 0xFF_FFFF) as u32
                };
                {
                    let slot = &mut self.item_cats[c].slots[s];
                    slot.id = id;
                    slot.qty = qty;
                    slot.dirty = id != slot.orig_id || qty != slot.orig_qty;
                }
                if self.instant {
                    if !self.write_item_slot(c, s) {
                        ed.error = t!(self, "ui.msg.write-failed-no-attach").to_owned();
                        return false;
                    }
                    self.set_msg(t!(self, "ui.item.item-slot-written"), false);
                } else {
                    self.set_msg(t!(self, "ui.item.item-slot-staged-press-save-to-write"), false);
                }
                true
            }
            EditTarget::Member(i) => {
                let mi = ed.member_idx.min(data::MEMBERS.len().saturating_sub(1));
                // 人物编号被锁定时，即使下拉隐藏，也不能改用菜单索引覆盖原值。
                let cid = if ed.member_lock_mask & 1 != 0 {
                    self.members[i].char_id
                } else {
                    data::MEMBERS[mi].id
                };
                let vals = ed.member_vals;
                {
                    let s = &mut self.members[i];
                    s.char_id = cid;
                    s.level = vals[0].max(0) as u32;
                    s.exp = vals[1].max(0) as u32;
                    s.cd = vals[2].max(0) as u32;
                    s.reborn = vals[3].max(0) as u32;
                    s.crew = vals[4].max(0) as u32;
                    s.corporal = vals[5].max(0) as u32;
                    s.dirty = s.current() != s.orig;
                }
                if self.instant {
                    if !self.write_member_slot(i) {
                        ed.error = t!(self, "ui.msg.write-failed-no-attach").to_owned();
                        return false;
                    }
                    self.set_msg(t!(self, "ui.msg.crew-data-written"), false);
                } else {
                    self.set_msg(t!(self, "ui.msg.crew-data-staged-press-save-to-write"), false);
                }
                true
            }
            EditTarget::Weapon(c, s) => {
                let hex: String = ed
                    .wid
                    .chars()
                    .filter(|ch| ch.is_ascii_hexdigit())
                    .collect();
                if hex.len() != 12 {
                    ed.error = t!(self, "ui.weapon.weapon-id-must-be-12-hex-digits-6-bytes").to_owned();
                    return false;
                }
                let mut raw = [0u8; data::WEAPON_STRIDE];
                for k in 0..6 {
                    raw[k] = u8::from_str_radix(&hex[k * 2..k * 2 + 2], 16).unwrap_or(0);
                }
                let id16 = (raw[0] as u32) | ((raw[1] as u32) << 8);
                let ammo = weapon_cat_kind(c) == 9;
                if ammo && id16 != ed.weapon_orig_id {
                    if let Some(other) = self.weapon_used_elsewhere(c, s, id16) {
                        ed.error = tf!(self, "ui.msg.item-duplicate", other + 1);
                        return false;
                    }
                }
                if ammo {
                    // 特殊弹：ID 保留，数量可为 0（0 不会让物品消失）；等级固定粗钝、无印。
                    let q = if id16 == 0 || id16 == 0xFFFF {
                        0
                    } else {
                        ed.weapon_qty.clamp(0, 0xFF_FFFF) as u32
                    };
                    raw[6] = (q & 0xFF) as u8;
                    raw[7] = ((q >> 8) & 0xFF) as u8;
                    raw[8] = ((q >> 16) & 0xFF) as u8;
                    raw[9] = 0;
                    for k in 0..7 {
                        raw[10 + k * 2] = 0;
                        raw[11 + k * 2] = 0;
                    }
                } else {
                    // 武器/装备每格只有一件：ID 为空则数量 0，否则 1。
                    let q: u32 = if id16 == 0 || id16 == 0xFFFF { 0 } else { 1 };
                    raw[6] = (q & 0xFF) as u8;
                    raw[7] = ((q >> 8) & 0xFF) as u8;
                    raw[8] = ((q >> 16) & 0xFF) as u8;
                    raw[9] = ed.wlevel.clamp(0, 4) as u8;
                    // 只写入该武器真实拥有的印槽位；其余字节在 ID 未变时原样保留，
                    // 换武器时清零，避免把旧武器的印带到新武器上。
                    let orig_raw = self.weapon_cats[c].slots[s].raw;
                    let slots =
                        editable_seal_slots(id16, ed.weapon_orig_id, ed.weapon_orig_slots) as usize;
                    for k in 0..7 {
                        if k < slots {
                            let lvl = ed.wseal[k].clamp(0, 255) as u8;
                            raw[11 + k * 2] = lvl;
                            // 等级 0 表示空槽：同时清掉技能 ID，避免残留“教育”。
                            raw[10 + k * 2] =
                                if lvl == 0 { 0 } else { ed.wskill[k].max(0) as u8 };
                        } else if id16 == ed.weapon_orig_id {
                            raw[10 + k * 2] = orig_raw[10 + k * 2];
                            raw[11 + k * 2] = orig_raw[11 + k * 2];
                        } else {
                            raw[10 + k * 2] = 0;
                            raw[11 + k * 2] = 0;
                        }
                    }
                }
                {
                    let slot = &mut self.weapon_cats[c].slots[s];
                    slot.raw = raw;
                    slot.dirty = raw != slot.orig;
                }
                if self.instant {
                    if !self.write_weapon_slot(c, s) {
                        ed.error = t!(self, "ui.msg.write-failed-no-attach").to_owned();
                        return false;
                    }
                    self.set_msg(t!(self, "ui.msg.equipment-slot-written"), false);
                } else {
                    self.set_msg(t!(self, "ui.msg.equipment-slot-staged-press-save-to-write"), false);
                }
                true
            }
        }
    }

    fn show_edit_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.edit.take() else { return; };
        let mut apply = false;
        let mut cancel = false;
        let mut delete = false;

        let ppp = ctx.pixels_per_point();
        let dsize = egui::vec2((960.0 / ppp).max(320.0), (600.0 / ppp).max(260.0));
        let content_w = (dsize.x - 24.0).max(150.0);
        let list_h = (dsize.y - 180.0).max(160.0);
        let list_w = (dsize.x - 32.0).max(120.0);

        // 以修改器窗口中心为基准居中显示。
        let center = ctx.viewport_rect().center();
        let pos = egui::pos2(center.x - dsize.x * 0.5, center.y - dsize.y * 0.5);
        let win_rect = egui::Rect::from_min_size(pos, dsize);

        egui::Window::new(&ed.title)
            .collapsible(false)
            .resizable(false)
            .fixed_size(dsize)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.spacing_mut().interact_size.y = 18.0;
                // 强制内容高度，避免 egui 窗口按内容自动缩到约 520。
                ui.set_min_height((dsize.y - 48.0).max(80.0));
                ui.label(
                    RichText::new(if self.instant {
                        t!(self, "ui.msg.instant-on")
                    } else {
                        t!(self, "ui.msg.instant-off")
                    })
                    .size(12.5)
                    .color(if self.instant { Color32::from_rgb(40, 130, 60) } else { Color32::from_rgb(150, 100, 20) }),
                );
                ui.separator();

                match ed.target {
                    EditTarget::Item(c, s) => {
                        let lock_id = ed.item_lock_id;
                        let lock_qty = ed.item_lock_qty;
                        if lock_id {
                            ui.label(
                                RichText::new(t!(self, "ui.lock.item-id"))
                                .color(Color32::from_rgb(150, 100, 20)),
                            );
                        } else {
                            ui.horizontal(|ui| {
                                ui.label(t!(self, "ui.item.search-item"));
                                ui.add(
                                    egui::TextEdit::singleline(&mut ed.item_search)
                                        .desired_width((list_w - 78.0).max(60.0)),
                                );
                            });
                            let filter = ed.item_search.to_lowercase();
                            let unique = self.item_cats[c].kind == CatKind::Warehouse;
                            // 只列出「持有物品」允许放入的普通道具（CT 的 247 项清单），
                            // 避免把武器/装备/材料等塞进随身格导致游戏出错。
                            let mut shown: Vec<(u32, String, bool)> = Vec::new();
                            for def in data::ITEMS.iter().filter(|d| is_carryable_item(d.id)) {
                                let name = self.item_name(def.id);
                                let mut disp = format!("0x{:05X}  {}", def.id, name);
                                let used = unique
                                    && self.item_used_elsewhere(c, s, def.id).is_some();
                                if used {
                                    disp.push_str("  ");
                                    disp.push_str(t!(self, "ui.msg.exists"));
                                }
                                if !filter.is_empty() && !disp.to_lowercase().contains(&filter) {
                                    continue;
                                }
                                shown.push((def.id, name, used));
                            }
                            // 固定宽度的滚动区：滚动条不再随物品名称长度左右移动，长名称自动换行。
                            egui::ScrollArea::vertical()
                                .id_salt("item_list")
                                .auto_shrink([false, false])
                                .max_height(list_h)
                                .show(ui, |ui| {
                                    let w = ui.available_width().max(60.0);
                                    if ui
                                        .add(
                                            egui::Button::selectable(
                                                ed.item_id == 0,
                                                t!(self, "ui.msg.empty"),
                                            )
                                            .min_size(egui::vec2(w, 0.0)),
                                        )
                                        .clicked()
                                    {
                                        ed.item_id = 0;
                                    }
                                    for (id, name, used) in &shown {
                                        let mut text = format!("0x{:05X}  {}", id, name);
                                        if *used {
                                            text.push_str("  ");
                                            text.push_str(t!(self, "ui.msg.exists"));
                                        }
                                        let resp = ui.add_enabled(
                                            !*used,
                                            egui::Button::selectable(ed.item_id == *id, text)
                                                .wrap()
                                                .min_size(egui::vec2(w, 0.0)),
                                        );
                                        if resp.clicked() {
                                            ed.item_id = *id;
                                        }
                                    }
                                });
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.label(t!(self, "ui.msg.selected"));
                            let shown_id = if lock_id {
                                // 锁定后不再显示可能已被游戏改动的临时值，始终显示锁定目标。
                                match ed.target {
                                    EditTarget::Item(c, s) => self.item_cats[c].slots[s].lock_id_val,
                                    _ => ed.item_id,
                                }
                            } else {
                                ed.item_id
                            };
                            ui.label(self.item_name(shown_id));
                        });
                        if ed.qty_editable {
                            ui.horizontal(|ui| {
                                ui.label(t!(self, "ui.field.qty"));
                                ui.add_enabled_ui(!lock_qty, |ui| {
                                    underline_drag(
                                        ui,
                                        egui::DragValue::new(&mut ed.item_qty)
                                            .range(0..=16_777_215_i64),
                                    );
                                });
                                if lock_qty {
                                    ui.label(
                                        RichText::new(t!(self, "ui.lock.locked"))
                                            .color(Color32::from_rgb(150, 100, 20)),
                                    );
                                }
                            });
                        }
                    }
                    EditTarget::Member(_) => {
                        let lock_char = ed.member_lock_mask & 1 != 0;
                        if lock_char {
                            ui.label(
                                RichText::new(t!(self, "ui.lock.character"))
                                .color(Color32::from_rgb(150, 100, 20)),
                            );
                        } else {
                            egui::ComboBox::from_id_salt("member_pick")
                                .width((content_w - 10.0).max(150.0))
                                .selected_text(format!(
                                    "[{}] {}",
                                    self.member_category(data::MEMBERS[ed.member_idx].category(self.lang.hans())),
                                    self.member_name(data::MEMBERS[ed.member_idx].id)
                                ))
                                .show_ui(ui, |ui| {
                                    for (i, m) in data::MEMBERS.iter().enumerate() {
                                        ui.selectable_value(
                                            &mut ed.member_idx,
                                            i,
                                            format!("[{}] {}", self.member_category(m.category(self.lang.hans())), self.member_name(m.id)),
                                        );
                                    }
                                });
                        }
                        let labels = [t!(self, "ui.col.level"), t!(self, "ui.col.exp"), t!(self, "ui.col.skill-gauge"), t!(self, "ui.msg.reborn-0-1"), t!(self, "ui.msg.crew-skill-lv"), t!(self, "ui.msg.corporal-skill-lv")];
                        // 把 6 个字段按可用高度均分，铺满窗口，而不是挤在左上角。
                        let used = ui.min_rect().height();
                        let area = (dsize.y - 48.0 - used - 54.0).max(210.0);
                        let row_h = (area / 6.0).clamp(34.0, 82.0);
                        let stripe = Color32::from_rgb(248, 249, 251);
                        let line = egui::Stroke::new(1.0, Color32::from_gray(228));
                        for k in 0..6 {
                            let locked = ed.member_lock_mask & (1 << (k + 1)) != 0;
                            let range = if k == 2 {
                                0..=100_i64
                            } else {
                                0..=4_294_967_295_i64
                            };
                            let row_rect = egui::Rect::from_min_size(
                                ui.cursor().min,
                                egui::vec2(content_w, row_h),
                            );
                            if k % 2 == 1 {
                                ui.painter().rect_filled(row_rect, 0.0, stripe);
                            }
                            let resp = ui.allocate_ui_with_layout(
                                egui::vec2(content_w, row_h),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.set_min_width(content_w);
                                    ui.add_space(12.0);
                                    ui.label(RichText::new(labels[k]).size(15.0));
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.add_space(8.0);
                                            if locked {
                                                ui.label(
                                                    RichText::new(t!(self, "ui.lock.locked"))
                                                    .color(Color32::from_rgb(150, 100, 20)),
                                                );
                                            }
                                            ui.add_enabled_ui(!locked, |ui| {
                                                underline_drag(
                                                    ui,
                                                    egui::DragValue::new(&mut ed.member_vals[k])
                                                        .speed(1.0)
                                                        .range(range),
                                                );
                                            });
                                        },
                                    );
                                },
                            );
                            ui.painter().hline(
                                resp.response.rect.x_range(),
                                resp.response.rect.bottom() - 0.5,
                                line,
                            );
                        }
                    }
                    EditTarget::Weapon(c, s) => {
                        let hex: String = ed
                            .wid
                            .chars()
                            .filter(|c| c.is_ascii_hexdigit())
                            .collect();
                        // 内存里是低字节在前：raw[0] | raw[1] << 8，不能按大端解析 "5201"。
                        let id16 = if hex.len() >= 4 {
                            let lo = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as u32;
                            let hi = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as u32;
                            lo | (hi << 8)
                        } else {
                            0
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.label(t!(self, "ui.field.name"));
                            ui.label(self.weapon_name(id16));
                        });
                        let lock_id = ed.weapon_lock_all || ed.weapon_lock_id;
                        let lock_lv = ed.weapon_lock_all || ed.weapon_lock_level;
                        let lock_seals = ed.weapon_lock_all || ed.weapon_lock_seals;
                        let ammo = weapon_cat_kind(c) == 9;
                        if !lock_id {
                            ui.horizontal(|ui| {
                                ui.label(t!(self, "ui.weapon.search-weapon"));
                                ui.add(
                                    egui::TextEdit::singleline(&mut ed.weapon_search)
                                        .desired_width((content_w - 100.0).max(80.0)),
                                );
                            });
                            let filter = ed.weapon_search.to_lowercase();
                            let choices = self.weapon_choices(c);
                            let pick_h = (list_h * 0.25).clamp(88.0, 120.0);
                            egui::ScrollArea::vertical()
                                .id_salt("weapon_list")
                                .auto_shrink([false, false])
                                .max_height(pick_h)
                                .show(ui, |ui| {
                                    let w = ui.available_width().max(120.0);
                                    let mut shown = 0;
                                    for (wid, detected) in choices {
                                        let name = self.weapon_name(wid as u32);
                                        let slot_txt = if ammo {
                                            t!(self, "ui.msg.none").to_owned()
                                        } else {
                                            match known_seal_slots(wid as u32) {
                                                Some(n) => tf!(self, "ui.weapon.seals", n),
                                                None => "?".to_owned(),
                                            }
                                        };
                                        let tag = if detected {
                                            t!(self, "ui.msg.detected")
                                        } else {
                                            ""
                                        };
                                        let used = ammo
                                            && self.weapon_used_elsewhere(
                                                c,
                                                s,
                                                wid as u32,
                                            )
                                            .is_some();
                                        let mut text = format!(
                                            "0x{:04X}  {}  {}  {}",
                                            wid, name, slot_txt, tag
                                        );
                                        if used {
                                            text.push_str("  ");
                                            text.push_str(t!(self, "ui.msg.exists"));
                                        }
                                        if !filter.is_empty()
                                            && !text.to_lowercase().contains(&filter)
                                        {
                                            continue;
                                        }
                                        shown += 1;
                                        let resp = ui.add_enabled(
                                            !used,
                                            egui::Button::selectable(
                                                id16 == wid as u32,
                                                text,
                                            )
                                            .wrap()
                                            .min_size(egui::vec2(w, 0.0)),
                                        );
                                        if resp.clicked() {
                                            ed.wid = format!(
                                                "{:02X} {:02X} 00 00 00 00",
                                                (wid & 0xFF) as u8,
                                                (wid >> 8) as u8
                                            );
                                        }
                                    }
                                    if shown == 0 {
                                        ui.label(t!(self, "ui.msg.no-match"));
                                    }
                                });
                        }
                        let slots = if ammo {
                            0
                        } else {
                            editable_seal_slots(
                                id16,
                                ed.weapon_orig_id,
                                ed.weapon_orig_slots,
                            )
                        };
                        if ammo {
                            ui.label(
                                RichText::new(t!(self, "ui.msg.ammo-hint"))
                                    .color(Color32::from_rgb(150, 100, 20)),
                            );
                        } else {
                            ui.label(tf!(self, "ui.weapon.seal-slots-7", slots));
                            if known_seal_slots(id16).is_none() && slots > 0 {
                                ui.label(
                                    RichText::new(tf!(self, "ui.weapon.unknown-used", slots))
                                        .color(Color32::from_rgb(150, 100, 20)),
                                );
                            }
                            if slots == 0 && id16 != 0 {
                                ui.label(
                                    RichText::new(t!(self, "ui.weapon.no-slots"))
                                        .color(Color32::from_rgb(150, 100, 20)),
                                );
                            }
                        }
                        ui.label(t!(self, "ui.weapon.weapon-id-12-hex-digits"));
                        if lock_id {
                            ui.label(
                                RichText::new(t!(self, "ui.lock.weapon-id"))
                                .color(Color32::from_rgb(150, 100, 20)),
                            );
                            ui.label(RichText::new(&ed.wid).monospace());
                        } else {
                            ui.add(
                                egui::TextEdit::singleline(&mut ed.wid).desired_width(content_w),
                            );
                        }
                        if ammo {
                            ui.horizontal(|ui| {
                                ui.label(t!(self, "ui.col.qty"));
                                ui.add_enabled_ui(!ed.weapon_lock_all, |ui| {
                                    underline_drag(
                                        ui,
                                        egui::DragValue::new(&mut ed.weapon_qty)
                                            .speed(1.0)
                                            .range(0..=0xFF_FFFF_i64),
                                    );
                                });
                            });
                        } else {
                            ui.horizontal(|ui| {
                                ui.label(t!(self, "ui.col.level"));
                                ui.add_enabled_ui(!lock_lv, |ui| {
                                    egui::ComboBox::from_id_salt("wquality")
                                        .width(80.0)
                                        .selected_text(
                                            self.quality_name(ed.wlevel.clamp(0, 4) as u8),
                                        )
                                        .show_ui(ui, |ui| {
                                            for v in 0..=4i64 {
                                                ui.selectable_value(
                                                    &mut ed.wlevel,
                                                    v,
                                                    self.quality_name(v as u8),
                                                );
                                            }
                                        });
                                });
                                if lock_lv {
                                    ui.label(
                                        RichText::new(t!(self, "ui.lock.locked"))
                                            .color(Color32::from_rgb(150, 100, 20)),
                                    );
                                }
                            });
                            for k in 0..slots as usize {
                                ui.horizontal(|ui| {
                                    ui.label(tf!(self, "ui.msg.skill", k + 1));
                                    let sid = ed.wskill[k]
                                        .clamp(0, data::SKILLS_HANT.len() as i32 - 1)
                                        as usize;
                                    ui.add_enabled_ui(!lock_seals, |ui| {
                                        egui::ComboBox::from_id_salt(("wskill", k))
                                            .width((content_w - 150.0).max(70.0))
                                            .selected_text(format!(
                                                "0x{:02X}  {}",
                                                sid,
                                                self.skill_name(sid)
                                            ))
                                            .show_ui(ui, |ui| {
                                                for (i, _s) in
                                                    data::SKILLS_HANT.iter().enumerate()
                                                {
                                                    ui.selectable_value(
                                                        &mut ed.wskill[k],
                                                        i as i32,
                                                        format!(
                                                            "0x{:02X}  {}",
                                                            i,
                                                            self.skill_name(i)
                                                        ),
                                                    );
                                                }
                                            });
                                        egui::ComboBox::from_id_salt(("wseal", k))
                                            .width(78.0)
                                            .selected_text(
                                                self.seal_rank_text(ed.wseal[k] as u8),
                                            )
                                            .show_ui(ui, |ui| {
                                                for v in [0i64, 1, 2, 3, 0x0B] {
                                                    ui.selectable_value(
                                                        &mut ed.wseal[k],
                                                        v,
                                                        self.seal_rank_text(v as u8),
                                                    );
                                                }
                                            });
                                    });
                                });
                            }
                            if lock_seals {
                                ui.label(
                                    RichText::new(t!(self, "ui.lock.seals-are-locked"))
                                        .color(Color32::from_rgb(150, 100, 20)),
                                );
                            }
                        }
                    }
                }

                if !ed.error.is_empty() {
                    ui.colored_label(Color32::from_rgb(200, 40, 40), &ed.error);
                }
                // 底部三个等宽大按钮，像底部导航键一样铺满整行。
                let used = ui.min_rect().height();
                let body_h = dsize.y - 48.0;
                ui.add_space((body_h - used - 60.0).max(0.0));
                ui.separator();
                let bw = ((content_w - 16.0) / 3.0).max(60.0);
                let bh = 44.0;
                let lock_del = ed.item_lock_id
                    || ed.item_lock_qty
                    || ed.member_lock_mask != 0
                    || ed.weapon_lock_all
                    || ed.weapon_lock_id
                    || ed.weapon_lock_level
                    || ed.weapon_lock_seals;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if ui
                        .add_sized(
                            egui::vec2(bw, bh),
                            egui::Button::new(
                                RichText::new(t!(self, "ui.btn.ok"))
                                    .size(16.0)
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(45, 110, 190))
                            .stroke(egui::Stroke::new(
                                1.0,
                                Color32::from_rgb(28, 78, 145),
                            )),
                        )
                        .clicked()
                    {
                        apply = true;
                    }
                    if ui
                        .add_sized(
                            egui::vec2(bw, bh),
                            egui::Button::new(
                                RichText::new(t!(self, "ui.btn.cancel"))
                                    .size(16.0)
                                    .color(Color32::from_gray(45)),
                            )
                            .fill(Color32::from_gray(238))
                            .stroke(egui::Stroke::new(
                                1.0,
                                Color32::from_gray(200),
                            )),
                        )
                        .clicked()
                    {
                        cancel = true;
                    }
                    let del = ui
                        .add_enabled_ui(!lock_del, |ui| {
                            ui.add_sized(
                                egui::vec2(bw, bh),
                                egui::Button::new(
                                    RichText::new(t!(self, "ui.btn.delete"))
                                        .size(16.0)
                                        .color(Color32::from_rgb(190, 45, 45)),
                                )
                                .fill(Color32::from_rgb(252, 238, 238))
                                .stroke(egui::Stroke::new(
                                    1.0,
                                    Color32::from_rgb(225, 170, 170),
                                )),
                            )
                        })
                        .inner;
                    if del.clicked() {
                        delete = true;
                    }
                });
            });

        // 窗口打开的同一帧不算「点击别处」，否则刚点开就会被关掉。
        let first_frame = ed.just_opened;
        ed.just_opened = false;
        let clicked_outside = !first_frame
            && ctx.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer
                        .interact_pos()
                        .map_or(false, |p| !win_rect.expand(6.0).contains(p))
            });

        if delete {
            self.clear_target(ed.target);
            self.edit = None;
            return;
        }
        if apply {
            if self.apply_edit(&mut ed) {
                self.edit = None;
            } else {
                self.edit = Some(ed);
            }
        } else if cancel || clicked_outside {
            // 取消或点击其他地方：直接丢弃，不写入任何内容。
            self.edit = None;
        } else {
            self.edit = Some(ed);
        }
    }

    // ---------------- top / tabs ----------------
    fn draw_top(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // 无边框窗口：标题文字自身带拖动 sense，点击/拖动它移动窗口。
            // 不能先 ui.label 再对同一矩形 ui.interact：标签会先拿到指针，
            // 后续 interact 收不到 drag_started，窗口就拖不动。
            let title = ui.add_sized(
                egui::vec2(220.0, 24.0),
                egui::Label::new(
                    RichText::new(t!(self, "ui.app.title"))
                        .size(17.0)
                        .strong(),
                )
                .sense(egui::Sense::click_and_drag()),
            );
            if title.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
            if title.drag_started() {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            ui.separator();
            let btn = if self.mem.is_some() { t!(self, "ui.msg.reattach") } else { t!(self, "ui.btn.attach-game") };
            if ui.button(btn).clicked() {
                self.try_attach(false);
            }
            let color = if self.status_ok {
                Color32::from_rgb(40, 130, 60)
            } else {
                Color32::from_rgb(160, 110, 30)
            };
            ui.colored_label(color, &self.status);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if title_button(ui, true) {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if title_button(ui, false) {
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
            });
        });

        if let Some((text, err)) = &self.message {
            ui.colored_label(
                if *err { Color32::from_rgb(190, 50, 50) } else { Color32::from_rgb(50, 120, 70) },
                text,
            );
        }

        ui.horizontal(|ui| {
            let tabs = [
                (Tab::Basic, t!(self, "ui.tab.stats")),
                (Tab::Styles, t!(self, "ui.tab.training")),
                (Tab::Items, t!(self, "ui.tab.items")),
                (Tab::Members, t!(self, "ui.tab.crew")),
                (Tab::Weapons, t!(self, "ui.tab.equipment")),
            ];
            for (t, name) in tabs {
                if ui.selectable_label(self.tab == t, name).clicked() {
                    self.tab = t;
                    self.refresh_current_tab();
                }
            }
            ui.separator();
            ui.label(t!(self, "ui.msg.language"));
            let mut picked = self.lang;
            egui::ComboBox::from_id_salt("ui_lang")
                .width(96.0)
                .selected_text(self.lang.label())
                .show_ui(ui, |ui| {
                    for l in Lang::all() {
                        ui.selectable_value(&mut picked, l, l.label());
                    }
                });
            if picked != self.lang {
                self.lang = picked;
                self.reload_lang_db();
                self.refresh_status();
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Title(ui_title(self.lang)));
            }
            ui.separator();
            self.instant_switch(ui);
            if self.any_lock_active() {
                ui.separator();
                // 有锁定时规律性闪烁红色，提示可以先解除全部锁定再存档/退出。
                let phase = (ui.input(|i| i.time) * 3.0).sin() * 0.5 + 0.5;
                let red = 150.0 + 90.0 * phase as f32;
                let bg = Color32::from_rgb(red as u8, 38, 38);
                let label = t!(self, "ui.btn.unlock-all");
                let resp = ui.add(
                    egui::Button::new(RichText::new(label).color(Color32::WHITE))
                        .fill(bg)
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(120, 20, 20))),
                );
                let clicked = resp.clicked();
                if resp.hovered() {
                    resp.on_hover_text(t!(self, "ui.lock.remove-all-hint"));
                }
                if clicked {
                    self.clear_all_locks();
                    self.set_msg(t!(self, "ui.lock.all-locks-removed"), false);
                }
            }
        });
        ui.separator();
    }

    fn instant_switch(&mut self, ui: &mut Ui) {
        ui.label(t!(self, "ui.msg.instant-apply"));
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(42.0, 20.0), egui::Sense::click());
        if resp.clicked() {
            self.instant = !self.instant;
        }
        let t = ui.ctx().animate_bool(resp.id, self.instant);
        let bg = if self.instant {
            Color32::from_rgb(70, 160, 90)
        } else {
            Color32::from_gray(165)
        };
        ui.painter().rect_filled(rect, 10.0, bg);
        let cx = rect.left() + 10.0 + t * (rect.width() - 20.0);
        ui.painter().circle_filled(egui::pos2(cx, rect.center().y), 7.5, Color32::WHITE);
        if resp.hovered() {
            resp.on_hover_text(if self.instant {
                t!(self, "ui.msg.instant-on-hint")
            } else {
                t!(self, "ui.msg.staged-hint")
            });
        }
    }

    fn draw_basic(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button(t!(self, "ui.btn.refresh")).clicked() {
                self.read_stats();
            }
            let n = self.dirty_stats();
            if ui
                .add_enabled(n > 0, egui::Button::new(tf!(self, "ui.btn.save", n)))
                .clicked()
            {
                self.write_dirty_stats();
            }
            ui.label(
                RichText::new(t!(self, "ui.lock.basic-hint"))
                .color(Color32::from_gray(110)),
            );
        });
        ui.separator();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let rh = row_height(ui);
            ui.spacing_mut().interact_size.y = rh - 6.0;
            let n = self.stats.len().max(1) as f32;
            let row_h = ((ui.available_height() - 26.0) / n).clamp(30.0, 72.0);
            let headers = [
                t!(self, "ui.col.lock"),
                t!(self, "ui.item.item"),
                t!(self, "ui.msg.current"),
            ];
            let widths = fill_widths_req(ui, &[2.0, 48.0, 44.0], &headers, true);
            let live = self.mem.is_some();
            let all = self.stats_all_locked();
            let any = self.stats_any_locked();
            if lock_header(
                ui,
                &widths,
                &headers,
                all,
                any && !all,
                live,
                t!(self, "ui.lock.all-values"),
            ) {
                self.set_all_stat_locks(!all);
            }
            let mut changes: Vec<(usize, Num)> = Vec::new();
            let mut toggles: Vec<usize> = Vec::new();
            let mut blocked: Option<usize> = None;
            let mut pending = self.focus_stat.take();
            for i in 0..self.stats.len() {
                let name = self.stats[i].name(self.lang).to_owned();
                let kind = self.stats[i].kind;
                let shown = self.stats[i].shown();
                let locked = self.stats[i].lock;
                let want = pending == Some(i);
                let row_rect = egui::Rect::from_min_size(
                    ui.available_rect_before_wrap().min,
                    egui::vec2(ui.available_width(), row_h),
                );
                if i % 2 == 1 {
                    ui.painter()
                        .rect_filled(row_rect, 0.0, Color32::from_rgb(249, 250, 252));
                }
                let mut clicked_row = false;
                let mut right_value = false;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if lock_toggle_cell(
                        ui,
                        widths[0],
                        row_h,
                        locked,
                        false,
                        live,
                        t!(self, "ui.lock.this-value"),
                    ) {
                        toggles.push(i);
                    }
                    let name_resp = cell_ui(ui, widths[1], row_h, &name, false, locked, true);
                    if name_resp.clicked() {
                        if locked {
                            blocked = Some(i);
                        } else {
                            clicked_row = true;
                        }
                    }
                    let cell = ui
                        .allocate_ui_with_layout(
                            egui::vec2(widths[2], row_h),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_min_width(widths[2]);
                                if locked {
                                    let text = match shown {
                                        Some(Num::U(u)) => u.to_string(),
                                        Some(Num::F(f)) => format!("{:.2}", f),
                                        None => "—".to_owned(),
                                    };
                                    paint_cell_state(ui, widths[2], row_h, &text, false, true);
                                } else {
                                    ui.add_space(((widths[2] - 80.0) * 0.5).max(0.0));
                                    match shown {
                                        Some(n) => {
                                            let mut v = match n {
                                                Num::U(u) => u as f64,
                                                Num::F(f) => f as f64,
                                            };
                                            let resp =
                                                underline_drag(ui, stat_drag(kind, &mut v));
                                            if want {
                                                resp.request_focus();
                                            }
                                            if resp.changed() {
                                                changes.push((
                                                    i,
                                                    if kind == StatKind::F32 {
                                                        Num::F(v as f32)
                                                    } else {
                                                        Num::U(v as u64)
                                                    },
                                                ));
                                            }
                                        }
                                        None => {
                                            paint_cell(ui, 60.0, row_h, "—", false);
                                        }
                                    }
                                }
                            },
                        )
                        .response;
                    if ui.input(|i| i.pointer.secondary_clicked())
                        && ui
                            .input(|i| i.pointer.interact_pos())
                            .map_or(false, |p| cell.rect.contains(p))
                    {
                        right_value = true;
                    }
                });
                grid_row(ui, row_rect, &widths);
                if clicked_row {
                    pending = Some(i);
                } else if want {
                    pending = None;
                }
                if right_value {
                    toggles.push(i);
                }
            }
            self.focus_stat = pending;
            if !toggles.is_empty() {
                for i in toggles {
                    let want = !self.stats[i].lock;
                    self.set_stat_lock(i, want);
                }
                self.set_msg(
                    t!(self, "ui.lock.lock-state-updated"),
                    false,
                );
            }
            if let Some(i) = blocked {
                self.set_msg(
                    tf!(self, "ui.lock.row-locked",
                        self.stats[i].name(self.lang)
                    ),
                    true,
                );
            }
            for (i, v) in changes {
                self.apply_inline_stat(i, v);
            }
        });
    }

    fn draw_styles(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button(t!(self, "ui.btn.refresh")).clicked() {
                self.read_styles();
            }
            let n = self.dirty_styles();
            if ui
                .add_enabled(n > 0, egui::Button::new(tf!(self, "ui.btn.save", n)))
                .clicked()
            {
                self.write_dirty_styles();
            }
            ui.label(
                RichText::new(t!(self, "ui.lock.basic-hint"))
                .color(Color32::from_gray(110)),
            );
        });
        ui.separator();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let rh = row_height(ui);
            ui.spacing_mut().interact_size.y = rh - 6.0;
            let row_h = ((ui.available_height() - 26.0) / 5.0).clamp(40.0, 96.0);
            let headers = [
                t!(self, "ui.col.lock"),
                t!(self, "ui.msg.style"),
                t!(self, "ui.col.level"),
                t!(self, "ui.msg.orbs"),
            ];
            let sw = fill_widths_req(ui, &[2.0, 30.0, 31.0, 31.0], &headers, true);
            let live = self.mem.is_some();
            let all = self.styles_all_locked();
            let any = self.styles_any_locked();
            if lock_header(
                ui,
                &sw,
                &headers,
                all,
                any && !all,
                live,
                t!(self, "ui.lock.all-values"),
            ) {
                self.set_all_style_locks(!all);
            }
            let mut style_changes: Vec<(usize, u8, u8)> = Vec::new();
            let mut row_toggles: Vec<usize> = Vec::new();
            let mut field_toggles: Vec<(usize, bool)> = Vec::new();
            let mut blocked: Option<usize> = None;
            let mut pending = self.focus_style.take();
            for i in 0..5 {
                let st = self.styles[i];
                let name = style_name(i, self.lang).to_owned();
                let mut lv = st.shown_level() as f64;
                let mut ob = st.shown_orbs() as f64;
                let mut changed = false;
                let want_lv = pending == Some((i, 0));
                let want_ob = pending == Some((i, 1));
                let row_rect = egui::Rect::from_min_size(
                    ui.available_rect_before_wrap().min,
                    egui::vec2(ui.available_width(), row_h),
                );
                if i % 2 == 1 {
                    ui.painter()
                        .rect_filled(row_rect, 0.0, Color32::from_rgb(249, 250, 252));
                }
                let mut clicked: Option<u8> = None;
                let mut toggle = false;
                let mut right: Option<u8> = None;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if lock_toggle_cell(
                        ui,
                        sw[0],
                        row_h,
                        st.lock_level && st.lock_orbs,
                        st.lock_level || st.lock_orbs,
                        live,
                        t!(self, "ui.lock.this-style"),
                    ) {
                        toggle = true;
                    }
                    let name_resp = cell_ui(ui, sw[1], row_h, &name, false, false, true);
                    if name_resp.clicked() {
                        if st.lock_level && st.lock_orbs {
                            blocked = Some(i);
                        } else {
                            clicked = Some(0);
                        }
                    }
                    let lv_cell = ui
                        .allocate_ui_with_layout(
                            egui::vec2(sw[2], row_h),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_min_width(sw[2]);
                                if st.lock_level {
                                    paint_cell_state(
                                        ui,
                                        sw[2],
                                        row_h,
                                        &st.lock_level_val.to_string(),
                                        false,
                                        true,
                                    );
                                } else {
                                    ui.add_space(((sw[2] - 60.0) * 0.5).max(0.0));
                                    let resp = underline_drag(
                                        ui,
                                        egui::DragValue::new(&mut lv)
                                            .speed(1.0)
                                            .range(0.0..=255.0),
                                    );
                                    if want_lv {
                                        resp.request_focus();
                                    }
                                    if resp.changed() {
                                        changed = true;
                                    }
                                }
                            },
                        )
                        .response;
                    if ui.input(|i| i.pointer.secondary_clicked())
                        && ui
                            .input(|i| i.pointer.interact_pos())
                            .map_or(false, |p| lv_cell.rect.contains(p))
                    {
                        right = Some(0);
                    }
                    let ob_cell = ui
                        .allocate_ui_with_layout(
                            egui::vec2(sw[3], row_h),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_min_width(sw[3]);
                                if st.lock_orbs {
                                    paint_cell_state(
                                        ui,
                                        sw[3],
                                        row_h,
                                        &st.lock_orbs_val.to_string(),
                                        false,
                                        true,
                                    );
                                } else {
                                    ui.add_space(((sw[3] - 60.0) * 0.5).max(0.0));
                                    let resp = underline_drag(
                                        ui,
                                        egui::DragValue::new(&mut ob)
                                            .speed(1.0)
                                            .range(0.0..=255.0),
                                    );
                                    if want_ob {
                                        resp.request_focus();
                                    }
                                    if resp.changed() {
                                        changed = true;
                                    }
                                }
                            },
                        )
                        .response;
                    if ui.input(|i| i.pointer.secondary_clicked())
                        && ui
                            .input(|i| i.pointer.interact_pos())
                            .map_or(false, |p| ob_cell.rect.contains(p))
                    {
                        right = Some(1);
                    }
                });
                grid_row(ui, row_rect, &sw);
                if toggle {
                    row_toggles.push(i);
                }
                if let Some(col) = right {
                    field_toggles.push((i, col == 0));
                }
                if changed {
                    style_changes.push((i, lv as u8, ob as u8));
                }
                match clicked {
                    Some(col) => pending = Some((i, col)),
                    None => {
                        if want_lv || want_ob {
                            pending = None;
                        }
                    }
                }
            }
            self.focus_style = pending;
            if !row_toggles.is_empty() {
                for i in row_toggles {
                    let want = !self.style_row_locked(i);
                    self.set_style_row_lock(i, want);
                }
                self.set_msg(t!(self, "ui.lock.lock-state-updated"), false);
            }
            for (i, level) in field_toggles {
                let on = if level {
                    !self.styles[i].lock_level
                } else {
                    !self.styles[i].lock_orbs
                };
                self.set_style_field_lock(i, level, on);
                self.set_msg(t!(self, "ui.lock.lock-state-updated"), false);
            }
            if let Some(i) = blocked {
                self.set_msg(
                    tf!(self, "ui.lock.row-locked",
                        style_name(i, self.lang)
                    ),
                    true,
                );
            }
            for (i, lv, ob) in style_changes {
                self.apply_inline_style(i, lv, ob);
            }
        });
    }

    fn draw_items(&mut self, ui: &mut Ui) {
        let kind = self.item_cats[self.item_cat].kind;
        ui.horizontal(|ui| {
            for i in 0..self.item_cats.len() {
                if ui
                    .selectable_label(self.item_cat == i, self.item_cat_name(i))
                    .clicked()
                {
                    self.item_cat = i;
                    let c = self.item_cat;
                    self.read_items(c);
                }
            }
            ui.separator();
            if ui.button(t!(self, "ui.btn.refresh")).clicked() {
                let c = self.item_cat;
                self.read_items(c);
            }
            let n = self.dirty_items();
            if ui.add_enabled(n > 0, egui::Button::new(tf!(self, "ui.btn.save", n))).clicked() {
                self.write_dirty_items();
            }
            if kind == CatKind::Warehouse {
                ui.separator();
                ui.label(t!(self, "ui.item.search-item"));
                ui.add(
                    egui::TextEdit::singleline(&mut self.warehouse_search)
                        .desired_width(220.0),
                );
            }
        });
        ui.separator();

        let cat = self.item_cat;
        let loaded = self.item_cats[cat].loaded;
        let show_qty = kind != CatKind::Held;
        let headers: Vec<&str> = if show_qty {
            vec![
                t!(self, "ui.col.lock"),
                t!(self, "ui.col.slot"),
                t!(self, "ui.col.item-id"),
                t!(self, "ui.col.name"),
                t!(self, "ui.col.qty"),
            ]
        } else {
            vec![
                t!(self, "ui.col.lock"),
                t!(self, "ui.col.slot"),
                t!(self, "ui.col.item-id"),
                t!(self, "ui.col.name"),
            ]
        };
        let weights: &[f32] = if show_qty {
            &[2.0, 6.0, 10.0, 58.0, 18.0]
        } else {
            &[2.0, 6.0, 10.0, 76.0]
        };
        let widths = fill_widths_req(ui, weights, &headers, true);
        let all_locked = self.all_rows_locked(cat);
        let any_locked = self.any_row_locked(cat);
        if lock_header(
            ui,
            &widths,
            &headers,
            all_locked,
            any_locked && !all_locked,
            loaded,
            t!(self, "ui.lock.all-rows"),
        ) {
            let want = !all_locked;
            self.set_all_row_locks(cat, want);
            self.set_msg(t!(self, "ui.lock.lock-state-updated"), false);
        }
        let count = self.item_cats[cat].count;
        // 仓库搜索：匹配行置顶，其余行保持原顺序（不隐藏数据）。
        let order: Vec<usize> = if kind == CatKind::Warehouse
            && !self.warehouse_search.trim().is_empty()
        {
            let q = self.warehouse_search.to_lowercase();
            let mut hit = Vec::new();
            let mut miss = Vec::new();
            for i in 0..count {
                let s = &self.item_cats[cat].slots[i];
                let text = format!("0x{:04X}  {}", s.id, self.item_name(s.id)).to_lowercase();
                if text.contains(&q) {
                    hit.push(i);
                } else {
                    miss.push(i);
                }
            }
            hit.extend(miss);
            hit
        } else {
            (0..count).collect()
        };
        let mut clicked: Option<usize> = None;
        let mut blocked: Option<usize> = None;
        let mut empty_hit = false;
        let mut row_toggles: Vec<usize> = Vec::new();
        let mut field_toggles: Vec<(usize, bool)> = Vec::new();
        let mut qty_changes: Vec<(usize, u32)> = Vec::new();
        let item_row_h = tall_row_height(ui);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, item_row_h, count, |ui, range| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for pos in range {
                    let i = order[pos];
                    let s = &self.item_cats[cat].slots[i];
                    let nonempty = s.id != 0;
                    let any_lock = s.lock_id || s.lock_qty;
                    let row_enabled = loaded && (nonempty || any_lock);
                    if kind == CatKind::Inline {
                        // 固定道具格：物品不可换，数量直接在行内编辑；锁定后只读。
                        let mut name = self.item_name(s.id);
                        if s.id != 0 {
                            let mark = if item_discovered(s.id) {
                                t!(self, "ui.msg.discovered")
                            } else {
                                t!(self, "ui.msg.undiscovered")
                            };
                            name = format!("{} ({})", name, mark);
                        }
                        let id_text = format!("0x{:04X}", s.id);
                        let qty = s.qty;
                        let locked = s.lock_qty;
                        let mut qty_lock_hit = false;
                        ui.push_id(("item", cat, i), |ui| {
                            let h = item_row_h;
                            let row = ui
                                .horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if lock_toggle_cell(
                                        ui,
                                        widths[0],
                                        h,
                                        locked,
                                        false,
                                        row_enabled,
                                        t!(self, "ui.lock.this-qty"),
                                    ) {
                                        row_toggles.push(i);
                                    }
                                    cell_ui(ui, widths[1], h, &(i + 1).to_string(), false, false, false);
                                    cell_ui(ui, widths[2], h, &id_text, false, false, false);
                                    cell_ui(ui, widths[3], h, &name, false, false, false);
                                    let q = ui
                                        .allocate_ui_with_layout(
                                            egui::vec2(widths[4], h),
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.set_min_width(widths[4]);
                                                if locked {
                                                    paint_cell_state(
                                                        ui,
                                                        widths[4],
                                                        h,
                                                        &qty.to_string(),
                                                        false,
                                                        true,
                                                    );
                                                } else {
                                                    ui.add_space(
                                                        ((widths[4] - 60.0) * 0.5).max(0.0),
                                                    );
                                                    let mut q = qty as f64;
                                                    if underline_drag(
                                                        ui,
                                                        egui::DragValue::new(&mut q)
                                                            .speed(1.0)
                                                            .range(0.0..=16_777_215.0),
                                                    )
                                                    .changed()
                                                    {
                                                        qty_changes.push((i, q as u32));
                                                    }
                                                }
                                            },
                                        )
                                        .response;
                                    if row_enabled
                                        && ui.input(|i| i.pointer.secondary_clicked())
                                        && ui
                                            .input(|i| i.pointer.interact_pos())
                                            .map_or(false, |p| q.rect.contains(p))
                                    {
                                        qty_lock_hit = true;
                                    }
                                })
                                .response;
                            grid_row(ui, row.rect, &widths);
                        });
                        if qty_lock_hit {
                            if nonempty || locked {
                                field_toggles.push((i, false));
                            } else {
                                empty_hit = true;
                            }
                        }
                    } else {
                        let full = s.lock_id && s.lock_qty;
                        let partial = any_lock && !full;
                        let mut cells: Vec<String> = vec![
                            (i + 1).to_string(),
                            format!("0x{:04X}", s.id),
                            self.item_name(s.id),
                        ];
                        if show_qty {
                            cells.push(s.qty.to_string());
                        }
                        let locks: Vec<bool> = if show_qty {
                            vec![false, s.lock_id, full, s.lock_qty]
                        } else {
                            vec![false, s.lock_id, full]
                        };
                        let hit = ui
                            .push_id(("item", cat, i), |ui| {
                                data_row(
                                    ui,
                                    &widths,
                                    &cells,
                                    &locks,
                                    full,
                                    partial,
                                    row_enabled,
                                    t!(self, "ui.lock.this-slot"),
                                    item_row_h,
                                )
                            })
                            .inner;
                        if hit.toggle_lock {
                            row_toggles.push(i);
                        }
                        if let Some(k) = hit.right_cell {
                            match k {
                                1 => {
                                    if nonempty || s.lock_id {
                                        field_toggles.push((i, true));
                                    } else {
                                        empty_hit = true;
                                    }
                                }
                                2 => {
                                    if nonempty || any_lock {
                                        row_toggles.push(i);
                                    } else {
                                        empty_hit = true;
                                    }
                                }
                                3 => {
                                    if nonempty || s.lock_qty {
                                        field_toggles.push((i, false));
                                    } else {
                                        empty_hit = true;
                                    }
                                }
                                _ => {
                                    if nonempty || any_lock {
                                        row_toggles.push(i);
                                    } else {
                                        empty_hit = true;
                                    }
                                }
                            }
                        }
                        if hit.click {
                            if full {
                                blocked = Some(i);
                            } else {
                                clicked = Some(i);
                            }
                        }
                    }
                }
            });
        for row in row_toggles {
            let want = !self.slot_row_locked(cat, row);
            self.set_row_lock(cat, row, want);
            self.set_msg(t!(self, "ui.lock.lock-state-updated"), false);
        }
        for (row, is_id) in field_toggles {
            let now = self.toggle_field_lock(cat, row, is_id);
            let what = if is_id {
                t!(self, "ui.col.item-id")
            } else {
                t!(self, "ui.col.qty")
            };
            self.set_msg(
                if now {
                    tf!(self, "ui.lock.locked-slot", row + 1, what)
                } else {
                    tf!(self, "ui.lock.unlocked-slot", row + 1, what)
                },
                false,
            );
        }
        for (i, q) in qty_changes {
            self.set_inline_item_qty(cat, i, q);
        }
        if empty_hit {
            self.set_msg(t!(self, "ui.lock.empty-rows-cannot-be-locked"), true);
        }
        if let Some(i) = blocked {
            self.set_msg(
                tf!(self, "ui.lock.slot",
                    i + 1
                ),
                true,
            );
        } else if let Some(i) = clicked {
            self.open_edit(EditTarget::Item(cat, i));
        }
        ui.separator();
        let hint = match kind {
            CatKind::Inline => t!(self, "ui.lock.inline-hint"),
            CatKind::Held => t!(self, "ui.lock.held-hint"),
            CatKind::Warehouse => t!(self, "ui.lock.warehouse-hint"),
        };
        ui.label(RichText::new(hint).color(Color32::from_gray(110)));
    }

    fn draw_members(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button(t!(self, "ui.btn.refresh")).clicked() {
                self.read_members();
            }
            let n = self.dirty_members();
            if ui.add_enabled(n > 0, egui::Button::new(tf!(self, "ui.btn.save", n))).clicked() {
                self.write_dirty_members();
            }
            ui.separator();
            ui.label(t!(self, "ui.msg.crew-count"));
            ui.add(egui::DragValue::new(&mut self.crew_count).range(0..=400));
            if ui.button(t!(self, "ui.btn.write")).clicked() {
                if let Some(m) = &self.mem {
                    if m.write_u8(self.off.crew_count, self.crew_count.clamp(0, 255) as u8) {
                        self.set_msg(t!(self, "ui.msg.crew-count-written"), false);
                    } else {
                        self.set_msg(t!(self, "ui.msg.failed-to-write-crew-count"), true);
                    }
                }
            }
            ui.separator();
            ui.label(t!(self, "ui.col.skill-gauge"));
            ui.add(egui::DragValue::new(&mut self.gauge_value).range(0..=100));
            if ui.button(t!(self, "ui.btn.fill-all")).clicked() {
                self.fill_gauges();
            }
        });
        ui.separator();

        let headers = [
            t!(self, "ui.col.lock"),
            t!(self, "ui.col.slot"),
            t!(self, "ui.col.character"),
            t!(self, "ui.col.char-id"),
            t!(self, "ui.col.level"),
            t!(self, "ui.col.exp"),
            t!(self, "ui.col.skill-gauge"),
            t!(self, "ui.col.reborn"),
            t!(self, "ui.col.crew-skill"),
            t!(self, "ui.col.corporal-skill"),
        ];
        let widths = fill_widths_req(
            ui,
            &[2.0, 3.5, 19.0, 7.5, 6.0, 10.0, 10.0, 6.0, 10.0, 10.0],
            &headers,
            true,
        );
        let loaded = self.members_loaded;
        let all = self.members_all_locked();
        let any = self.members_any_locked();
        if lock_header(
            ui,
            &widths,
            &headers,
            all,
            any && !all,
            loaded,
            t!(self, "ui.lock.all-crew"),
        ) {
            self.set_all_member_locks(!all);
            self.set_msg(t!(self, "ui.lock.lock-state-updated"), false);
        }
        let mut clicked: Option<usize> = None;
        let mut blocked: Option<usize> = None;
        let mut empty_hit = false;
        let mut row_toggles: Vec<usize> = Vec::new();
        let mut field_toggles: Vec<(usize, usize)> = Vec::new();
        let row_h = tall_row_height(ui) + 2.0;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, row_h, data::MEMBER_COUNT, |ui, range| {
                for i in range {
                    let m = self.members[i];
                    let nonempty = m.char_id != 0;
                    let full = m.lock_mask == 0x7F;
                    let partial = m.lock_mask != 0 && !full;
                    let row_enabled = loaded && (nonempty || m.lock_mask != 0);
                    let cells = vec![
                        (i + 1).to_string(),
                        self.member_name(m.char_id),
                        format!("0x{:03X}", m.char_id),
                        m.level.to_string(),
                        m.exp.to_string(),
                        m.cd.to_string(),
                        m.reborn.to_string(),
                        m.crew.to_string(),
                        m.corporal.to_string(),
                    ];
                    let locks = vec![
                        false,
                        m.lock_mask & 1 != 0,
                        m.lock_mask & 1 != 0,
                        m.lock_mask & 2 != 0,
                        m.lock_mask & 4 != 0,
                        m.lock_mask & 8 != 0,
                        m.lock_mask & 0x10 != 0,
                        m.lock_mask & 0x20 != 0,
                        m.lock_mask & 0x40 != 0,
                    ];
                    let hit = ui
                        .push_id(("member", i), |ui| {
                            data_row(
                                ui,
                                &widths,
                                &cells,
                                &locks,
                                full,
                                partial,
                                row_enabled,
                                t!(self, "ui.lock.this-crew"),
                                row_h,
                            )
                        })
                        .inner;
                    if hit.toggle_lock {
                        row_toggles.push(i);
                    }
                    if let Some(k) = hit.right_cell {
                        if k == 0 {
                            if nonempty || m.lock_mask != 0 {
                                row_toggles.push(i);
                            } else {
                                empty_hit = true;
                            }
                        } else {
                            let field = if k <= 2 { 0 } else { k - 2 };
                            if nonempty || m.lock_mask & (1 << field) != 0 {
                                field_toggles.push((i, field));
                            } else {
                                empty_hit = true;
                            }
                        }
                    }
                    if hit.click {
                        if full {
                            blocked = Some(i);
                        } else {
                            clicked = Some(i);
                        }
                    }
                }
            });
        for row in row_toggles {
            let want = self.members[row].lock_mask != 0x7F;
            self.set_member_row_lock(row, want);
            self.set_msg(t!(self, "ui.lock.lock-state-updated"), false);
        }
        for (row, field) in field_toggles {
            let on = self.members[row].lock_mask & (1 << field) == 0;
            self.set_member_field_lock(row, field, on);
            self.set_msg(t!(self, "ui.lock.lock-state-updated"), false);
        }
        if empty_hit {
            self.set_msg(t!(self, "ui.lock.empty-rows-cannot-be-locked"), true);
        }
        if let Some(i) = blocked {
            self.set_msg(
                tf!(self, "ui.lock.crew",
                    i + 1
                ),
                true,
            );
        } else if let Some(i) = clicked {
            self.open_edit(EditTarget::Member(i));
        }
        ui.separator();
        ui.label(
            RichText::new(t!(self, "ui.msg.crew-hint"))
                .color(Color32::from_gray(110)),
        );
    }

    fn fill_gauges(&mut self) {
        let Some(m) = &self.mem else {
            self.set_msg(t!(self, "ui.msg.game-not-attached"), true);
            return;
        };
        // 先读取现有值，以存档里出现过的最大值为上限，避免写入超出游戏范围的数字。
        let mut observed_max = 0u32;
        for i in 0..data::SKILL_GAUGE_COUNT {
            if let Some(v) = m.u32(self.off.skill_gauge + i * data::MEMBER_STRIDE) {
                observed_max = observed_max.max(v);
            }
        }
        let requested = self.gauge_value.clamp(0, 100) as u32;
        let fill = if observed_max > 0 {
            requested.min(observed_max).min(100)
        } else {
            requested.min(100)
        };
        let mut ok = 0;
        for i in 0..data::SKILL_GAUGE_COUNT {
            if m.write_u32(self.off.skill_gauge + i * data::MEMBER_STRIDE, fill) {
                ok += 1;
            }
        }
        self.set_msg(
            tf!(self, "ui.msg.gauge-filled",
                ok,
                fill,
                observed_max
            ),
            false,
        );
    }

    fn draw_weapons(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let mut changed = false;
            egui::ComboBox::from_id_salt("weapon_cat")
                .width(150.0)
                .height(260.0)
                .selected_text(self.weapon_cat_name(self.weapon_cat))
                .show_ui(ui, |ui| {
                    let cat_names: Vec<String> =
                        (0..self.weapon_cats.len()).map(|i| self.weapon_cat_name(i)).collect();
                    for i in 0..self.weapon_cats.len() {
                        if ui
                            .selectable_value(&mut self.weapon_cat, i, cat_names[i].clone())
                            .clicked()
                        {
                            changed = true;
                        }
                    }
                });
            if changed {
                self.ensure_tab_loaded();
            }
            if ui.button(t!(self, "ui.btn.refresh")).clicked() {
                let c = self.weapon_cat;
                self.read_weapons(c);
            }
            let n = self.dirty_weapons();
            if ui.add_enabled(n > 0, egui::Button::new(tf!(self, "ui.btn.save", n))).clicked() {
                self.write_dirty_weapons();
            }
        });
        ui.separator();

        let cat = self.weapon_cat;
        let ammo = weapon_cat_kind(cat) == 9;
        let headers: Vec<&str> = if ammo {
            vec![
                t!(self, "ui.col.lock"),
                t!(self, "ui.col.slot"),
                t!(self, "ui.col.weapon-id"),
                t!(self, "ui.col.name"),
                t!(self, "ui.col.qty"),
            ]
        } else {
            vec![
                t!(self, "ui.col.lock"),
                t!(self, "ui.col.slot"),
                t!(self, "ui.col.weapon-id"),
                t!(self, "ui.col.name"),
                t!(self, "ui.col.level"),
                t!(self, "ui.col.seals-name-rank"),
            ]
        };
        let weights: &[f32] = if ammo {
            &[2.0, 4.0, 16.0, 50.0, 28.0]
        } else {
            &[2.0, 4.0, 16.0, 26.0, 10.0, 44.0]
        };
        let widths = fill_widths_req(ui, weights, &headers, true);
        let loaded = self.weapon_cats[cat].loaded;
        let all = self.weapons_all_locked(cat);
        let any = self.weapons_any_locked(cat);
        if lock_header(
            ui,
            &widths,
            &headers,
            all,
            any && !all,
            loaded,
            t!(self, "ui.lock.all-equipment"),
        ) {
            self.set_all_weapon_locks(cat, !all);
            self.set_msg(t!(self, "ui.lock.lock-state-updated"), false);
        }
        let mut clicked: Option<usize> = None;
        let mut blocked: Option<usize> = None;
        let mut empty_hit = false;
        let mut row_toggles: Vec<usize> = Vec::new();
        let mut field_toggles: Vec<(usize, usize)> = Vec::new();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for i in 0..data::WEAPON_SLOTS {
                    let s = self.weapon_cats[cat].slots[i];
                    let mut id = String::new();
                    for k in 0..6 {
                        id.push_str(&format!("{:02X}", s.raw[k]));
                    }
                    let id16 = (s.raw[0] as u32) | ((s.raw[1] as u32) << 8);
                    let quality = if id16 == 0 {
                        "—".to_owned()
                    } else if ammo {
                        self.quality_name(0)
                    } else {
                        self.quality_name(s.raw[9])
                    };
                    let nonempty = s.nonempty();
                    let partial = s.any_lock() && !s.lock_all;
                    let row_enabled = loaded && (nonempty || s.any_lock());
                    let cells: Vec<String> = if ammo {
                        vec![
                            (i + 1).to_string(),
                            id,
                            self.weapon_name(id16),
                            weapon_qty(&s.raw).to_string(),
                        ]
                    } else {
                        vec![
                            (i + 1).to_string(),
                            id,
                            self.weapon_name(id16),
                            quality,
                            self.seal_list(&s.raw),
                        ]
                    };
                    let locks: Vec<bool> = if ammo {
                        vec![
                            false,
                            s.lock_all || s.lock_id,
                            s.lock_all,
                            s.lock_all,
                        ]
                    } else {
                        vec![
                            false,
                            s.lock_all || s.lock_id,
                            s.lock_all,
                            s.lock_all || s.lock_level,
                            s.lock_all || s.lock_seals,
                        ]
                    };
                    let row_h = wrapped_row_height(ui, &widths, &cells);
                    let hit = ui
                        .push_id(("weapon", cat, i), |ui| {
                            data_row(
                                ui,
                                &widths,
                                &cells,
                                &locks,
                                s.lock_all,
                                partial,
                                row_enabled,
                                t!(self, "ui.lock.this-equipment"),
                                row_h,
                            )
                        })
                        .inner;
                    if hit.toggle_lock {
                        row_toggles.push(i);
                    }
                    if let Some(k) = hit.right_cell {
                        if ammo {
                            if k == 1 {
                                if nonempty || s.lock_id {
                                    field_toggles.push((i, 0));
                                } else {
                                    empty_hit = true;
                                }
                            } else if nonempty || s.any_lock() {
                                row_toggles.push(i);
                            } else {
                                empty_hit = true;
                            }
                        } else {
                        match k {
                            0 | 2 => {
                                if nonempty || s.any_lock() {
                                    row_toggles.push(i);
                                } else {
                                    empty_hit = true;
                                }
                            }
                            1 => {
                                if nonempty || s.lock_id {
                                    field_toggles.push((i, 0));
                                } else {
                                    empty_hit = true;
                                }
                            }
                            3 => {
                                if nonempty || s.lock_level {
                                    field_toggles.push((i, 1));
                                } else {
                                    empty_hit = true;
                                }
                            }
                            _ => {
                                if nonempty || s.lock_seals {
                                    field_toggles.push((i, 2));
                                } else {
                                    empty_hit = true;
                                }
                            }
                        }
                        }
                    }
                    if hit.click {
                        if s.lock_all {
                            blocked = Some(i);
                        } else {
                            clicked = Some(i);
                        }
                    }
                }
            });
        for row in row_toggles {
            let want = !self.weapon_cats[cat].slots[row].lock_all;
            self.set_weapon_row_lock(cat, row, want);
            self.set_msg(t!(self, "ui.lock.lock-state-updated"), false);
        }
        for (row, field) in field_toggles {
            let s = &self.weapon_cats[cat].slots[row];
            let on = match field {
                0 => !s.lock_id,
                1 => !s.lock_level,
                _ => !s.lock_seals,
            };
            self.set_weapon_field_lock(cat, row, field, on);
            self.set_msg(t!(self, "ui.lock.lock-state-updated"), false);
        }
        if empty_hit {
            self.set_msg(t!(self, "ui.lock.empty-rows-cannot-be-locked"), true);
        }
        if let Some(i) = blocked {
            self.set_msg(
                tf!(self, "ui.lock.slot",
                    i + 1
                ),
                true,
            );
        } else if let Some(i) = clicked {
            self.open_edit(EditTarget::Weapon(cat, i));
        }
        ui.separator();
        ui.label(
            RichText::new(t!(self, "ui.weapon.hint"))
                .color(Color32::from_gray(110)),
        );
    }


}

const STYLE_NAME_IDS: [&str; 5] = ["ui.style.swordsman", "ui.style.gunman", "ui.style.wild-dancer", "ui.style.brawler", "ui.style.training"];

fn style_name(i: usize, lang: Lang) -> &'static str {
    ui_text(lang, STYLE_NAME_IDS[i])
}

/// 无边框窗口的自绘标题栏按钮：`close = true` 为关闭，否则为最小化。
/// 调试用：把渲染结果写成 PPM（--shot=路径）。
fn write_ppm(path: &str, img: &egui::ColorImage) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::File::create(path) {
        let [w, h] = img.resolution();
        let _ = write!(f, "P6\n{} {}\n255\n", w, h);
        let mut buf = Vec::with_capacity(w * h * 3);
        for p in img.pixels() {
            buf.push(p.r());
            buf.push(p.g());
            buf.push(p.b());
        }
        let _ = f.write_all(&buf);
    }
}

fn title_button(ui: &mut Ui, close: bool) -> bool {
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

fn stat_drag(kind: StatKind, v: &mut f64) -> egui::DragValue<'_> {
    match kind {
        StatKind::F32 => egui::DragValue::new(v).speed(0.05).range(0.0..=1_000_000_000.0),
        StatKind::U16 => egui::DragValue::new(v).speed(1.0).range(0.0..=65535.0),
        StatKind::U32 => egui::DragValue::new(v).speed(1.0).range(0.0..=4_294_967_295.0),
    }
}

fn body_font(ui: &Ui) -> egui::FontId {
    ui.style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .cloned()
        .unwrap_or_else(|| egui::FontId::proportional(16.0))
}

fn row_height(ui: &Ui) -> f32 {
    ui.text_style_height(&egui::TextStyle::Body) + 8.0
}

/// 两行高度：物品/装备/队士名称可能超出单元格，允许在格内换行。
fn tall_row_height(ui: &Ui) -> f32 {
    ui.text_style_height(&egui::TextStyle::Body) * 2.0 + 8.0
}

/// 按各列实际换行后的行数计算整行高度，供非虚拟化表格自适应使用。
fn wrapped_row_height(ui: &Ui, widths: &[f32], cells: &[String]) -> f32 {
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
fn underline_drag(ui: &mut Ui, dv: egui::DragValue<'_>) -> egui::Response {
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

/// 物品 ID → item.bin KIND。未知 ID 返回 None。
fn item_kind(id16: u32) -> Option<u8> {
    // 装备材料的 ID 是 0x10000 + 索引；KIND 表按低 16 位索引。
    let key = (id16 & 0xFFFF) as u16;
    data::ITEM_KINDS
        .binary_search_by_key(&key, |&(k, _)| k)
        .ok()
        .map(|i| data::ITEM_KINDS[i].1)
}

/// 该 ID 是否可以放入「持有物品 / 仓库」。
/// item.bin 的 CARRY_ITEM_COLLECTIBLE_NUM 为 0 的是堂食/商店展示等变体，
/// 与可携带版本同名但不应出现在随身物品列表中。
fn is_carryable_item(id: u32) -> bool {
    u16::try_from(id)
        .ok()
        .map_or(false, |key| data::CARRYABLE_ITEMS.binary_search(&key).is_ok())
}

/// 固定格（农作物/鱼类/装备材料）的「已发现」标记。
/// 有效物品 ID 带 0x10000 高位；未发现/图鉴未知的格子只保存低 16 位索引，
/// 例如四季豆 0x005A 在游戏中显示「?」，补成 0x1005A 后才是已知物品。
fn item_discovered(id: u32) -> bool {
    id & 0xFFFF_0000 != 0
}

/// 固定格写入有效数量时补上 0x10000 高位，使图鉴把该物品视为已知。
fn inline_id_with_discovery(id: u32, qty: u32) -> u32 {
    if qty > 0 && id < data::ITEM_HIGH_BASE {
        id | data::ITEM_HIGH_BASE
    } else {
        id
    }
}

/// 装备页 7 个分类对应的 item.bin KIND。
/// 刀 / 特殊武器 / 枪 / 特殊弹 / 护额 / 护胸 / 护手
fn weapon_cat_kind(cat: usize) -> u8 {
    const KINDS: [u8; 7] = [3, 4, 5, 9, 8, 7, 6];
    KINDS.get(cat).copied().unwrap_or(3)
}

/// 从静态武器参数表查印槽位数量；未知武器返回 None。
fn known_seal_slots(id16: u32) -> Option<u8> {
    let key = u16::try_from(id16).ok()?;
    data::WEAPON_SEAL_SLOTS
        .binary_search_by_key(&key, |&(k, _)| k)
        .ok()
        .map(|i| data::WEAPON_SEAL_SLOTS[i].1)
}

/// 未知武器：从记录里实际使用的槽位推断上限（最高非空槽 + 1），避免新增非法槽位。
fn is_ammo_id(id16: u32) -> bool {
    (0x020B..=0x0210).contains(&(id16 & 0xFFFF))
}

fn weapon_qty(raw: &[u8]) -> u32 {
    (raw[6] as u32) | ((raw[7] as u32) << 8) | ((raw[8] as u32) << 16)
}

fn raw_used_seal_slots(raw: &[u8]) -> u8 {
    let mut n = 0u8;
    for k in 0..7 {
        // 等级为 0 表示空槽；技能 ID 可能残留，不能单独作为“已用”依据。
        if raw[11 + k * 2] != 0 {
            n = k as u8 + 1;
        }
    }
    n
}

/// 编辑窗口里当前该显示的槽位数：已知武器用表值；未知武器只显示打开时已使用的槽位。
/// 同一把武器还要取记录里已使用槽位的较大值，兼容 slot_num 标 0 的特殊武器。
fn editable_seal_slots(id16: u32, orig_id: u32, orig_slots: u8) -> u8 {
    let known = known_seal_slots(id16).unwrap_or(0);
    let slots = if id16 == orig_id {
        known.max(orig_slots)
    } else {
        known
    };
    slots.min(7)
}

/// 把锁定字段的保存值覆盖到一份 weapon raw 记录上。
fn apply_weapon_lock_values(raw: &mut [u8; data::WEAPON_STRIDE], slot: &WeaponSlot) {
    if slot.lock_all {
        *raw = slot.lock_vals;
        return;
    }
    if slot.lock_id {
        raw[0..6].copy_from_slice(&slot.lock_vals[0..6]);
    }
    if slot.lock_level {
        raw[9] = slot.lock_vals[9];
    }
    if slot.lock_seals {
        raw[10..data::WEAPON_STRIDE]
            .copy_from_slice(&slot.lock_vals[10..data::WEAPON_STRIDE]);
    }
}

/// 锁定值单元格：深色底 + 亮色文字，明确表示该格已被锁定。
const LOCK_BG: Color32 = Color32::from_rgb(58, 70, 86);
const LOCK_FG: Color32 = Color32::from_rgb(248, 249, 252);

/// 表格文本单元格；`locked` 时使用深底亮字，`clickable` 时响应左右键。
fn cell_ui(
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

fn paint_cell(ui: &mut Ui, w: f32, h: f32, text: &str, strong: bool) {
    cell_ui(ui, w, h, text, strong, false, false);
}

fn paint_cell_state(ui: &mut Ui, w: f32, h: f32, text: &str, strong: bool, locked: bool) {
    cell_ui(ui, w, h, text, strong, locked, false);
}

/// 自绘锁定勾选框：描边更深、选中时为实心蓝底白色对勾；`partial` 画横线。
fn lock_toggle(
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
fn lock_toggle_cell(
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
struct RowHit {
    /// 左键点击（进入编辑）。
    click: bool,
    /// 点击行首勾选框。
    toggle_lock: bool,
    /// 右键的文本列序号（不含首列锁定列）。
    right_cell: Option<usize>,
}

/// 通用表格行：首列为锁定勾选框，其余为文本列。
fn data_row(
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
fn lock_header(
    ui: &mut Ui,
    widths: &[f32],
    columns: &[&str],
    checked: bool,
    partial: bool,
    enabled: bool,
    hint: &str,
) -> bool {
    let h = row_height(ui);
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
fn fill_widths_req(ui: &Ui, weights: &[f32], headers: &[&str], lock_first: bool) -> Vec<f32> {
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
fn grid_row(ui: &Ui, rect: egui::Rect, widths: &[f32]) {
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

impl eframe::App for TrainerApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.965, 0.966, 0.972, 1.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frames = self.frames.saturating_add(1);
        // 等 DPI/窗口尺寸稳定后再居中；不要在这里改窗口大小，过早发送会导致 GL 画面空白。
        if self.frames == 4 {
            let ms = ui.ctx().input(|i| i.viewport().monitor_size);
            let inner = ui.ctx().input(|i| i.viewport().inner_rect).map(|r| r.size());
            if let (Some(ms), Some(inner)) = (ms, inner) {
                let pos = egui::pos2((ms.x - inner.x) * 0.5, (ms.y - inner.y) * 0.5);
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
            }
        }
        if let Some(path) = self.shot_path.clone() {
            ui.ctx().request_repaint();
            if self.frames == 10 {
                ui.ctx().request_screenshot(move |img| {
                    write_ppm(&path, &img);
                    std::process::exit(0);
                });
            }
        }
        egui::Frame::central_panel(ui.style()).show(ui, |ui| {
            self.check_alive();
            // 锁定不是持续强制写入：每 1000ms 检查一次，仅当游戏改掉锁定字段时写回。
            // 有锁定时主动请求重绘，既保证轮询，也让「解除锁定」按钮闪烁。
            if self.last_lock_check.elapsed() > Duration::from_millis(1000) {
                self.last_lock_check = Instant::now();
                self.reapply_locks();
            }
            if self.any_lock_active() {
                ui.ctx()
                    .request_repaint_after(Duration::from_millis(220));
            }
            if self.mem.is_none() && self.auto_attach {
                if self.last_attach_try.elapsed() > Duration::from_secs(2) {
                    self.last_attach_try = Instant::now();
                    self.try_attach(true);
                }
            }
            // 有编辑窗口时禁用底层页面：避免关闭窗口的那次点击又命中表格行。
            let modal = self.edit.is_some();
            ui.add_enabled_ui(!modal, |ui| {
                self.draw_top(ui);
                match self.tab {
                    Tab::Basic => self.draw_basic(ui),
                    Tab::Styles => self.draw_styles(ui),
                    Tab::Items => self.draw_items(ui),
                    Tab::Members => self.draw_members(ui),
                    Tab::Weapons => self.draw_weapons(ui),
                }
            });
            self.show_edit_dialog(ui.ctx());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_boundaries_are_correct() {
        // These were the four false "category mismatch" boundaries: each
        // category's first item used to inherit the previous category's KIND.
        assert_eq!(item_kind(0x190), Some(5)); // imported revolver
        assert_eq!(item_kind(0x1DA), Some(6)); // leather gauntlet
        assert_eq!(item_kind(0x1E6), Some(7)); // leather chest guard
        assert_eq!(item_kind(0x1F3), Some(8)); // white headband
        assert_eq!(item_kind(0x20B), Some(9)); // flame bullet
        assert_eq!(item_kind(0x218), Some(3)); // wooden sword
    }

    #[test]
    fn carryable_filter_removes_dine_in_variants() {
        assert!(is_carryable_item(0x00C9)); // takeout chicken hotpot
        assert!(!is_carryable_item(0x00C3)); // dine-in variant
        assert!(!is_carryable_item(0x00E1)); // alternate wine variant
    }

    #[test]
    fn high_base_marks_discovered() {
        assert!(!item_discovered(0x005A)); // broad bean, low-only ID
        assert!(item_discovered(0x1005A)); // valid crop ID
        assert!(item_discovered(0x1005B)); // onion, known even at quantity 0
        assert_eq!(inline_id_with_discovery(0x005A, 0), 0x005A);
        assert_eq!(inline_id_with_discovery(0x005A, 1), 0x1005A);
        assert_eq!(inline_id_with_discovery(0x1005A, 1), 0x1005A);
    }

    #[test]
    fn runtime_slots_override_zero_static_slot_num() {
        // 吉行/旋风: static slot_num is 0 but the record already has seals.
        assert_eq!(editable_seal_slots(0x015D, 0x015D, 1), 1);
        assert_eq!(editable_seal_slots(0x01B2, 0x01B2, 6), 6);
        // A normal weapon with 3 static slots still shows all 3.
        assert_eq!(editable_seal_slots(0x0154, 0x0154, 1), 3);
    }

    #[test]
    fn zero_seal_level_is_not_an_equipped_seal() {
        let mut raw = [0u8; data::WEAPON_STRIDE];
        raw[10] = 1; // stale skill id, e.g. education
        raw[11] = 0; // but level 0 = empty
        assert_eq!(raw_used_seal_slots(&raw), 0);
        raw[12] = 4;
        raw[13] = 1; // second slot really equipped
        assert_eq!(raw_used_seal_slots(&raw), 2);
    }

    #[test]
    fn data_tables_are_sorted_for_binary_search() {
        assert!(data::ITEM_KINDS.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(data::CARRYABLE_ITEMS.windows(2).all(|w| w[0] < w[1]));
        assert!(data::WEAPON_SEAL_SLOTS.windows(2).all(|w| w[0].0 < w[1].0));
    }
}
