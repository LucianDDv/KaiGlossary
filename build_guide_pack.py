"""Build a standardized `guide_pack.zip` for KaiGlossary Open Edition.

Placing the resulting `guide_pack.zip` in `%LOCALAPPDATA%\\KaiGlossary\\guide_pack.zip`
(or beside `KaiGlossary_*_GitHub_Standalone.exe`) makes the Open Edition behave 1:1
with a full offline embedded build — including offline HTML walkthrough, quest steps,
trophy tips, interactive map pins, and `glossary_assets/*` media.

Three supported workflows:
  1. Existing local build folder:
       python build_guide_pack.py --source . --install
  2. Browser-saved pages (100% offline, zero network requests, zero ban risk):
       Save walkthrough pages from your browser (Ctrl+S -> Webpage, Complete)
       into ./saved_pages, then run:
       python build_guide_pack.py --from-saved-html ./saved_pages --install
  3. Gentle, polite URL fetch (single-threaded, respects robots.txt, 3-6s random
     delay per request, local resume cache, automatic 429/503 backoff, and stops
     immediately on any CAPTCHA / anti-bot challenge):
       python build_guide_pack.py --fetch-url https://... --install
"""
from __future__ import annotations

import argparse
import gzip
import hashlib
import html as html_lib
import json
import os
import random
import re
import time
import urllib.error
import urllib.parse
import urllib.request
import urllib.robotparser
import zipfile
from pathlib import Path

REQUIRED_JSON = ("glossary_stages.json", "atlas.json")
OPTIONAL_ASSETS_DIR = "glossary_assets"
USER_AGENT = "KaiGlossary-Personal-Offline-Archiver/2.10 (personal offline use; polite rate-limited)"
CHALLENGE_MARKERS = (
    "cf-browser-verification",
    "challenge-platform",
    "attention required! | cloudflare",
    "verify you are human",
    "g-recaptcha",
    "h-captcha",
    "turnstile",
)


def collect_corpus(source_dir: Path) -> str:
    parts = []
    for name in ("KaiGlossary.html", "glossary_stages.json", "atlas.json"):
        p = source_dir / name
        if p.is_file():
            parts.append(p.read_text("utf-8", errors="ignore"))
    return "\n".join(parts)


def is_bot_challenge(body: str) -> bool:
    low = body[:8192].lower()
    return any(m in low for m in CHALLENGE_MARKERS)


def polite_fetch_pages(
    start_url: str,
    cache_dir: Path,
    delay_min: float = 3.0,
    delay_max: float = 6.0,
    max_pages: int = 80,
) -> Path:
    """Politely fetch a walkthrough starting from its main page URL into a local cache.

    - Strictly single-threaded (1 request at a time).
    - Checks robots.txt first.
    - Waits a randomized human-paced delay (default 3.0-6.0s) between every network request.
    - Caches downloaded HTML in `cache_dir` so re-runs never re-hit the server.
    - Exponential backoff on HTTP 429 / 503.
    - Stops immediately without bypassing if a CAPTCHA or anti-bot challenge is encountered.
    """
    parsed = urllib.parse.urlparse(start_url)
    if parsed.scheme not in ("http", "https") or not parsed.netloc:
        raise ValueError(f"Invalid URL: {start_url}")

    origin = f"{parsed.scheme}://{parsed.netloc}"
    base_prefix = start_url.rsplit("/", 1)[0] + "/"

    # 1. Check robots.txt politely
    rp = urllib.robotparser.RobotFileParser()
    rp.set_url(f"{origin}/robots.txt")
    try:
        rp.read()
        crawl_delay = rp.crawl_delay(USER_AGENT) or rp.crawl_delay("*")
        if crawl_delay and float(crawl_delay) > delay_min:
            delay_min = float(crawl_delay)
            delay_max = max(delay_max, delay_min + 2.0)
    except Exception:
        pass

    cache_dir.mkdir(parents=True, exist_ok=True)
    queue = [start_url]
    seen: set[str] = set()
    saved_pages: list[tuple[str, str, Path]] = []

    def fetch_one(url: str) -> str:
        key = hashlib.sha256(url.encode("utf-8")).hexdigest()[:16] + ".html"
        cached = cache_dir / key
        if cached.is_file() and cached.stat().st_size > 0:
            return cached.read_text("utf-8", errors="ignore")

        if rp.default_entry and not rp.can_fetch(USER_AGENT, url):
            raise RuntimeError(f"robots.txt disallows fetching {url}; please save pages manually in your browser with --from-saved-html.")

        wait = random.uniform(delay_min, delay_max)
        if seen:
            time.sleep(wait)

        backoff = 10.0
        for attempt in range(3):
            req = urllib.request.Request(
                url,
                headers={
                    "User-Agent": USER_AGENT,
                    "Accept": "text/html,application/xhtml+xml;q=0.9,*/*;q=0.8",
                    "Accept-Language": "en-US,en;q=0.9",
                },
            )
            try:
                with urllib.request.urlopen(req, timeout=20) as resp:
                    text = resp.read().decode("utf-8", errors="ignore")
                if is_bot_challenge(text):
                    raise RuntimeError(
                        "Site returned an anti-bot / CAPTCHA challenge. Stopping immediately (never bypassed). "
                        "Use your browser (Ctrl+S -> Webpage, Complete) and run --from-saved-html instead."
                    )
                cached.write_text(text, encoding="utf-8")
                return text
            except urllib.error.HTTPError as e:
                if e.code in (429, 503) and attempt < 2:
                    retry_after = e.headers.get("Retry-After")
                    sleep_s = float(retry_after) if (retry_after and retry_after.isdigit()) else backoff
                    print(f"[polite-fetch] HTTP {e.code} on {url}; backing off {sleep_s:.0f}s...")
                    time.sleep(sleep_s)
                    backoff *= 2
                    continue
                if e.code == 403:
                    raise RuntimeError(
                        f"HTTP 403 on {url} (rate-limited or bot-protected). Stopping immediately. "
                        "Save pages in your browser (Ctrl+S -> Webpage, Complete) and run --from-saved-html."
                    ) from e
                raise
        raise RuntimeError(f"Failed to fetch {url} after retries.")

    while queue and len(saved_pages) < max_pages:
        url = queue.pop(0)
        if url in seen:
            continue
        seen.add(url)
        print(f"[polite-fetch] ({len(saved_pages) + 1}/{max_pages}) {url}")
        text = fetch_one(url)
        title_m = re.search(r"<title[^>]*>(.*?)</title>", text, re.S | re.I)
        title = html_lib.unescape(re.sub(r"\s+", " ", title_m.group(1)).strip()) if title_m else url
        key = hashlib.sha256(url.encode("utf-8")).hexdigest()[:16] + ".html"
        saved_pages.append((url, title, cache_dir / key))

        # Discover same-guide subpage links on the main index page only
        if len(saved_pages) == 1:
            for href in re.findall(r'href=["\']([^"\'#]+)["\']', text, re.I):
                full = urllib.parse.urljoin(url, href)
                if full.startswith(base_prefix) and full not in seen and full not in queue:
                    if not re.search(r"\.(png|jpg|jpeg|webp|gif|mp4|css|js|pdf)$", full, re.I):
                        queue.append(full)

    return cache_dir


def compile_saved_html_bundle(saved_dir: Path, out_html: Path, assets_out_dir: Path | None = None) -> int:
    """Compile a folder of browser-saved or cached HTML walkthrough pages into a single offline KaiGlossary.html.
    Also copies local images from browser `*_files/` subfolders into `assets_out_dir` (glossary_assets/)
    and rewrites their `src=` links so saved screenshots and maps display offline."""
    html_files = sorted(
        p for p in saved_dir.rglob("*")
        if p.is_file() and p.suffix.lower() in (".html", ".htm")
    )
    if not html_files:
        raise FileNotFoundError(f"No .html/.htm files found in {saved_dir}")

    if assets_out_dir is not None:
        assets_out_dir.mkdir(parents=True, exist_ok=True)

    pages = []
    for idx, p in enumerate(html_files):
        raw = p.read_text("utf-8", errors="ignore")
        tm = re.search(r"<title[^>]*>(.*?)</title>", raw, re.S | re.I)
        title = html_lib.unescape(re.sub(r"\s+", " ", tm.group(1)).strip()) if tm else p.stem
        bm = re.search(r"<body[^>]*>(.*?)</body>", raw, re.S | re.I)
        body = bm.group(1) if bm else raw
        body = re.sub(r"<script\b[^>]*>.*?</script>", "", body, flags=re.S | re.I)

        if assets_out_dir is not None:
            def _rewrite_img(m: re.Match) -> str:
                quote, src = m.group(1), m.group(2)
                if src.startswith(("http://", "https://", "data:", "/")):
                    return m.group(0)
                rel_path = urllib.parse.unquote(src.split("?", 1)[0].split("#", 1)[0])
                cand = (p.parent / rel_path).resolve()
                if cand.is_file() and cand.suffix.lower() in (".png", ".jpg", ".jpeg", ".webp", ".gif", ".svg"):
                    digest = hashlib.sha256(cand.read_bytes()).hexdigest()[:14] + cand.suffix.lower()
                    dst = assets_out_dir / digest
                    if not dst.exists():
                        dst.write_bytes(cand.read_bytes())
                    return f'src={quote}glossary_assets/{digest}{quote}'
                return m.group(0)
            body = re.sub(r'src=(["\'])([^"\']+)\1', _rewrite_img, body, flags=re.I)

        pages.append({"id": f"local/{idx}", "title": title, "html": body})

    pages_json = json.dumps(pages, ensure_ascii=False).replace("</", "<\\/")
    shell = f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="UTF-8"><title>Kai no Kiseki — Local Offline Guide</title>
<style>
body{{margin:0;background:#0b101b;color:#e6edf7;font-family:"Segoe UI",system-ui,sans-serif;display:flex;height:100vh;overflow:hidden}}
aside{{width:280px;background:#0e1524;border-right:1px solid #23314d;display:flex;flex-direction:column}}
header{{padding:10px 12px;border-bottom:1px solid #23314d;display:flex;gap:6px;flex-wrap:wrap}}
button,select{{background:#162033;color:#e6edf7;border:1px solid #23314d;border-radius:7px;padding:5px 9px;font-size:12px;cursor:pointer}}
button.primary{{background:#0284c7;border-color:#38bdf8;color:#fff;font-weight:600}}
#nav{{flex:1;overflow:auto;padding:8px}}
#nav a{{display:block;padding:6px 8px;border-radius:6px;color:#cbd5e1;text-decoration:none;font-size:12.5px;margin-bottom:2px}}
#nav a:hover,#nav a.active{{background:#1b2942;color:#fff}}
main{{flex:1;overflow:auto;padding:20px 28px;line-height:1.6}}
main img{{max-width:100%;height:auto}}
</style></head><body>
<aside>
  <header>
    <select id="hudStageSelect" style="width:100%"></select>
    <button id="btnOverlay" class="primary">Overlay</button>
    <button id="btnSettings">Settings</button>
    <button id="btnSync">Sync</button>
  </header>
  <div id="nav"></div>
</aside>
<main id="content"></main>
<script>
const PAGES={pages_json};
const $=id=>document.getElementById(id);
function openHub(tab='overview'){{if($('embeddedHub'))return;const f=document.createElement('iframe');f.id='embeddedHub';f.src='/overlay.html?journal=1&tab='+encodeURIComponent(tab);f.style.cssText='position:fixed;inset:0;width:100%;height:100%;border:0;z-index:99999;background:#07101aa8';document.body.appendChild(f);}}
window.addEventListener('message',e=>{{if(e.data==='journal-close')$('embeddedHub')?.remove();}});
function show(i){{const p=PAGES[i]||PAGES[0];$('content').innerHTML='<h1>'+p.title+'</h1>'+p.html;document.querySelectorAll('#nav a').forEach((a,j)=>a.classList.toggle('active',j===i));}}
$('nav').innerHTML=PAGES.map((p,i)=>`<a href="#" data-i="${{i}}">${{p.title}}</a>`).join('');
$('nav').onclick=e=>{{const a=e.target.closest('a[data-i]');if(a){{e.preventDefault();show(+a.dataset.i);}}}};
$('btnOverlay').onclick=()=>window.pywebview?.api.set_overlay_mode(true);
$('btnSettings').onclick=()=>openHub('settings');
$('btnSync').onclick=()=>window.pywebview?.api.sync_save_now();
fetch('/glossary_stages.json').then(r=>r.json()).then(st=>{{$('hudStageSelect').innerHTML=st.map((s,i)=>`<option value="${{i}}">${{s.label}}</option>`).join('');}});
show(0);
</script></body></html>"""
    out_html.write_text(shell, encoding="utf-8")
    return len(pages)


def build_pack(source_dir: Path, output: Path, from_assets: Path | None = None, prune_unused: bool = True) -> None:
    html_path = source_dir / "KaiGlossary.html"
    if not html_path.is_file():
        raise FileNotFoundError(f"Missing {html_path} — place your local KaiGlossary.html in --source or use --from-saved-html / --fetch-url")

    # Allow fallback to open JSONs if user is running directly from the GitHub repo checkout
    stages_path = source_dir / "glossary_stages.json"
    if not stages_path.is_file() and (source_dir / "glossary_stages_open.json").is_file():
        stages_path = source_dir / "glossary_stages_open.json"
    atlas_path = source_dir / "atlas.json"
    if not atlas_path.is_file() and (source_dir / "atlas_open.json").is_file():
        atlas_path = source_dir / "atlas_open.json"
    if not stages_path.is_file() or not atlas_path.is_file():
        raise FileNotFoundError("Missing glossary_stages.json / atlas.json (or *_open.json) in --source")

    stages = json.loads(stages_path.read_text("utf-8"))
    if not isinstance(stages, list) or len(stages) != 21:
        raise ValueError(f"Expected 21 stages in {stages_path.name}")
    atlas = json.loads(atlas_path.read_text("utf-8"))
    if not isinstance(atlas, dict) or "trophies" not in atlas or "records" not in atlas:
        raise ValueError(f"{atlas_path.name} must contain 'trophies' and 'records'")

    corpus = collect_corpus(source_dir) if prune_unused else ""
    tmp = output.with_suffix(".zip.tmp")
    output.parent.mkdir(parents=True, exist_ok=True)

    written_assets = 0
    pruned_assets = 0

    with zipfile.ZipFile(tmp, "w", compression=zipfile.ZIP_STORED) as z:
        html_bytes = html_path.read_bytes()
        z.writestr("KaiGlossary.html.gz", gzip.compress(html_bytes, compresslevel=9, mtime=0))
        z.write(stages_path, "glossary_stages.json")
        z.write(atlas_path, "atlas.json")

        if from_assets and from_assets.is_file():
            with zipfile.ZipFile(from_assets, "r") as src_zip:
                for info in src_zip.infolist():
                    if info.is_dir() or not info.filename.startswith(f"{OPTIONAL_ASSETS_DIR}/"):
                        continue
                    fname = Path(info.filename).name
                    if prune_unused and fname not in corpus:
                        pruned_assets += 1
                        continue
                    z.writestr(info.filename, src_zip.read(info.filename))
                    written_assets += 1
        else:
            assets_dir = source_dir / OPTIONAL_ASSETS_DIR
            if assets_dir.is_dir():
                for p in sorted(assets_dir.rglob("*")):
                    if not p.is_file():
                        continue
                    rel = f"{OPTIONAL_ASSETS_DIR}/{p.relative_to(assets_dir).as_posix()}"
                    if prune_unused and p.name not in corpus:
                        pruned_assets += 1
                        continue
                    z.write(p, rel)
                    written_assets += 1

    with zipfile.ZipFile(tmp, "r") as z:
        bad = z.testzip()
        if bad is not None:
            raise RuntimeError(f"Corrupted ZIP entry: {bad}")
        assert gzip.decompress(z.read("KaiGlossary.html.gz")) == html_bytes
        assert len(json.loads(z.read("glossary_stages.json"))) == 21
        assert len(json.loads(z.read("atlas.json")).get("trophies", [])) == 53

    tmp.replace(output)
    size_mb = output.stat().st_size / (1024 * 1024)
    print(f"[guide_pack] Created {output} ({size_mb:.2f} MB | {written_assets} assets packed, {pruned_assets} unreferenced pruned)")


def main() -> None:
    ap = argparse.ArgumentParser(description="Build a standardized guide_pack.zip for KaiGlossary Open Edition.")
    ap.add_argument("--source", type=Path, default=Path("."), help="Folder containing KaiGlossary.html, glossary_stages.json, atlas.json, and optional glossary_assets/")
    ap.add_argument("--from-saved-html", type=Path, default=None, help="Compile browser-saved HTML pages (Ctrl+S -> Webpage, Complete) into KaiGlossary.html offline (zero network requests)")
    ap.add_argument("--fetch-url", type=str, default=None, help="Politely fetch a walkthrough from its main URL (single-threaded, robots.txt, 3-6s random delay, stops on CAPTCHA/403)")
    ap.add_argument("--delay-min", type=float, default=3.0, help="Minimum polite delay in seconds between requests for --fetch-url (default: 3.0)")
    ap.add_argument("--delay-max", type=float, default=6.0, help="Maximum polite delay in seconds between requests for --fetch-url (default: 6.0)")
    ap.add_argument("--max-pages", type=int, default=80, help="Maximum pages to fetch in --fetch-url mode (default: 80)")
    ap.add_argument("--from-assets", type=Path, default=None, help="Optional existing assets.zip to copy already-compressed glossary_assets/* from")
    ap.add_argument("--output", type=Path, default=Path("guide_pack.zip"), help="Output path for guide_pack.zip")
    ap.add_argument("--install", action="store_true", help="Write directly to %%LOCALAPPDATA%%\\KaiGlossary\\guide_pack.zip")
    ap.add_argument("--no-prune", action="store_true", help="Keep all files in glossary_assets/ even if unreferenced")
    args = ap.parse_args()

    source_dir = args.source.resolve()
    if args.fetch_url:
        cache_dir = source_dir / ".guide_cache"
        polite_fetch_pages(args.fetch_url, cache_dir, delay_min=args.delay_min, delay_max=args.delay_max, max_pages=args.max_pages)
        count = compile_saved_html_bundle(cache_dir, source_dir / "KaiGlossary.html", source_dir / OPTIONAL_ASSETS_DIR)
        print(f"[guide_pack] Compiled {count} cached pages into {source_dir / 'KaiGlossary.html'}")
    elif args.from_saved_html:
        count = compile_saved_html_bundle(args.from_saved_html.resolve(), source_dir / "KaiGlossary.html", source_dir / OPTIONAL_ASSETS_DIR)
        print(f"[guide_pack] Compiled {count} browser-saved pages into {source_dir / 'KaiGlossary.html'}")

    out = args.output
    if args.install:
        local_app = Path(os.environ.get("LOCALAPPDATA", Path.home() / "AppData/Local"))
        out = local_app / "KaiGlossary" / "guide_pack.zip"

    build_pack(source_dir, out.resolve(), args.from_assets.resolve() if args.from_assets else None, prune_unused=not args.no_prune)


if __name__ == "__main__":
    main()
