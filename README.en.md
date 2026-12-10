# Like a Dragon: Ishin! Item Trainer (Steam / Xbox)

[简体中文](README.md) | [繁體中文](README.zh-Hant.md) | **English** | [日本語](README.ja.md)

[Download the latest release](https://github.com/HideonOcean/ishin-trainer/releases/latest) · [Source code](https://github.com/HideonOcean/ishin-trainer)

An offline, single-player memory trainer for *Like a Dragon: Ishin!*, built as an **item / stat editor**:

- A single executable supports both the Steam build `LikeaDragonIshin-Win64-Shipping.exe` and the Xbox / WinGDK build `LikeaDragonIshin-WinGDK-Shipping.exe`; the matching offset set is selected automatically when attaching.
- No .NET or VC++ runtime required. The Chinese font and an administrator manifest are embedded.
- Translations live in `Language/*.db` (SQLite) next to the executable. **Language slots are discovered at runtime**, so the four languages are not hard-coded.
- The source only stores `ui.<group>.<name>` text IDs; all text comes from `UI.db` plus the language packs. With no language pack at all, the UI shows these IDs and item names fall back to raw hexadecimal IDs/bytes.
- Item, crew-member and seal names are read from the per-category/name tables in `Language/<code>.db`; UI text comes from `ui_text`.
- Name tables and UI strings are loaded into memory once at startup or on a language switch, so scrolling never queries SQLite row by row.
- Numeric fields have no grey background; an underline marks them as editable. Array rows open an edit dialog.

> For single-player offline use only. Back up your save before editing.

---

## Download

Download `IshinTrainer-v1.0.0-win64.zip` from [Releases](https://github.com/HideonOcean/ishin-trainer/releases/latest) and keep the directory layout after extracting:

```text
IshinTrainer.exe
Language/
  UI.db
  zh-Hans.db
  zh-Hant.db
  en.db
  ja.db
```

Run `IshinTrainer.exe` directly (administrator rights required).

---

## Repository layout

| Path | Description |
|---|---|
| `dist_rust/IshinTrainer.exe` | The trainer binary (Steam / Xbox) |
| `dist_rust/Language/*.db` | English / Simplified Chinese / Traditional Chinese / Japanese SQLite text packs plus the `UI.db` text-ID registry |
| `rust/` | Rust source and build scripts |
| `docs/修改器功能文档.md` | Features, data structures, extension points, requirement template |
| `docs/设计与性能评估.md` | Architecture, lock subsystem, performance estimates, optimizations |
| `docs/数据库设计.md` | Language slots, UI IDs, per-category item tables (Schema v2) and trade-offs |
| `docs/text/` | Official Simplified/Traditional Chinese plain text and item mappings |
| `tools/` | Data generators and upstream `Data.cs` |
| `research/` | Offsets, item categories, weapon seal slots and other research data |

---

## Features

### Top bar

- Attach / re-attach to the game; module base is resolved automatically (ASLR-safe).
- Language: a drop-down in the top bar (简体 / 繁體 / English / 日本語). It switches the UI, item, character and skill names, and the window title together, and loads the matching `Language/<code>.db`.
- Borderless window, fixed at 1440×810 physical pixels and centred on the primary monitor. The title bar is custom-drawn: drag it to move the window; minimise / close at the top right.
- Switching tabs re-reads that page automatically when the game is attached.
- The status area only shows the build (Steam / Xbox / WinGDK) and PID, not the module base or full file name, so the top bar stays uncluttered.
- Base font size is 16 pt (slightly larger than the old build). Every page is a table with row/column rules; descriptions and data are centred.
- Apply-on-edit:
  - On: pressing **OK** in an edit dialog writes to memory immediately.
  - Off: edits are staged, then written with **Save changes (N)** on the tab.
- Every edit dialog ends with three equal-width bottom-bar buttons: OK (blue), Cancel (grey), Delete (red). Delete is disabled for locked fields.

### Locking (shared by Stats / Training / Items / Crew / Equipment)

- The first column of every table is a **Lock** checkbox: checking it locks every value in that row; click again to unlock.
- Clicking the checkbox in a column header locks **all rows that currently hold data** on the page/sub-category at once; click again to unlock all. Empty rows are never bulk-locked, and data that appears in-game later is not locked automatically.
- Right-click a specific value to lock/unlock that field alone (stats, level, soul orbs, crew fields, item ID/quantity, weapon ID/level/seals).
- Locked cells use a dark background with light text. A partially locked row shows a dash in its row checkbox.
- Locked fields are not editable in the trainer: clicking a fully locked row does not open the edit dialog; for partial locks, the matching controls and the **Delete** button in the dialog are disabled.
- Locking does not continuously force writes. About once every 1000 ms the trainer checks the locked fields and writes the locked value back only if the game changed it; an idle window also wakes up once to run the check.
- The **Unlock all** button in the top bar blinks red while any lock exists; one click clears locks on every page, and it hides itself when there are none. Click it before a manual save or before quitting to stop write-backs.

### Stats

- Money, Virtue, Wooden Tags, Shogi Points, Fighting Spirit Orbs, Lottery Tickets (crew count lives on the Crew page only).
- Every **Read** button is now **Refresh**; a successful read no longer pops up a message.
- Heat, Heat (MAX, candidate offset 0x615ED60, pending in-game confirmation), Health, Health (MAX).
- A single full-width column: the 10 values are evenly distributed over the available height. Click a row or a value to edit it; right-click a value to lock it.

### Training

- A separate tab, independent of Stats.
- Three full-width columns: school / level / soul orbs. Click level or orbs to edit; right-click to lock that field alone.
- Refresh / Save changes affect the Training page only.

### Items

Five categories (tabbed in this order: On Hand → Warehouse → Crops → Fish → Crafting Materials):

| Category | Slots | Editing |
|---|---:|---|
| On Hand | auto-detected (max 40) | click a row to change the item (1 per slot) |
| Warehouse | auto-detected (default = number of carryable item types) | click a row to change item and quantity |
| Crops | 27 | fixed item; edit quantity inline |
| Fish | 29 | fixed item; edit quantity inline |
| Crafting Materials | 161 | fixed item; edit quantity inline |

- On Hand and Warehouse slot counts are auto-detected from game memory on **Refresh** (eight consecutive slots that are neither empty nor a known item mark the end of the array).
- To avoid false detection before a save is loaded, detection requires at least one non-empty item and a result of at least 20; otherwise the default is used.
- Warehouse default = the number of carryable item types (currently 247 items); On Hand defaults to 40.
- Each slot: `[0..3]` item ID (u32), `[4..5]` unknown, `[6..8]` quantity (u24), `[9]` flag byte (preserved as-is).
- Locking follows the section above: item ID and quantity can be locked separately, and empty slots are never bulk-locked from the header.
- Warehouse search: results update as you type (no Enter needed). Rows whose name/ID fuzzy-match are pinned to the top; the rest keep their original order. Other categories such as On Hand do not show the search box.
- Warehouse ID uniqueness: the same ID cannot occupy two warehouse slots. IDs already present are greyed out and marked **(already present)** in the picker, and the write path validates again.
- Clicking a row in On Hand / Warehouse opens an edit dialog (960×600, centred). The picker only lists the 247 carryable items from the CT, so weapons/equipment/materials cannot be inserted and break the game.
- On Hand holds exactly one item per slot: no quantity column; inserting an item sets quantity 0→1 and clearing it sets 1→0. The dialog has a **Delete** button that clears the whole slot.
- Crop / fish / material positions are fixed by the game; only their quantities can be edited inline.
- The picker width is fixed and long names wrap. Clicking outside the dialog closes it without saving.
- Only changed slots are written; all other bytes are preserved.
- Material and similar item IDs live in the `0x10000 + index` range; names are matched by the low 16 bits against the official text.

### Crew

- 400 members, 48 bytes each.
- Fields: character ID, level, experience, skill cooldown, reincarnation, crew skill level, captain skill level.
- One-click skill-slot fill (500 slots): the input is clamped to 0–100 and defaults to 100. The written value never exceeds the maximum already present in the save; if everything is 0 it uses the input (≤100). This avoids anomalies from huge values such as 999999. Crew count is written separately.
- Locking: empty members cannot be locked; a whole row (7 fields) or an individual field can be locked.

### Equipment

- Seven categories: katana, special weapon, gun, special ammo, headgear, chest, gauntlets. The drop-down is taller so all seven fit on one screen.
- 200 slots × 24 bytes per category.
- Columns: slot / weapon ID / name / level / seals (name and rank). One item per slot; no quantity column.
- Changing a weapon ID from empty to non-empty sets quantity 0→1; clearing the ID sets 1→0. The dialog has a **Delete** button that clears the slot.
- Names match the low 16 bits of the weapon ID against official item names. Level shows quality: blunt / common / fine / superior / top-grade.
- The seal column shows seal names and ranks directly (copper / silver / gold / fixed gold) instead of raw bytes.
- Clicking a row opens an edit dialog (960×600, centred; click outside to close without saving).
- Seal slots are detected at runtime: the `slot_num` field in `item_weapon_parameter.bin` gives each weapon 0–4 seal slots. The dialog only shows/writes the slots the weapon actually has; unknown weapons show only the slots already in use when opened, and extra slots are zeroed when switching weapons.
- Weapon ID candidates are filtered by the current category (katana / special / gun / ammo / head / chest / gauntlets) and merged with IDs actually observed in memory for that category. The dialog supports search/selection; entries marked **detected** are IDs found in the equipped arrays beyond the static table.
- Table validation: weapon and fixed-item categories (crops/fish/materials) are checked against `item.bin::KIND`. An ID from another category raises a warning instead of being silently accepted.
- Special ammo (0x020B–0x0210): the table matches Warehouse and shows only Lock / slot / weapon ID / name / quantity, with no level or seal columns. Level is forced to blunt on write (so damage is not zero), quantity is editable, and a quantity of 0 keeps the item ID instead of clearing the slot.
- Special ammo ID uniqueness: the same ammo type cannot occupy two slots; existing IDs are greyed out and marked **(already present)** in the picker, and the write path validates again.
- Locking: the row checkbox locks all 24 bytes; right-click locks weapon ID / level / seals separately; empty slots cannot be locked.

---

## Usage

1. Start the game, load a save, and enter the game world.
2. Run `IshinTrainer.exe` as administrator (works with Steam and Xbox).
3. If it did not attach automatically, click **Attach game** in the top bar.
4. Click any table row to edit. With apply-on-edit enabled, **OK** writes immediately.
5. Trigger an in-game save after editing.

---

## Building

```powershell
cd D:\Codes\ishin_trainer\rust
powershell -ExecutionPolicy Bypass -File build_rust.ps1
```

The output goes to `dist_rust\`. You need the Rust MSVC toolchain, Visual Studio C++ Build Tools and the Windows SDK. Adjust the `vcvars64.bat` path in `cargow.bat` for your machine.

---

## Known limitations

- The 24-byte item stride, u24 quantity and per-category slot counts still need validation against real saves.
- Entries missing from Simplified Chinese fall back to the Japanese text; a few that are also missing in Japanese show their internal name.
- About 40 entries (DLC/internal items) have no official name in any language and show their internal name.
- Simplified crew/skill names were converted with OpenCC and may differ slightly from the official ones.
- Game updates may invalidate the offsets.
- Requires Windows 10/11 x64, OpenGL 3.2 and administrator rights.

---

## Text data

- `docs/text/zh-Hans_full.tsv` / `zh-Hant_full.tsv`: full official text (namespace / key / text).
- `docs/text/zh-Hans_items.txt` / `zh-Hant_items.txt`: item-related text.
- `docs/text/zh-Hans_equipment.txt` / `zh-Hant_equipment.txt`: equipment / weapon / skill text.
- `docs/text/items_bilingual.tsv`: ID / internal name / official Simplified and Traditional names for the 247 items.
- `research/weapon_slots.json`: seal slot counts for 190 weapons (from `slot_num` in `item_weapon_parameter.bin`).
- `research/item_categories.json`: category of 872 item indices (from `KIND` in `item.bin`).
- See `docs/text/README.md` for details.

## Language packs (SQLite)

Every `*.db` under `dist_rust/Language/` is a language slot (except `UI.db`). The drop-down is ordered by `meta.order` and slots are discovered at runtime:

| File | Language |
|---|---|
| `zh-Hans.db` | Official Simplified Chinese |
| `zh-Hant.db` | Official Traditional Chinese |
| `en.db` | English |
| `ja.db` | Japanese |

Each language pack contains `meta` (code/name/order/schema_version), `ui_text` (ui_id → text), `ui_strings` (legacy compatibility), per-category tables `item_katana` / `item_special` / `item_gun` / `item_ammo` / `item_head` / `item_chest` / `item_gauntlet` / `item_consumable` / `item_crop` / `item_fish` / `item_material` / `item_tool` / `item_order` / `item_other`, and the `item_all` union view. The original `item_names`, `items`, `skills`, `members`, `weapons`, `quality`, `seal_rank` and `strings` tables are kept for compatibility.

`UI.db` is the standalone text-ID registry and item catalogue: `ui_ids(id, key, en)` stores the stable ID, the Simplified Chinese source and the English default; `item_catalog(id, kind, category)` stores item categories (from `KIND` in `item.bin`). The source references `ui.<group>.<name>` directly and stores no UI text.

At startup the trainer scans `Language/*.db`: if packs exist, names and `ui_text` are loaded; **if there is no language pack**, only `UI.db` is read, the UI shows `ui.<group>.<name>` placeholders and items/crew/skills show raw hexadecimal IDs instead of source-language fallbacks.

Edit `ui_text` / `UI.db` to change text. To add a language, drop in a pack with `meta.code/name/order`. `tools/gen_ui_strings.py` preserves existing IDs and translations, assigns IDs only to new strings, and rebuilds the category tables and `item_all` view.

SQLite is statically linked into the executable through Rust's `rusqlite` (`bundled`), so **no separate SQLite or C tooling is needed**. Use DB Browser for SQLite or `sqlite3.exe` if you want to inspect or edit the packs manually.

---

## Notes

- For learning and single-player offline use only; do not use it online or commercially.
- Memory editing carries risk; back up your save.
- This project is not affiliated with SEGA or RGG Studio.
