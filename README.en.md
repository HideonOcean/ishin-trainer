# Like a Dragon: Ishin! Item Trainer (Steam / Xbox)

[简体中文](README.md) | [繁體中文](README.zh-Hant.md) | **English** | [日本語](README.ja.md)

[Download the latest release](https://github.com/HideonOcean/ishin-trainer/releases/latest) · [Source code](https://github.com/HideonOcean/ishin-trainer)

An offline, single-player memory trainer for *Like a Dragon: Ishin!*, built as an **item / stat editor**. One executable supports both the Steam and Xbox / WinGDK builds, detects the running process on attach and loads the matching offsets. The CJK font is embedded and no .NET / VC++ runtime is required.

> For single-player offline use only. Back up your save before editing.

---

## Features and usage

### Quick start

1. Start the game, load a save and enter the game world.
2. Run `IshinTrainer.exe` as administrator.
3. If it does not attach automatically, click **Attach game** in the top bar.
4. Click a table row to edit. With apply-on-edit enabled, **OK** writes immediately; with it disabled, use **Save changes (N)** on the tab.
5. Trigger an in-game save after editing.

The top bar switches language (简体 / 繁體 / English / 日本語), including the UI, item, character and skill names. The borderless main window is fixed at 1560×878 physical pixels; drag the title text at the top-left to move it. The edit dialog is fixed at 1080×675 and scrolls when its content overflows.

### Pages

| Page | Contents |
|---|---|
| Stats | Money, Virtue, Wooden Tags, Shogi Points, Fighting Spirit Orbs, Lottery Tickets, Heat / MAX, HP / MAX |
| Training | Level and soul orbs for the four schools |
| Items | On Hand, Warehouse, Crops, Fish, Crafting Materials |
| Crew | Level, experience, reincarnation and skill levels for 400 members; one-click skill-slot fill |
| Equipment | Katana, special weapon, gun, special ammo, headgear, chest, gauntlets |

### Locking

- Check the row box to lock the whole row, or the column header to lock every row with data on the page; click again to unlock.
- Right-click a single value to lock only that field.
- Locking does not force continuous writes: about once every 1000 ms the trainer checks and writes the locked value back only if the game changed it.
- **Unlock all** in the top bar blinks red while locks exist; one click clears every page.

### Items and equipment

- Every item sub-page, the crew page and every equipment category has a search box: results update as you type, matches are pinned to the top, and the remaining rows keep their original order.
- Warehouse search filters as you type and pins fuzzy matches to the top.
- The item list is filtered by `CARRY_ITEM_COLLECTIBLE_NUM`, hiding dine-in/shop variants such as the duplicate chicken hotpot entries.
- Crop / fish / material names show **(discovered) / (undiscovered)**. Undiscovered entries store only the low 16-bit index (e.g. `0x005A`); editing the quantity adds the `0x10000` base (`0x1005A`), which makes the in-game encyclopedia treat it as known.
- The same item ID cannot occupy two warehouse or special-ammo slots; existing IDs are greyed out and marked **(already present)**.
- Special ammo shows only quantity; level is forced to blunt on write, and a quantity of 0 keeps the ID.
- Seal slots are taken from `slot_num` in `item_weapon_parameter.bin` (0–4), but the larger of that value and the record's used slots is shown; special weapons with a static 0 (Yoshiyuki, Whirlwind) now show their real slots.
- A seal level of 0 counts as an empty slot, so stale skill names are hidden; equipment row height adapts to the wrapped text.
- Katana / special / gun / ammo / head / chest / gauntlets are classified by `KIND` in `item.bin`; mismatched entries raise a warning.

---

## Download and run

Download `IshinTrainer-v1.0.0-win64.zip` from [Releases](https://github.com/HideonOcean/ishin-trainer/releases/latest), extract it keeping this layout, then run `IshinTrainer.exe`:

```text
IshinTrainer.exe
Language/
  UI.db
  zh-Hans.db
  zh-Hant.db
  en.db
  ja.db
```

---

## Other

### Repository layout

| Path | Description |
|---|---|
| `dist_rust/IshinTrainer.exe` | The trainer binary |
| `dist_rust/Language/*.db` | Four language packs and `UI.db` |
| `rust/` | Rust source and build scripts |
| `docs/` | Feature docs, database design, performance notes, official text |
| `tools/` | Data generators |
| `research/` | Offsets, item categories, weapon slots and other research data |

### Language packs

- Every `*.db` under `Language/` is a language slot (except `UI.db`). Slots are discovered at runtime by reading `meta` and ordered by `meta.order`.
- A pack contains `ui_text` (UI strings) and per-category `item_<category>` tables; `UI.db` stores the text-ID registry and item catalogue.
- The source only references `ui.<group>.<name>`, never UI text. With no language pack, the UI shows IDs and item names show raw hexadecimal values.
- To add a language, drop in a pack with `meta.code/name/order`. `tools/gen_ui_strings.py` rebuilds the category tables and the `item_all` view.

### Known limitations

- The 24-byte item stride, u24 quantity and per-category slot counts still need validation against real saves.
- Crop/fish/material discovery is determined by whether the item ID carries the `0x10000` base; a discovered item with quantity 0 still shows (discovered).
- Entries missing from Simplified Chinese fall back to Japanese; a few missing in Japanese show their internal name.
- About 40 DLC / internal items have no official name in any language.
- Simplified crew / skill names were converted with OpenCC and may differ slightly from the official ones.
- Game updates may invalidate the offsets.

---

## Dependencies and build

- Windows 10/11 x64, OpenGL 3.2, administrator rights.
- Rust MSVC toolchain, Visual Studio C++ Build Tools, Windows SDK.
- SQLite is statically linked through `rusqlite` (`bundled`); nothing else to install.

```powershell
cd D:\Codes\ishin_trainer\rust
powershell -ExecutionPolicy Bypass -File build_rust.ps1
```

The output goes to `dist_rust\`. Adjust the `vcvars64.bat` path in `cargow.bat` for your machine.

---

## Notes

- For learning and single-player offline use only; do not use it online or commercially.
- Memory editing carries risk; back up your save.
- This project is not affiliated with SEGA or RGG Studio.
