/// Self-contained HTML/CSS/JS for the GPU-accelerated transparent 7-panel Modular In-Game Overlay HUD.
/// Runs inside a frameless, transparent, WS_EX_NOACTIVATE WebView2 window with zero thread deadlocks.
pub const OVERLAY_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Kai no Kiseki — Modular HUD Overlay</title>
<style>
:root{
  --bg:rgba(18,23,32,.92);--bg2:rgba(26,33,48,.96);--border:#2d3a50;
  --accent:#5aa9ff;--green:#5ad4a0;--gold:#f5c556;--text:#e6ecf5;--muted:#90a0b8;
  --fs:12px;--alpha:0.92;
}
*{box-sizing:border-box;user-select:none}
input,select{user-select:text;color:#e5edf8;background:#1a2130;border:1px solid #485773;border-radius:4px;padding:4px}input[type=number]{width:60px}
html,body{margin:0;padding:0;width:100vw;height:100vh;overflow:hidden;background:transparent !important;font-family:"Segoe UI",system-ui,sans-serif;color:var(--text);font-size:var(--fs)}
.panel{
  position:fixed;display:flex;flex-direction:column;background:rgba(18,23,32,var(--alpha));
  border:1px solid var(--accent);border-radius:7px;overflow:hidden;box-shadow:0 8px 28px rgba(0,0,0,.55);
  min-width:210px;min-height:90px;
}
body.locked .panel{border-color:var(--border)}
.phdr{
  display:flex;align-items:center;gap:6px;padding:4px 8px;background:rgba(26,33,48,var(--alpha));
  border-bottom:1px solid var(--border);cursor:move;flex-shrink:0;font-weight:700;font-size:12px;
}
.phdr .title{flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.pbody{flex:1;overflow-y:auto;padding:5px 7px;font-size:var(--fs)}
.pbody::-webkit-scrollbar{width:6px}
.pbody::-webkit-scrollbar-thumb{background:#334155;border-radius:3px}
.btn{background:#1a2130;color:var(--text);border:1px solid var(--border);border-radius:4px;padding:2px 7px;font-size:11px;font-weight:700;cursor:pointer}
.btn:hover{border-color:var(--accent)}
.btn-accent{background:var(--accent);color:#fff;border-color:var(--accent)}
.btn-green{background:#1f5e45;color:#fff;border-color:#1f5e45}
.btn-x{background:transparent;border:none;color:var(--muted);font-weight:700;cursor:pointer;padding:0 4px}
.btn-x:hover{color:#fff;background:#c94040;border-radius:3px}
.pill{padding:2px 6px;border-radius:4px;font-size:11px;font-weight:700;cursor:pointer;border:none;background:#1a2130;color:var(--muted)}
.pill.on{background:var(--accent);color:#fff}
.row{display:flex;align-items:flex-start;gap:6px;padding:3px 2px;border-bottom:1px solid rgba(255,255,255,.04)}
.row.done .rt{text-decoration:line-through;color:var(--muted) !important;opacity:.65}
.row.done .rs{text-decoration:line-through;opacity:.55}
.row input[type=checkbox]{margin-top:2px;accent-color:var(--accent);cursor:pointer;flex-shrink:0}
.row img.ico{width:18px;height:18px;object-fit:contain;flex-shrink:0;margin-top:1px}
.rm{flex:1;min-width:0;cursor:pointer}
.rt{font-weight:700;line-height:1.25;word-break:break-word}
.rs{font-size:calc(var(--fs) - 1px);color:var(--muted);line-height:1.25;word-break:break-word}
.qcard{background:rgba(26,33,48,.75);border-radius:5px;padding:5px 7px;margin-bottom:5px}
.qchoice{background:#2b2412;color:var(--gold);font-weight:700;padding:2px 6px;border-radius:3px;margin-top:3px}
.grip{position:absolute;right:0;bottom:0;width:14px;height:14px;cursor:nwse-resize;color:var(--muted);font-size:10px;display:flex;align-items:flex-end;justify-content:flex-end;padding:1px}
.cat-quartz{color:#d8dee9}.cat-weapon{color:#e07a2f}.cat-holo{color:#56d4e6}.cat-plugin{color:#a78bfa}
.cat-gear{color:#eab308}.cat-quest{color:#60a5fa}.cat-gourmet{color:#4ade80}.cat-gift{color:#f472b6}
.cat-consumable{color:#cbd5e1}.cat-other{color:#e6ecf5}
.map-box{background:rgba(13,17,24,.88);padding:4px 6px;border-bottom:1px solid var(--border);flex-shrink:0}
.map-thumb{width:100%;max-height:120px;object-fit:contain;cursor:zoom-in;display:block;margin-top:4px;border-radius:3px}
.modal-bg{position:fixed;inset:0;display:none;align-items:center;justify-content:center;background:rgba(5,8,14,.55);z-index:9999}
.modal{max-height:92vh;overflow:auto;pointer-events:auto;background:#121720;border:2px solid var(--accent);border-radius:9px;padding:14px 16px;min-width:360px;max-width:92vw;box-shadow:0 16px 48px rgba(0,0,0,.75);opacity:1 !important}
#panel-top{min-height:42px;flex-direction:row;align-items:center;padding:4px 8px;gap:6px}
.sync-banner{background:rgba(26,33,48,.9);color:var(--accent);font-weight:700;padding:4px 6px;border-radius:4px;margin-bottom:5px;font-size:calc(var(--fs) - 1px);line-height:1.3}
.sync-warn{background:rgba(92,58,14,.92);color:#fde68a;font-weight:700;padding:3px 6px;border-radius:4px;margin-bottom:5px;font-size:calc(var(--fs) - 1px)}
.auto-tag{font-size:10px;color:var(--accent);font-weight:700;margin-left:4px}
body:not(.show-save-tag) .auto-tag{display:none}
#toast{position:fixed;bottom:18px;left:50%;transform:translateX(-50%) translateY(16px);background:rgba(18,23,32,.96);border:1px solid var(--green);color:var(--text);padding:6px 14px;border-radius:6px;font-size:12px;font-weight:700;box-shadow:0 8px 24px rgba(0,0,0,.65);opacity:0;pointer-events:none;transition:opacity .2s,transform .2s;z-index:10000;max-width:80vw;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
#toast.show{opacity:1;transform:translateX(-50%) translateY(0)}
#toast.warn{border-color:var(--gold);color:#fde68a}
#toast.err{border-color:#f87171;color:#fecaca}
</style>
<link rel="stylesheet" href="/hub.css"></head>
<body>
<!-- 1. Top Stage Bar -->
<div class="panel" id="panel-top" data-key="top">
  <button class="btn" id="btnPrev">&#9664;</button>
  <span id="lblStage" style="font-weight:700;white-space:nowrap;cursor:move"></span>
  <button class="btn" id="btnNext">&#9654;</button>
  <span id="lblMode" style="background:#1a2130;color:var(--accent);padding:2px 6px;border-radius:4px;font-size:11px;font-weight:700">ACTIVE (F9: Lock • F10: Hide)</span>
  <div id="pills" style="display:flex;gap:2px"></div>
  <span id="lblCounts" style="margin-left:auto;color:var(--gold);font-weight:700;font-size:11px;white-space:nowrap"></span>
  <button class="btn" id="btnProf" title="Switch Profile">&#128100; Main</button>
  <button class="btn" id="btnMode">Mode</button>
  <button class="btn btn-green" id="btnSync">Sync Save</button>
  <button class="btn" id="btnSet">&#9881; Settings</button>
  <button class="btn btn-accent" id="btnFull">Full Glossary</button>
</div>

<!-- 2. Top-Left Trophy & Live Save Sync -->
<div class="panel" id="panel-trophy" data-key="trophy">
  <div class="phdr"><span class="title" style="color:var(--gold)">&#127942; Next Trophy Milestone</span><button class="btn-x" data-hide="trophy">&times;</button></div>
  <div class="pbody" id="body-trophy"></div>
  <div class="grip" data-resize="trophy">&#9698;</div>
</div>

<!-- 3. Left Missables -->
<div class="panel" id="panel-left" data-key="left">
  <div class="phdr"><span class="title" id="hdr-left" style="color:var(--green)">Missables &amp; Items</span><label style="font-size:11px;color:var(--muted);cursor:pointer"><input type="checkbox" id="chkHide"> Hide done</label><button class="btn-x" data-hide="left">&times;</button></div>
  <div class="pbody" id="body-left"></div>
  <div class="grip" data-resize="left">&#9698;</div>
</div>

<!-- 4. Right Chests + Map -->
<div class="panel" id="panel-right" data-key="right">
  <div class="phdr"><span class="title" id="hdr-right" style="color:var(--gold)">Treasure Chests</span><button class="btn-x" data-hide="right">&times;</button></div>
  <div class="map-box">
    <div style="display:flex;align-items:center;gap:4px">
      <button class="btn" id="mapPrev">&#9664;</button>
      <span id="mapTitle" style="flex:1;color:var(--accent);font-size:11px;font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">No map</span>
      <button class="btn" id="mapNext">&#9654;</button>
      <button class="btn btn-accent" id="mapZoom">Zoom</button>
    </div>
    <img id="mapThumb" class="map-thumb" style="display:none">
  </div>
  <div class="pbody" id="body-right"></div>
  <div class="grip" data-resize="right">&#9698;</div>
</div>

<!-- 5. Bottom Quests -->
<div class="panel" id="panel-bot" data-key="bot">
  <div class="phdr"><span class="title" id="hdr-bot" style="color:#c39bff">Quests &amp; Dialogue Choices</span><button class="btn-x" data-hide="bot">&times;</button></div>
  <div class="pbody" id="body-bot"></div>
  <div class="grip" data-resize="bot">&#9698;</div>
</div>

<!-- 6. Exchange Items -->
<div class="panel" id="panel-exchange" data-key="exchange">
  <div class="phdr"><span class="title" id="hdr-exchange" style="color:#ff9f5a">Exchange Items</span><button class="btn-x" data-hide="exchange">&times;</button></div>
  <div class="pbody" id="body-exchange"></div>
  <div class="grip" data-resize="exchange">&#9698;</div>
</div>

<!-- 7. Enemies -->
<div class="panel" id="panel-enemies" data-key="enemies">
  <div class="phdr"><span class="title" id="hdr-enemies" style="color:#f87171">Enemies (Battle Notes)</span><button class="btn-x" data-hide="enemies">&times;</button></div>
  <div class="pbody" id="body-enemies"></div>
  <div class="grip" data-resize="enemies">&#9698;</div>
</div>

<!-- 8. Fish Caught -->
<div class="panel" id="panel-fish" data-key="fish">
  <div class="phdr"><span class="title" id="hdr-fish" style="color:#56d4e6">&#128031; Fish Caught</span><button class="btn-x" data-hide="fish">&times;</button></div>
  <div class="pbody" id="body-fish"></div>
  <div class="grip" data-resize="fish">&#9698;</div>
</div>

<!-- Map Zoom Modal -->
<div class="modal-bg" id="mapModal">
  <div class="modal" style="max-width:94vw;max-height:92vh;display:flex;flex-direction:column">
    <div style="display:flex;align-items:center;gap:8px;margin-bottom:8px;flex-wrap:wrap">
      <button class="btn" id="mzPrev">&#9664;</button>
      <strong id="mzTitle" style="flex:1;min-width:160px;color:var(--accent)"></strong>
      <select id="mzPicker" style="max-width:260px"></select>
      <label style="display:flex;align-items:center;gap:4px;font-size:12px;cursor:pointer;white-space:nowrap"><input id="mapAllChapters" type="checkbox"> <span id="mapAllLbl">All maps</span></label>
      <button class="btn" id="mzNext">&#9654;</button>
      <button class="btn" id="mzClose" style="background:#c94040;color:#fff;border:none">&times; Close</button>
    </div>
    <div id="mapTools"><select id="pinFilter"></select><label><input id="pinHide" type="checkbox"> <span id="ph">Скрыть готовые</span></label>
<button class="btn" id="mapFit">1:1</button><button class="btn" id="pinReset">Сброс</button>
<label><input id="pinAdd" type="checkbox"> <span id="pa">Добавить</span></label>
<select id="pinTarget"></select><select id="pinKind"><option value="note">Заметка</option><option value="shop">Магазин</option><option value="chests">Сундук</option><option value="quests">Задание</option><option value="enemies">Враг</option></select><input id="pinLabel" maxlength="160" placeholder="Текст"></div>
<div id="mapView"><div id="mapPlane"><img draggable="false" id="mzImg"><div id="pinLayer"></div></div></div><div id="pinInfo"></div>
  </div>
</div>

<dialog id="hub"><aside><b>KaiGlossary</b><span id="journalName"></span><nav id="journalNav"></nav></aside><main><header><h2 id="journalTitle"></h2><button class="action" data-cmd="close" aria-label="Close">✕</button></header><div id="journalTools"></div><div id="notice"></div><div id="journalBody"></div></main></dialog>
<div id="toast"></div>

<script>
const $ = id => document.getElementById(id);
let STAGES = [];
let PROG = { stageIdx:0, checked:{}, autoChecked:{}, positions:{}, sizes:{}, hiddenPanels:{}, fontSize:10, syncIntervalMin:10, autoSwitchStage:true, opacity:0.92, hideDone:false };
let SNAP = null;
let MAP_IDX = 0;
let MODAL_MAP_IDX = 0;
let SAVE_TIMER = null;
let SYNC_TIMER = null;
let TOAST_TIMER = null;

function esc(s){ return String(s||'').replace(/[&<>"]/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c])); }
function isDone(id){return !!(PROG.checked?.[id] ?? PROG.autoChecked?.[id]);}
function isAutoSynced(id){return !!PROG.autoChecked?.[id] && PROG.checked?.[id]===undefined;}
function reachedStage(){return Math.max(PROG.stageIdx || 0, PROG.unlocked || 0);}
function isAutoDone(it, stIdx){return !!it.auto && stIdx <= reachedStage();}
function showToast(msg, kind){
  const el = $('toast');
  if (!el || !msg) return;
  if(opened()){$('notice').textContent=msg;return}
  if(opt().duration===0&&!kind)return;
  el.textContent = msg;
  el.className = 'show' + (kind ? ' ' + kind : '');
  clearTimeout(TOAST_TIMER);
  TOAST_TIMER = setTimeout(() => { el.className = ''; }, kind === 'err' || kind === 'warn' ? 5000 : (opt().duration??4)*1000);
}
function defaultLayout(){
  const sw = window.innerWidth, sh = window.innerHeight;
  const sideW = Math.min(320, Math.max(250, Math.floor(sw/6)));
  const sideH = Math.min(460, Math.max(130,sh - 443));
  const topW = Math.min(1210, sw - 40);
  const botW = Math.min(760, Math.max(440, sw - 2*sideW - 60));
  const botH = Math.min(220, Math.max(150, Math.floor(sh/5)));
  const sideY = 218;
  return {
    top:      [Math.max(10, Math.floor((sw-topW)/2)), 10, topW, 44],
    trophy:   [14, 74, Math.min(315, sideW), 136],
    fish:     [Math.max(14, sw - Math.min(315, sideW) - 14), 74, Math.min(315, sideW), 136],
    left:     [14, sideY, sideW, sideH],
    right:    [Math.max(14, sw-sideW-14), sideY, sideW, sideH],
    bot:      [Math.max(14, Math.floor((sw-botW)/2)), Math.max(72, sh-botH-14), botW, botH],
    exchange: [14, Math.min(sh-195, sideY+sideH+10), sideW, 185],
    enemies:  [Math.max(14, sw-sideW-14), Math.min(sh-205, sideY+sideH+10), sideW, 195],
  };
}
function applyLayout(){
  const defs = defaultLayout();
  for (const [k, d] of Object.entries(defs)){
    const el = $('panel-' + k);
    if (!el) continue;
    const pos = PROG.positions && PROG.positions[k] ? PROG.positions[k] : [d[0], d[1]];
    const sz = PROG.sizes && PROG.sizes[k] ? PROG.sizes[k] : [d[2], d[3]];
    el.style.left = Math.max(0,Math.min(innerWidth-Math.min(sz[0],innerWidth),pos[0])) + 'px';
    el.style.top = Math.max(0,Math.min(innerHeight-48,pos[1])) + 'px';
    el.style.width = Math.min(innerWidth,sz[0]) + 'px';
    if (k !== 'top') el.style.height = Math.min(innerHeight-parseInt(el.style.top),sz[1]) + 'px';
  }
}
let tail=Promise.resolve(), revision=0, activeKeys, syncing=false;
function post(path,data={}){
  const body=JSON.stringify(data);
  const task=tail.then(async()=>{
    const r=await fetch('/api/'+path,{method:'POST',body});
    const result=await r.json();
    if(!r.ok||!result.ok)throw Error(result.msg||'Request failed');
    return result;
  });
  tail=task.catch(async e=>{
    showToast(e.message,'err');
    if(path!=='sync' && path!=='slots'){
      try{PROG=await (await fetch('/api/progress')).json();applyLayout();applyTheme();render()}catch(_){}
    }
  });
  return task;
}
function flush(){
  if(!SAVE_TIMER)return tail;
  clearTimeout(SAVE_TIMER);SAVE_TIMER=null;
  remapLayout();
  const {positions,sizes,hiddenPanels,fontSize,opacity,hideDone,syncIntervalMin,autoSwitchStage,stageIdx}=PROG;
  return post('progress',{options:opt(),positions,sizes,hiddenPanels,fontSize,opacity,hideDone,syncIntervalMin,autoSwitchStage,stageIdx});
}
function queueSave(){
  revision++;
  clearTimeout(SAVE_TIMER);
  SAVE_TIMER=setTimeout(flush,150);
}
window.addEventListener('resize',()=>{if(catalog&&layoutKey){adaptLayout();transformMap()}});
window.addEventListener('pagehide',flush);
function applyTheme(){
  const fs = Math.max(8, Math.min(15, PROG.fontSize || 10));
  document.documentElement.style.setProperty('--fs', (fs + 2) + 'px');
  const op = Math.max(0, Math.min(1, typeof PROG.opacity === 'number' ? PROG.opacity : 0.92));
  document.documentElement.style.setProperty('--alpha', op.toFixed(2));
  for(const name of panelNames)$('panel-'+name).style.setProperty('--alpha',opt().alpha?.[name]??op);
  document.body.classList.toggle('show-save-tag', !!opt().showSaveTag);
  $('chkHide').checked = !!PROG.hideDone;
}
function applyVisibility(){
  const st = STAGES[PROG.stageIdx] || {};
  const hp = PROG.hiddenPanels || {};
  const map = { trophy:true, fish:true, left:true, right:true, bot:true, exchange:(st.exchange||[]).length>0, enemies:(st.enemies||[]).length>0 };
  for (const [k, has] of Object.entries(map)){
    const el = $('panel-' + k);
    if (el) el.style.display = (!hp[k] && has) ? 'flex' : 'none';
  }
  const pills = $('pills');
  pills.innerHTML = '';
  for (const [k, lbl] of [['trophy','T'],['fish','F'],['left','I'],['right','C'],['bot','Q'],['exchange','X'],['enemies','E']]){
    const b = document.createElement('button');
    b.className = 'pill' + (!hp[k] ? ' on' : '');
    b.textContent = lbl;
    b.onclick = () => { hp[k] = !hp[k]; PROG.hiddenPanels = hp; queueSave(); applyVisibility(); };
    pills.appendChild(b);
  }
}
function toggleCheck(id,reset=false){
  revision++;
  const target=!isDone(id);
  const value=reset || target===!!PROG.autoChecked[id]?null:target;
  if(value===null)delete PROG.checked[id];else PROG.checked[id]=Number(value);
  post('check',{id,value});
  render();
}
document.addEventListener('contextmenu',e=>{
  const id=e.target.closest('[data-cid]')?.dataset.cid;
  if(id){e.preventDefault();toggleCheck(id,true)}
});
function getModalMaps(){
  if ($('mapAllChapters')?.checked) {
    return STAGES.flatMap((s, si) => (s.maps || []).map((m, mi) => ({ ...m, stageIdx: si, mapIdx: mi, stageLabel: s.label })));
  }
  const st = STAGES[PROG.stageIdx] || {};
  return (st.maps || []).map((m, mi) => ({ ...m, stageIdx: PROG.stageIdx, mapIdx: mi, stageLabel: st.label || '' }));
}
function activeModalMap(){
  const list = getModalMaps();
  if (!list.length) return null;
  if (!$('mapAllChapters')?.checked) MODAL_MAP_IDX = MAP_IDX;
  MODAL_MAP_IDX = ((MODAL_MAP_IDX % list.length) + list.length) % list.length;
  return { list, idx: MODAL_MAP_IDX, item: list[MODAL_MAP_IDX] };
}
function renderMap(){
  const st = STAGES[PROG.stageIdx] || {};
  const maps = st.maps || [];
  if (!maps.length){
    $('mapTitle').textContent = 'No map for this segment';
    $('mapThumb').style.display='none';
  } else {
    MAP_IDX = ((MAP_IDX % maps.length) + maps.length) % maps.length;
    const m = maps[MAP_IDX];
    $('mapTitle').textContent = tr('Карта ','Map ')+`${MAP_IDX+1}/${maps.length}: ${m.label}`;
    if($('mapThumb').getAttribute('src')!=='/'+m.src)$('mapThumb').src = '/' + m.src;
    $('mapThumb').style.display = 'block';
  }
  if ($('mapModal').style.display === 'flex'){
    const cur = activeModalMap();
    if (!cur) return;
    const { list, idx, item } = cur;
    const allOn = !!$('mapAllChapters')?.checked;
    $('mzTitle').textContent = allOn
      ? `${tr('Карта ','Map ')}${idx+1}/${list.length} — ${item.stageLabel}: ${item.label}`
      : `${tr('Карта ','Map ')}${idx+1}/${list.length} — ${item.label}`;
    const pk = $('mzPicker');
    if (pk) {
      const sig = allOn ? 'all:' + list.length : 'st:' + PROG.stageIdx + ':' + list.length;
      if (pk.dataset.sig !== sig) {
        pk.dataset.sig = sig;
        pk.innerHTML = list.map((x, i) => `<option value="${i}">${esc(allOn ? `${x.stageLabel} — ${x.label}` : x.label)}</option>`).join('');
      }
      pk.value = String(idx);
    }
    if($('mzImg').getAttribute('src')!=='/'+item.src)$('mzImg').src='/'+item.src;
    drawMap();
  }
}
const MOVIE_NAMES=["Sacred Journey", "Detective Scoirot", "Bravely Legends Awakening Of The Flame", "Crimson Fist", "Shinobi Punk Izayoi", "Human Game", "Cheer Star", "Mishy In Boots", "Golden Blood R 15 Ver", "Perfect Driver 2", "Gloria Dawn Of The Revolution", "Wolves Requiem"];
const FISH_LIST=[[2050,"Kasagin"],[2054,"Snow Crab"],[2051,"Sky Gill"],[2066,"Pearlglass"],[2053,"Carp"],[2057,"Azelfish"],[2060,"Cangiru"],[2058,"Rockeater"],[2061,"Pink Azelfish"],[2055,"Red Perch"],[2059,"Tiger Arowana"],[2056,"Puffer"],[2063,"Forest Gill"],[2062,"Quicksilver Carp"],[2064,"Noble Carp"],[2076,"Carmine Crab"],[2072,"Spiky Puffer"],[2067,"Gold Salmon"],[2052,"Rainbow Trout"],[2074,"Blue Marlin"],[2073,"Glutton Shark"],[2068,"Moon White"],[2070,"Marble Snakehead"],[2069,"Étincelle"],[2071,"Grand Bream"],[2065,"Misericorde"],[2075,"Northern Arowana"],[2079,"Lion King"]];
function renderTrophies(){
  const allTodos = STAGES.flatMap(s => s.todos || []);
  const allChests = STAGES.flatMap(s => s.chests || []);
  const allEn=STAGES.flatMap(s=>s.enemies.filter(e=>!e.custom&&!e.id.includes(':enx:')));
  const cnt = (arr, fn) => arr.filter(x => (!fn || fn(x)) && isDone(x.id)).length;
  const cntTodo = fn => STAGES.reduce((acc, s, si) => acc + (s.todos || []).filter(x => (!fn || fn(x)) && (isAutoDone(x, si) || isDone(x.id))).length, 0);
  const topicD = cntTodo(x => (x.ty||'').toLowerCase().includes('topic quest'));
  const q4D    = cntTodo(x => (x.ty||'').toLowerCase().includes('4spg quest'));
  const bookD  = cntTodo(x => (x.ty||'').toLowerCase().startsWith('newspaper'));
  const holoD  = cntTodo(x => (x.ty||'').toLowerCase().includes('holo core'));
  const drvD   = cntTodo(x => (x.ty||'').toLowerCase().includes('arts driver'));
  const gourD  = cntTodo(x => (x.ty||'').toLowerCase().includes('gourmet'));
  const chD    = cnt(allChests);
  const enD    = cnt(allEn);
  const fishD  = FISH_LIST.filter(([id]) => isDone('fish:' + id)).length;
  const fishAD = FISH_LIST.filter(([id]) => isDone('fishA:' + id)).length;
  const ms = [
    ['Hot Topic Solver','Bronze',topicD,9],
    
    ['SPAAACE! (Holo Cores)','Bronze',holoD,33],
    ['Gearhead (Arts Drivers)','Bronze',drvD,37],
    ['Sleuthing (4SPG Quests)','Silver',q4D,40],
    ['Chest Matters Only','Bronze',chD,187],
    ['Foodie (Gourmet)','Bronze',gourD,191],
    ['Fishing (All Fish)','Bronze',fishD,28],
    
  ];
  const flags=PROG.trophies||[];
  const movies=Array.from({length:12},(_,i)=>'movie:'+(330+i)).filter(isDone).length;
  const special=[];
  if(!flags.includes(301))special.push('Abyss Bookworm • papers '+bookD+'/10, films '+movies+'/12');
  if(!flags.includes(29))special.push('Battle-holic • '+enD+' / '+allEn.length);
  if(flags.includes(303))ms[1][2]=33;
  if(flags.includes(49))ms[2][2]=37;
  if(flags.includes(302))ms[5][2]=191;
  if(flags.includes(176))ms[6][2]=28;
  const pend = ms.filter(m => m[2] < m[3]).sort((a,b) => (a[3]-a[2]) - (b[3]-b[2]) || a[3]-b[3]);
  let html = '';
  if (SNAP){
    const mira = SNAP.mira != null ? SNAP.mira.toLocaleString() + 'M' : '';
    const fc = SNAP.fish_caught != null ? SNAP.fish_caught : fishD;
    const fa = SNAP.fish_a_rank != null ? SNAP.fish_a_rank : fishAD;
    html += `<div class="sync-banner">Auto-Sync: ${esc(SNAP.slot)}${SNAP.subtitle ? ' ('+esc(SNAP.subtitle)+')' : ''}<br>Save Totals — Chests ${SNAP.chests_opened} • Foes ${SNAP.enemies_found} • Quests ${SNAP.quests_done} • Food ${SNAP.gourmet_eaten} • Fish ${fc}/28 (A: ${fa}/28) • Recs ${SNAP.achievements_done} • ${mira}</div>`;
    if (SNAP.warning){
      html += `<div class="sync-warn">&#9888; ${esc(SNAP.warning)}</div>`;
    }
  }
  else if(PROG.lastSyncEpoch)html+='<div class="sync-banner">'+esc(PROG.lastSyncSlot)+' • '+new Date(PROG.lastSyncEpoch*1000).toLocaleString()+'</div>';
  if (pend.length){
    const [nm, rk, cur, tgt] = pend[0];
    html += `<div style="color:var(--gold);font-weight:700">${esc(nm)} (${rk})</div>`;
    html += `<div style="color:var(--green);font-weight:700;margin-bottom:4px">${cur} / ${tgt} (${tgt-cur} left)</div>`;
    for (const m of pend.slice(1)){
      html += `<div class="rs">• ${esc(m[0])}: ${m[2]}/${m[3]} (${m[3]-m[2]} left)</div>`;
    }
  } else if(!special.length){
    html += `<div style="color:var(--green);font-weight:700">All 9 tracked trophies complete!</div>`;
  }
  for(const name of special)html+='<div class="rs">'+esc(name)+'</div>';
  if(special.length)html+='<div class="rs">Awaiting game confirmation.</div>';
  html+='<details data-tk="movies"><summary style="cursor:pointer">Movie brochures ('+movies+'/12)</summary>';
  MOVIE_NAMES.forEach((name,i)=>{
    const id='movie:'+(330+i);
    html+='<label style="display:block"><input type="checkbox" data-cid="'+id+'" '+(isDone(id)?'checked':'')+'> '+esc(name)+'</label>';
  });
  html+='</details>';
  html+='<details data-tk="fish"><summary style="cursor:pointer">Fish ('+fishD+'/28 • Rank A: '+fishAD+'/28)</summary>';
  FISH_LIST.forEach(([fid,name])=>{
    const id='fish:'+fid, ida='fishA:'+fid;
    const stag=isAutoSynced(id)?' <span class="auto-tag">[Save]</span>':'';
    const d=isDone(id), da=isDone(ida);
    html+=`<div style="display:flex;align-items:center;justify-content:space-between;gap:6px;padding:1px 0"><label style="flex:1;cursor:pointer"><input type="checkbox" data-cid="${id}" ${d?'checked':''}> ${esc(name)}${stag}</label><label style="color:var(--gold);font-weight:700;cursor:pointer;white-space:nowrap" title="Rank A"><input type="checkbox" data-cid="${ida}" ${da?'checked':''}> A</label></div>`;
  });
  html+='</details>';
  const openSet=new Set(Array.from($('body-trophy').querySelectorAll('details[open]')).map(d=>d.dataset.tk));
  $('body-trophy').innerHTML=html;
  for(const d of $('body-trophy').querySelectorAll('details'))if(openSet.has(d.dataset.tk))d.open=true;
}
function render(){
  if (!STAGES.length) return;
  PROG.stageIdx = Math.max(0, Math.min(STAGES.length - 1, PROG.stageIdx || 0));
  const st = STAGES[PROG.stageIdx];
  const hide = !!PROG.hideDone;
  const showPlugins = !!opt().showPlugins;
  const isPlugin = t => t?.cat === 'plugin' || String(t?.ty || '').toLowerCase().includes('arts plugin');
  const visTodos = (st.todos || []).filter(t => showPlugins || !isPlugin(t));
  const manTodos = visTodos.filter(t => !t.auto);
  const tDone = manTodos.filter(t => isDone(t.id)).length;
  const cDone = (st.chests || []).filter(c => isDone(c.id)).length;
  const qDone = (st.quests || []).filter(q => isDone(q.id)).length;
  const allC = STAGES.reduce((a,s) => a + (s.chests||[]).length, 0);
  const allCD = STAGES.reduce((a,s) => a + (s.chests||[]).filter(c => isDone(c.id)).length, 0);

  $('lblStage').textContent = st.label;
  $('lblCounts').textContent = `Q ${qDone}/${(st.quests||[]).length} • Chests ${cDone}/${(st.chests||[]).length} (All ${allCD}/${allC})`;
  $('hdr-left').textContent = `Missables & Items (${tDone}/${manTodos.length})`;
  $('hdr-right').textContent = `Treasure Chests (${cDone}/${(st.chests||[]).length})`;
  $('hdr-bot').textContent = `Quests & Dialogue Choices (${qDone}/${(st.quests||[]).length})`;

  // Left
  let lh = '';
  for (const it of visTodos){
    const autoHit = isAutoDone(it, PROG.stageIdx);
    const done = autoHit || isDone(it.id);
    if (hide && done) continue;
    const sub = [it.ty, it.loc].filter(Boolean).map(esc).join('<br>');
    const stag = !autoHit && isAutoSynced(it.id) ? '<span class="auto-tag">[Save]</span>' : '';
    lh += `<div class="row${done?' done':''}"><input type="checkbox"${done?' checked':''}${it.auto?' disabled':''} data-cid="${esc(it.id)}">${it.icon?`<img class="ico" src="/${esc(it.icon)}">`:''}<div class="rm" data-cid="${it.auto?'':esc(it.id)}"><div class="rt cat-${esc(it.cat||'other')}">${esc(it.n)}${it.auto?' (Default)':''}${stag}</div>${sub?`<div class="rs">${sub}</div>`:''}</div></div>`;
  }
  setPanel('left', lh || '<div class="rs" style="padding:8px">No remaining items in this segment.</div>');

  // Right
  let rh = '';
  for (const it of (st.chests || [])){
    const done = isDone(it.id);
    if (hide && done) continue;
    const sub = [it.ty, it.notes].filter(Boolean).join(' • ');
    const stag = isAutoSynced(it.id) ? '<span class="auto-tag">[Save]</span>' : '';
    rh += `<div class="row${done?' done':''}"><input type="checkbox"${done?' checked':''} data-cid="${esc(it.id)}">${it.icon?`<img class="ico" src="/${esc(it.icon)}">`:''}<div class="rm" data-cid="${esc(it.id)}"><div class="rt cat-${esc(it.cat||'other')}">${esc(it.num)} — ${esc(it.n)}${stag}</div>${sub?`<div class="rs">${esc(sub)}</div>`:''}</div></div>`;
  }
  setPanel('right', rh || '<div class="rs" style="padding:8px">No chests in this segment.</div>');

  // Exchange
  const exs = st.exchange || [];
  $('hdr-exchange').textContent = `Exchange Items (${exs.filter(e=>isDone(e.id)).length}/${exs.length})`;
  let xh = '';
  for (const it of exs){
    const done = isDone(it.id);
    if (hide && done) continue;
    const sub = [it.for ? 'For: '+it.for : '', it.loc].filter(Boolean).map(esc).join('<br>');
    const stag = isAutoSynced(it.id) ? '<span class="auto-tag">[Save]</span>' : '';
    xh += `<div class="row${done?' done':''}"><input type="checkbox"${done?' checked':''} data-cid="${esc(it.id)}">${it.icon?`<img class="ico" src="/${esc(it.icon)}">`:''}<div class="rm" data-cid="${esc(it.id)}"><div class="rt cat-${esc(it.cat||'gear')}">${esc(it.n)}${stag}</div>${sub?`<div class="rs">${sub}</div>`:''}</div></div>`;
  }
  setPanel('exchange', xh || '<div class="rs" style="padding:8px">All exchange items obtained!</div>');

  // Enemies
  const ens = st.enemies || [];
  $('hdr-enemies').textContent = `Enemies (${ens.filter(e=>isDone(e.id)).length}/${ens.length})`;
  let eh = '';
  for (const it of ens){
    const done = isDone(it.id);
    if (hide && done) continue;
    const sub = [it.weak ? 'Weak: '+it.weak : '', it.drops ? 'Drops: '+it.drops : ''].filter(Boolean).join(' • ');
    const stag = isAutoSynced(it.id) ? '<span class="auto-tag">[Save]</span>' : '';
    eh += `<div class="row${done?' done':''}"><input type="checkbox"${done?' checked':''} data-cid="${esc(it.id)}">${it.wicon?`<img class="ico" src="/${esc(it.wicon)}">`:''}<div class="rm" data-cid="${esc(it.id)}"><div class="rt" style="color:#f87171">${esc(it.n)}${it.lv?' (Lv.'+esc(it.lv)+')':''}${stag}</div>${sub?`<div class="rs">${esc(sub)}</div>`:''}</div></div>`;
  }
  setPanel('enemies', eh || '<div class="rs" style="padding:8px">All enemies checked!</div>');

  // Quests
  let qh = '';
  for (const q of (st.quests || [])){
    const done = isDone(q.id);
    if (hide && done) continue;
    let body = '';
    if (!done){
      for (const s of (q.steps || [])) body += `<div style="padding-left:18px;margin-top:2px">• ${esc(s)}</div>`;
      for (const c of (q.choices || [])) body += `<div class="qchoice">&#9733; ANSWER / CHOICE: ${esc(c)}</div>`;
    }
    const stag = isAutoSynced(q.id) ? '<span class="auto-tag">[Save]</span>' : '';
    qh += `<div class="qcard${done?' done':''}"><div style="display:flex;align-items:flex-start;gap:6px"><input type="checkbox"${done?' checked':''} data-cid="${esc(q.id)}"><div class="rm" data-cid="${esc(q.id)}" style="font-weight:700;color:${done?'var(--muted)':'#c39bff'};${done?'text-decoration:line-through':''}">${esc(q.t)}${stag}</div></div>${body}</div>`;
  }
  setPanel('bot', qh || '<div class="rs" style="padding:8px">No quests in this segment.</div>');

  // Fish panel (segment-aware: catchable in current segment at top + remaining fish below)
  const fDone = FISH_LIST.filter(([id]) => isDone('fish:' + id)).length;
  const fADone = FISH_LIST.filter(([id]) => isDone('fishA:' + id)).length;
  const segFish = st.fish || [];
  const segMap = new Map(segFish.map(f => [f.fid, f]));
  const segDone = segFish.filter(f => isDone('fish:' + f.fid)).length;
  $('hdr-fish').textContent = segFish.length
    ? `🐟 Fish (Here ${segDone}/${segFish.length} • All ${fDone}/28 • A ${fADone}/28)`
    : `🐟 Fish (All ${fDone}/28 • A ${fADone}/28)`;
  let fh = '';
  const fishRow = (fid, nm, info) => {
    const id = 'fish:' + fid, ida = 'fishA:' + fid;
    const d = isDone(id), da = isDone(ida);
    if (hide && d && da) return '';
    const stag = isAutoSynced(id) ? '<span class="auto-tag">[Save]</span>' : '';
    const rBadge = info && info.rank ? ` <span style="color:var(--gold);font-size:10px;font-weight:700">[Max ${esc(info.rank)}]</span>` : '';
    const locSub = info && info.loc ? `<div class="rs">${esc(info.loc)}</div>` : '';
    const hereStyle = info && !d ? 'border-left:2px solid #56d4e6;padding-left:4px;' : '';
    return `<div class="row${d?' done':''}" style="align-items:center;${hereStyle}"><input type="checkbox"${d?' checked':''} data-cid="${id}"><div class="rm" data-cid="${id}"><div class="rt" style="color:${d?'var(--muted)':'#56d4e6'}">${esc(nm)}${rBadge}${stag}</div>${locSub}</div><label style="color:var(--gold);font-weight:700;cursor:pointer;white-space:nowrap;font-size:11px;display:flex;align-items:center;gap:3px" title="Rank A"><input type="checkbox"${da?' checked':''} data-cid="${ida}">A</label></div>`;
  };
  if (segFish.length){
    fh += `<div class="rs" style="color:#56d4e6;font-weight:700;margin-bottom:3px">Catchable in this segment (${segDone}/${segFish.length})</div>`;
    let segHtml = '';
    for (const f of segFish) segHtml += fishRow(f.fid, f.n, f);
    fh += segHtml || '<div class="rs" style="padding:4px 0">All segment fish caught at Rank A!</div>';
  } else {
    fh += '<div class="rs" style="padding:2px 0 5px">No fishing spots in this segment.</div>';
  }
  const otherFish = FISH_LIST.filter(([fid]) => !segMap.has(fid));
  if (otherFish.length){
    const oDone = otherFish.filter(([fid]) => isDone('fish:' + fid)).length;
    let oh = '';
    for (const [fid, nm] of otherFish) oh += fishRow(fid, nm, null);
    if (oh){
      const wasOpen = $('body-fish').querySelector('details[data-tk="other-fish"]')?.open;
      fh += `<details data-tk="other-fish" style="margin-top:6px"${wasOpen?' open':''}><summary class="rs" style="cursor:pointer;font-weight:700">Other fish (${oDone}/${otherFish.length})</summary>${oh}</details>`;
    }
  }
  setPanel('fish', fh || '<div class="rs" style="padding:8px">All 28 fish caught at Rank A!</div>');

  renderMap();
  renderTrophies();
  applyVisibility();localize();
}

document.addEventListener('click', e => {
  const t = e.target.closest('[data-cid]');
  if (t && t.dataset.cid){ toggleCheck(t.dataset.cid); return; }
  const h = e.target.closest('[data-hide]');
  if (h){ PROG.hiddenPanels[h.dataset.hide] = true; queueSave(); applyVisibility(); }
});

// Drag panels by header & resize by corner grip
document.querySelectorAll('.panel').forEach(p => {
  const key = p.dataset.key;
  const handle = key === 'top' ? p : p.querySelector('.phdr');
  handle.addEventListener('mousedown', e => {
    if (e.target.closest('button,input,label')) return;
    const sx = e.clientX, sy = e.clientY, ox = p.offsetLeft, oy = p.offsetTop;
    const mv=ev=>{p.style.left=snapAxis(ox+ev.clientX-sx,p,true)+'px';p.style.top=snapAxis(oy+ev.clientY-sy,p,false)+'px'};
    const up = () => {
      window.removeEventListener('mousemove', mv); window.removeEventListener('mouseup', up);
      PROG.positions[key] = [p.offsetLeft, p.offsetTop]; queueSave();
    };
    window.addEventListener('mousemove', mv); window.addEventListener('mouseup', up);
  });
});
document.querySelectorAll('.grip').forEach(g => {
  const key = g.dataset.resize, p = $('panel-' + key);
  g.addEventListener('mousedown', e => {
    e.stopPropagation();
    const sx = e.clientX, sy = e.clientY, ow = p.offsetWidth, oh = p.offsetHeight;
    const mv = ev => { p.style.width = Math.max(210, ow + ev.clientX - sx)+'px'; p.style.height = Math.max(96, oh + ev.clientY - sy)+'px'; };
    const up = () => {
      window.removeEventListener('mousemove', mv); window.removeEventListener('mouseup', up);
      PROG.sizes[key] = [p.offsetWidth, p.offsetHeight]; queueSave();
    };
    window.addEventListener('mousemove', mv); window.addEventListener('mouseup', up);
  });
});

async function doSync(manual){
  if(syncing)return;
  if(manual && !confirm(tr('Заменить автоматические отметки данными выбранного слота? Ручные отметки сохранятся.','Replace automatic marks with this save? Manual marks are kept.')))return;
  syncing=true;
  try{
    await flush();
    const before=revision;
    const data=await post('sync',{force:manual,automatic:!manual});
    if(data.unchanged)return;
    const old=PROG.snapshot,previous=PROG.stageIdx;
    SNAP=data.snap;
    if(before===revision) PROG=data.prog;
    else for(const k of ['autoChecked','trophies','lastSyncSlot','lastSyncEpoch','history','snapshot','unlocked'])PROG[k]=data.prog[k];
    chooseMap();applyTheme();render();
    let changes=['chests_opened','enemies_found','quests_done','gourmet_eaten','fish_caught','fish_a_rank'].map((k,i)=>{
     const n=(SNAP[k]??0)-(old?.[k]??0);
     return n?([groups()[1],groups()[3],groups()[2],tr('Блюда','Food'),tr('Рыба','Fish'),tr('Рыба A','Fish A')][i]+' '+(n>0?'+':'')+n):''
    }).filter(Boolean);
    let warning=previous<PROG.stageIdx&&opt().warn!==false?rows(previous).filter(t=>!isDone(t.id)).length:0;
    showToast((warning?tr('На прошлом этапе осталось ','Unfinished on previous stage ')+warning+' · ':'')+SNAP.slot+' · '+SNAP.subtitle+' · '+(changes.join('  ')||'✓'),warning?'warn':null);
  }catch(e){showToast(e.message,'err')}finally{syncing=false}
}
function scheduleAutoSync(){
  clearInterval(SYNC_TIMER);
  SYNC_TIMER=null; // native watcher also handles timed checks
}
function stepFont(d){
  const oldFs = PROG.fontSize || 10;
  const fs = Math.max(8, Math.min(15, oldFs + d));
  if (fs === oldFs) return;
  const ratio = fs / oldFs;
  PROG.fontSize = fs;
  for (const k of ['left','right','bot','exchange','enemies','trophy','fish']){
    const p = $('panel-' + k);
    if (p){
      const nw = Math.max(210, Math.round(p.offsetWidth * ratio));
      const nh = Math.max(96, Math.round(p.offsetHeight * ratio));
      p.style.width = nw+'px'; p.style.height = nh+'px';
      PROG.sizes[k] = [nw, nh];
    }
  }
  applyTheme(); queueSave();
  if (typeof opened === 'function' && opened() && currentTab === 'settings') draw();
}

$('btnPrev').onclick = () => { go(PROG.stageIdx-1); };
$('btnNext').onclick = () => { go(PROG.stageIdx+1); };
$('chkHide').onchange = e => { PROG.hideDone = e.target.checked; queueSave(); render(); };
$('btnSync').onclick = () => doSync(true);
$('btnFull').onclick = async () => {clearInterval(SYNC_TIMER);await flush();await post('overlay_mode',{enabled:false})};
$('btnSet').onclick = () => openTab('settings');
$('mapPrev').onclick = () => { MAP_IDX--; renderMap(); };
$('mapNext').onclick = () => { MAP_IDX++; renderMap(); };
$('mapThumb').onclick = $('mapZoom').onclick = () => { if(!STAGES[PROG.stageIdx].maps.length)return showToast(tr('Карта недоступна','Map not available'),'warn');$('mapModal').style.display='flex'; renderMap(); };
$('mzPrev').onclick = () => {
  if ($('mapAllChapters')?.checked) { MODAL_MAP_IDX--; } else { MAP_IDX--; }
  renderMap();
};
$('mzNext').onclick = () => {
  if ($('mapAllChapters')?.checked) { MODAL_MAP_IDX++; } else { MAP_IDX++; }
  renderMap();
};
$('mzPicker').onchange = () => {
  const v = +$('mzPicker').value || 0;
  if ($('mapAllChapters')?.checked) { MODAL_MAP_IDX = v; } else { MAP_IDX = v; }
  renderMap();
};
$('mapAllChapters').onchange = () => {
  if ($('mapAllChapters').checked) {
    const list = getModalMaps();
    const curIdx = list.findIndex(x => x.stageIdx === PROG.stageIdx && x.mapIdx === MAP_IDX);
    MODAL_MAP_IDX = curIdx >= 0 ? curIdx : 0;
  } else {
    MODAL_MAP_IDX = MAP_IDX;
  }
  renderMap();
};
$('mzClose').onclick = () => { $('mapModal').style.display='none'; };

window.onLockChange = locked => {
  document.body.classList.toggle('locked', !!locked);
  const [a,b]=activeKeys||[9,10];$('lblMode').textContent='F'+a+' '+(locked?tr('Правка','Edit'):tr('Игра','Lock'))+' · F'+b+' '+tr('Скрыть','Hide');
  $('lblMode').style.color = locked ? 'var(--green)' : 'var(--accent)';
};
window.onHotkeyWarning = msg => {
  if (msg) showToast(msg, 'warn');
};
window.reloadFromHost = async () => {
  try {
    SNAP=null;
    custom=await (await fetch('/api/custom')).json();buildStages();
    PROG = await (await fetch('/api/progress')).json();
    loadView();window.onLockChange(false);
    if(!inJournal&&PROG.syncIntervalMin>0)doSync(false);
  } catch(e){showToast(e.message,'err')}
};

</script><script src="/hub.js"></script><script>
(async function init(){
  await bootHub();
  PROG = await (await fetch('/api/progress')).json();
  loadView();window.onLockChange(false);
  if(inJournal){document.body.classList.add('embedded');const t=new URLSearchParams(location.search).get('tab');if(t==='map')openMapDirectly();else openTab(tabs.includes(t)?t:'overview')}
  try {
    const hk = await (await fetch('/api/hotkey_status')).json();
    if (hk && hk.warning) showToast(hk.warning, 'warn');
  } catch(_){}
  if(!inJournal&&PROG.syncIntervalMin>0)doSync(false);
})().catch(e=>{document.getElementById('lblStage').textContent=String(e)});
</script>
</body>
</html>
"#;
