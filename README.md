# KaiGlossary — *Kai no Kiseki* Companion & Modular HUD Overlay

A lightweight (~2 MB), standalone native Rust + WebView2 companion app and transparent in-game HUD overlay for ***The Legend of Heroes: Kai no Kiseki — Farewell, O Zemuria*** (*Trails beyond the Horizon*), featuring real-time read-only `user.dat` save synchronization, chapter-by-chapter completion checklists, 28/28 Fish + Rank A tracking, trophy progress, and a built-in Walkthrough URL Reader.

> **AI Disclosure:** This project was **100% written with AI** (**Antigravity** / Google DeepMind), directed and tested by [LucianDDv](https://github.com/LucianDDv).
>
> **Copyright & Attribution Notice:** To respect walkthrough authors' copyright, this repository and its public release executables **do not bundle** third-party walkthrough prose, screenshots, maps, or videos. Instead, you can open any walkthrough directly from its main page URL inside the built-in Walkthrough Reader (supporting the original authors' pages directly), or optionally build your own local `guide_pack.zip` for offline use.

---

## Features

- **Real-Time Read-Only Save Sync (`user.dat`)**
  - Watches your Falcom save folder (strictly read-only — never modifies game saves), detects the newest save by timestamp, validates CRC32 & file size, and auto-detects your current chapter across all 21 segments.
  - Syncs **Treasure Chests (187)**, **Battle Notes / Enemies (336 + 29 EXTRA)**, **4SPG & Topic Quests (49)**, **Gourmet Dishes (191)**, **Recipes (42)**, **Gifts (61)**, **Holo Cores (33)**, **Arts Drivers (37)**, **optional Arts Plugins (59, off by default in Settings)**, **Newspapers (10) & Movie Brochures (12)**, **Fishing Notes (28/28 Caught + 28/28 Rank A)**, and **53 Trophies / 298 In-Game Records**.
  - Atomic progress persistence, per-profile save backups, one-click **Open Save / Profiles / Data Folder** buttons in Settings, and a 5-minute background scenario-flag bit-diff logger (`event_flag_diffs.log`).
- **Modular Borderless HUD Overlay (`F9` / `F10`)**
  - Draggable, resizable, per-panel-opacity floating HUD panels (**Toolbar**, **Trophies**, **Fish**, **Missables**, **Chests**, **Quests**, **Exchange**, and **Enemies**) rendered over borderless windowed gameplay via Win32 DWM transparency.
  - **`F9`**: Toggle click-through lock (interact with checklists vs. pass clicks through to the game).
  - **`F10`**: Show or hide the HUD overlay instantly.
  - **Per-Segment Fish Panel**: Pins fish catchable in the current chapter at the top with area & fishing spot names, max rank tags, caught checkboxes, and gold **Rank A** checkboxes.
- **Built-in Walkthrough URL Reader**
  - Paste any walkthrough's main page URL (such as the Neoseeker *Kai no Kiseki* walkthrough) to open it in a dedicated native WebView2 reader window alongside the HUD overlay.
  - Remembers your saved walkthrough URL across sessions.
- **Multi-Profile & Portable / AppData Support**
  - Choose between **AppData** (`%LOCALAPPDATA%\KaiGlossary\`) or **Portable** (beside the `.exe`) storage on first launch.
  - Up to 12 independent profiles with New Game+ support, separate manual vs. save-synced checkboxes, and optional **Discord Rich Presence**.
- **Single-File Standalone Binary (~2 MB)**
  - Statically linked MSVC runtime & WebView2 loader — zero sidecar DLLs, no installation required.

---

## Quick Start

1. Download the latest **`KaiGlossary_v*_GitHub_Standalone.exe`** from [Releases](https://github.com/LucianDDv/KaiGlossary/releases).
2. Run the executable and choose **AppData** or **Portable** storage on first launch.
3. Paste the main walkthrough URL (for example, Neoseeker's *Kai no Kiseki* walkthrough) and click **Open Walkthrough** to read it in the built-in reader.
4. Click **Sync Save** to load progress from your newest `user.dat`, then click **Overlay Mode** while playing in borderless windowed mode.

### Optional Local Offline Guide Pack (`guide_pack.zip`)

To make the Open Edition a **1:1 match** with a full offline embedded build using your own local walkthrough copy, use the included [**`build_guide_pack.py`**](build_guide_pack.py) script:

1. **Method A — Browser-Saved Pages (Recommended, 100% offline / zero ban risk):**
   Save the walkthrough pages you want in your browser (`Ctrl+S` → *Webpage, Complete*) into a folder (e.g. `./saved_pages`), then run:
   ```bash
   python build_guide_pack.py --from-saved-html ./saved_pages --install
   ```
   Local images from browser `*_files/` subfolders are automatically copied into `glossary_assets/` inside `guide_pack.zip` so screenshots and maps render offline.

2. **Method B — Polite Rate-Limited URL Fetch (Gentle mode):**
   Strictly single-threaded, respects `robots.txt`, waits a randomized **3–6 second** delay between requests, caches pages locally in `.guide_cache/` so re-runs never re-hit the server, backs off automatically on `429`/`503`, and stops immediately if a CAPTCHA or bot check appears. *(Note: Cloudflare/anti-bot-protected sites such as Neoseeker return HTTP 403 to automated HTTP clients — for those sites, use **Method A** or the built-in **Walkthrough URL Reader**.)*
   ```bash
   python build_guide_pack.py --fetch-url https://www.neoseeker.com/the-legend-of-heroes-kai-no-kiseki/walkthrough --install
   ```

3. **Method C — Existing Local Files (`KaiGlossary.html`, `glossary_stages.json`, `atlas.json`, `glossary_assets/`):**
   ```bash
   python build_guide_pack.py --source . --output guide_pack.zip
   # Or install directly into %LOCALAPPDATA%\KaiGlossary\guide_pack.zip:
   python build_guide_pack.py --source . --install
   ```

Place `guide_pack.zip` in `%LOCALAPPDATA%\KaiGlossary\guide_pack.zip` or beside the executable and restart — `AssetStore` overlays it automatically at runtime with zero recompilation.

---

## Building from Source

Requirements: Rust (`x86_64-pc-windows-msvc` target) and Python 3.10+.

```bash
python build_github_release.py
```

The script packs the copyright-clean open assets, runs the Rust unit & regression test suite, builds the statically linked standalone executable, and verifies both the main window and HUD overlay via `--self-test`.

---

## Credits & Disclaimer

- **AI Agent:** Built 100% with **Antigravity** (Google DeepMind).
- **Project Direction & Testing:** [LucianDDv](https://github.com/LucianDDv).
- **Recommended Walkthrough Authors:** **BlazingMeat** & **Zoelius** on [Neoseeker](https://www.neoseeker.com/the-legend-of-heroes-kai-no-kiseki/walkthrough).
- *The Legend of Heroes: Kai no Kiseki* / *Trails beyond the Horizon* and all related trademarks are the property of **Nihon Falcom Corporation**. This is an unofficial, non-commercial fan companion tool.
