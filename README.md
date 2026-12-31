# KaiGlossary — *Kai no Kiseki* Companion & Modular HUD Overlay

A lightweight, standalone native Rust + WebView2 companion app and transparent in-game HUD overlay for ***The Legend of Heroes: Kai no Kiseki — Farewell, O Zemuria*** (*Trails beyond the Horizon*), featuring real-time `user.dat` save synchronization, chapter-by-chapter completion checklists, 28/28 Fish + Rank A tracking, trophy progress, and a built-in Walkthrough URL Reader.

> **AI Disclosure:** This project was **100% written with AI** (directed and tested by [LucianDDv](https://github.com/LucianDDv)).
>
> **Copyright & Attribution Notice:** To respect walkthrough authors' copyright, this repository and its public release executable **do not bundle** third-party walkthrough prose, screenshots, maps, or videos. Instead, you can load any walkthrough directly from its main page URL inside the built-in Walkthrough Reader (supporting the original authors' pages directly), or optionally supply your own personal local `guide_pack.zip`.

---

## Features

- **Real-Time Save Sync (`user.dat`)**
  - Automatically watches your Falcom save folder (strictly read-only — never modifies game saves) and detects the newest save by timestamp.
  - Syncs **Treasure Chests (187)**, **Battle Notes / Enemies (336 + EXTRA)**, **4SPG & Topic Quests**, **Gourmet Dishes**, **Books & Movies**, **Fishing Notes (28/28 Caught + 28/28 Rank A)**, and **53 Trophies / 298 In-Game Records**.
  - CRC & size validation with atomic progress persistence and per-profile save backups.
- **Modular Borderless HUD Overlay (`F9` / `F10`)**
  - 7 draggable, resizable, per-panel-opacity floating HUD panels rendered over borderless-windowed gameplay via Win32 DWM transparency.
  - **`F9`**: Toggle click-through lock (interact with checklists vs. pass clicks to the game).
  - **`F10`**: Show / hide the entire HUD overlay instantly.
  - **Per-Segment Fish Panel**: Pins fish catchable in the current chapter at the top with fishing spot names, max rank tags, caught checkboxes, and gold **Rank A** checkboxes.
- **Built-in Walkthrough URL Reader**
  - Paste any walkthrough's main page URL (e.g. the Neoseeker *Kai no Kiseki* walkthrough) to open it in a dedicated native WebView2 reader window alongside the HUD overlay.
  - Remembers your chosen walkthrough URL across sessions.
- **Multi-Profile & Portable / AppData Support**
  - Choose between **AppData** (`%LOCALAPPDATA%\KaiGlossary\`) or **Portable** (beside the `.exe`) storage on first launch.
  - Up to 12 independent profiles with New Game+ support, manual vs. save-synced checkbox separation, and optional **Discord Rich Presence**.
- **Single-File Standalone Binary (~2 MB)**
  - Statically linked MSVC runtime & WebView2 loader — zero sidecar DLLs, no installation required.

---

## Quick Start

1. Download **`KaiGlossary_v2.10.0_GitHub_Standalone.exe`** from [Releases](../../releases).
2. Run the executable and choose **AppData** or **Portable** storage on first launch.
3. Paste the main walkthrough URL (e.g., Neoseeker's *Kai no Kiseki* Walkthrough) and click **Open Walkthrough** to read it in the built-in reader.
4. Click **Sync Save** to load progress from your newest `user.dat`, and click **Overlay Mode** while playing in borderless windowed mode.

### Optional Local Offline Guide Pack (`guide_pack.zip`)

To make the Open Edition a **1:1 match** with a full offline embedded build using your own local walkthrough copy, use the included [**`build_guide_pack.py`**](build_guide_pack.py) script (also works directly from a clone of this repo):

1. **Method A — Browser-Saved Pages (Recommended, 100% offline / zero ban risk):**
   Save the walkthrough pages you want in your browser (`Ctrl+S` → *Webpage, Complete*) into a folder (e.g. `./saved_pages`), then run:
   ```bash
   python build_guide_pack.py --from-saved-html ./saved_pages --install
   ```

2. **Method B — Polite Rate-Limited URL Fetch (Gentle mode):**
   Strictly single-threaded, respects `robots.txt`, waits a randomized **3–6 second** delay between every request, caches pages locally in `.guide_cache/` so re-runs never re-hit the server, backs off automatically on `429`/`503`, and stops immediately if a CAPTCHA or bot check appears:
   ```bash
   python build_guide_pack.py --fetch-url https://www.neoseeker.com/the-legend-of-heroes-kai-no-kiseki/walkthrough --install
   ```

3. **Method C — Existing Local Files (`KaiGlossary.html`, `glossary_stages.json`, `atlas.json`, `glossary_assets/`):**
   ```bash
   python build_guide_pack.py --source . --output guide_pack.zip
   # Or install directly into %LOCALAPPDATA%\KaiGlossary\guide_pack.zip:
   python build_guide_pack.py --source . --install
   ```

Place `guide_pack.zip` in `%LOCALAPPDATA%\KaiGlossary\guide_pack.zip` or beside `KaiGlossary_v2.10.1_GitHub_Standalone.exe` and restart — `AssetStore` automatically overlays it at runtime with zero recompilation.

---

## Building from Source

Requirements: Rust (`x86_64-pc-windows-msvc` target) and Python 3.10+.

```bash
python build_github_release.py
```

The script packs the copyright-clean open assets, runs Rust unit tests, builds the statically linked standalone executable, and verifies both the main window and HUD overlay via `--self-test`.

---

## Credits & Disclaimer

- **AI Agent:** Built 100% with **Antigravity** (Google DeepMind).
- **Project Direction & Testing:** [LucianDDv](https://github.com/LucianDDv).
- **Recommended Walkthrough Authors:** **BlazingMeat** & **Zoelius** on [Neoseeker](https://www.neoseeker.com/the-legend-of-heroes-kai-no-kiseki/walkthrough).
- *The Legend of Heroes: Kai no Kiseki* / *Trails beyond the Horizon* and all related trademarks are the property of **Nihon Falcom Corporation**. This is an unofficial, non-commercial fan companion tool.
