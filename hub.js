// KaiGlossary 2 • desktop HUD extensions
let catalog,custom,baseStages,currentTab='overview',filterText='',selectedItem='',zoom=1,panX=0,panY=0,mapKey='',layoutKey='',filterMissing=false,previousPad=[],recordGroup='all',subGroupFilter='',cachedSlots=[];
const opt=()=>PROG.options??={};
const ru=()=>opt().lang==='ru';
const tr=(a,b)=>ru()?a:b;
const kinds=['todos','chests','quests','enemies','exchange'];
const groups=()=>ru()?['Предметы','Сундуки','Задания','Враги','Обмен']:['Items','Chests','Quests','Enemies','Exchange'];
const labels=()=>ru()?['Сводка','Списки','Трофеи','Записи','История','Профили','Редактор','Настройки','Диагностика']:['Overview','Lists','Trophies','Records','History','Profiles','Editor','Settings','Diagnostics'];
const tabs=['overview','items','trophies','records','history','profiles','editor','settings','log'];
const subGroupMeta=[
 ['chests','Сундуки','Chests'],
 ['quartz','Кварцы / Орбы','Quartz / Orbs'],
 ['holo','Голоядра','Holo Cores'],
 ['driver','Арт-драйверы и плагины','Arts Drivers & Plugins'],
 ['weapon','Оружие и снаряжение','Weapons & Gear'],
 ['quests','Задания','Quests'],
 ['enemies','Враги','Enemies'],
 ['gourmet','Гурмэ','Gourmet'],
 ['books','Книги и газеты','Books & Newspapers'],
 ['gifts','Подарки и памятные','Gifts & Mementos'],
 ['events','События, кино и бани','Events, Movies & Baths'],
 ['exchange','Обмен','Exchange'],
 ['other','Прочее','Other Items'],
];
function subGroupOf(t){
 if(t.kind==='chests')return 'chests';
 if(t.kind==='quests')return 'quests';
 if(t.kind==='enemies')return 'enemies';
 if(t.kind==='exchange')return 'exchange';
 const cat=(t.cat||'').toLowerCase(),ty=(t.ty||'').toLowerCase();
 if(cat==='quartz'||ty.includes('quartz'))return 'quartz';
 if(cat==='holo'||ty.includes('holo core'))return 'holo';
 if(cat==='plugin'||ty.includes('arts driver')||ty.includes('plugin'))return 'driver';
 if(cat==='weapon'||cat==='gear'||ty.includes('weapon')||ty.includes('armor')||ty.includes('shoe')||ty.includes('accessory'))return 'weapon';
 if(cat==='quest'||ty.includes('quest'))return 'quests';
 if(cat==='gourmet'||ty.includes('gourmet'))return 'gourmet';
 if(ty.includes('book')||ty.includes('newspaper'))return 'books';
 if(cat==='gift'||ty.includes('gift')||ty.includes('memento'))return 'gifts';
 if(ty.includes('event')||ty.includes('brochure')||ty.includes('bath'))return 'events';
 return 'other';
}
function subGroupLabel(key){
 const m=subGroupMeta.find(x=>x[0]===key);
 return m?tr(m[1],m[2]):key;
}
function breakdownHtml(stageIdx,withOpenBtn){
 const allRows=trackRows(stageIdx);
 const map=new Map();
 for(const t of allRows){
  const g=subGroupOf(t);
  let rec=map.get(g);if(!rec){rec=[0,0];map.set(g,rec)}
  rec[1]++;if(isDone(t.id))rec[0]++;
 }
 const cards=[];
 for(const [key,ruLbl,enLbl] of subGroupMeta){
  const rec=map.get(key);if(!rec)continue;
  const [d,tot]=rec;
  cards.push(`<button class="group-pill ${d===tot?'done':''}" data-grp-stage="${stageIdx}" data-grp-key="${key}"><div class="gp-top"><span>${esc(tr(ruLbl,enLbl))}</span><span class="gp-cnt">${d} / ${tot}</span></div>${meter(d,tot)}</button>`);
 }
 const openBtn=withOpenBtn?`<div style="margin-top:6px">${command('stage-'+stageIdx,tr('Перейти к этапу','Open stage'),true)}</div>`:'';
 return `<div class="prog-inner"><div class="group-grid">${cards.join('')}</div>${openBtn}</div>`;
}
const isPluginItem=t=>t?.cat==='plugin'||String(t?.ty||'').toLowerCase().includes('arts plugin');
const rows=(i=PROG.stageIdx)=>kinds.flatMap(k=>(STAGES[i]?.[k]||[]).map(t=>({...t,kind:k,stage:i}))).filter(t=>opt().showPlugins||!isPluginItem(t));
const trackRows=(i=PROG.stageIdx)=>rows(i).filter(t=>!t.auto);
const displayName=t=>t?.n||t?.t||'—';
const isEntryDone=t=>isAutoDone(t,t.stage??PROG.stageIdx)||isDone(t.id);
const count=a=>a.filter(isEntryDone).length;
const stageCap=()=>opt().spoiler?Math.min(STAGES.length-1,PROG.unlocked??PROG.stageIdx):STAGES.length-1;
const panelNames=['top','trophy','fish','left','right','bot','exchange','enemies'];
const num=(n,a,b)=>Math.min(b,Math.max(a,n));
const command=(id,title,active=false)=>`<button class="action ${active?'solid':''}" data-cmd="${id}">${esc(title)}</button>`;
const option=(v,t,chosen)=>`<option value="${esc(String(v))}" ${String(v)===String(chosen)?'selected':''}>${esc(t)}</option>`;
const timeText=s=>s?new Date(s*1000).toLocaleString(ru()?'ru-RU':'en-GB'):'—';
const setText=(id,text)=>{if($(id)&&$(id).textContent!==text)$(id).textContent=text};
const check=(id,title,val)=>`<label class="switch"><input type="checkbox" id="${id}" ${val?'checked':''}>${esc(title)}</label>`;
const meter=(value,max)=>`<progress value="${value}" max="${Math.max(1,max)}"></progress>`;
const stat=(title,n,m)=>`<article><small>${esc(title)}</small><b>${n} <em>/ ${m}</em></b>${meter(n,m)}</article>`;
const opened=()=>$('hub').open;
function buildStages(){
 STAGES=structuredClone(baseStages);
 for(const [id,x] of Object.entries(custom.entries||{})){
  const stage=STAGES[x.stage];if(!stage||!kinds.includes(x.kind))continue;
  const list=stage[x.kind];let t=list.find(t=>t.id===id);
  if(!t&&id.startsWith('custom:')&&x.kind==='enemies'){t={id,n:'',ty:'Custom',custom:true};list.push(t)}
  if(!t)continue;
  if(x.name)t[x.kind==='quests'?'t':'n']=String(x.name);
  if(x.hint)t.loc=String(x.hint);
  if(Number.isInteger(x.rec))t.rec=x.rec;
  t.extra=x;
 }
}
async function bootHub(){
 const json=async path=>{const r=await fetch(path);if(!r.ok)throw Error(path);return r.json()};
 [catalog,custom,baseStages]=await Promise.all([json('/atlas.json'),json('/api/custom'),json('/glossary_stages.json')]);
 buildStages();if(custom.error)showToast(custom.error,'err');
}
function chooseMap(){
 const maps=STAGES[PROG.stageIdx]?.maps||[],snap=PROG.snapshot;
 MAP_IDX=0;if(!snap||snap.matched_stage_idx!==PROG.stageIdx)return;
 const norm=t=>String(t||'').normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase().replace(/[^a-z0-9]/g,'');
 const place=norm(snap.subtitle);if(place.length<4)return;
 const matches=maps.map((m,i)=>[norm(m.label),i]).filter(([s])=>s.includes(place)||place.includes(s));
 if(matches.length)MAP_IDX=matches.find(([s])=>s.includes('1f'))?.[1]??matches[0][1];
}
function loadView(){
 activeKeys=PROG.keys;SNAP=PROG.snapshot||null;layoutKey='';chooseMap();adaptLayout();applyTheme();scheduleAutoSync();render();localize();
}
function localize(){
 const texts={btnSync:['Синхр.','Sync'],btnSet:['Настройки','Settings'],btnFull:['Справочник','Glossary'],mapZoom:['Карта','Map'],mzClose:['Закрыть','Close'],mapAllLbl:['Все карты','All maps']};
 for(const [k,v]of Object.entries(texts))setText(k,tr(...v));
 const mode=opt().mode||'full';
 setText('btnMode',({full:tr('Полный','Full'),compact:tr('Компакт','Compact'),mini:tr('Строка','Minimal')})[mode]);
 document.body.dataset.mode=mode;
 const snap=PROG.snapshot;
 setText('btnProf','👤 '+(PROG.profile||'Main')+(PROG.ngPlus?' · NG+':''));
 setText('lblStage',STAGES[PROG.stageIdx].label+(snap?.subtitle&&snap.matched_stage_idx===PROG.stageIdx?' · '+snap.subtitle:''));
 $('lblStage').title=[PROG.profile,snap?.subtitle,snap?.location_code,timeText(PROG.lastSyncEpoch)].filter(Boolean).join(' • ');
 const fishD=typeof FISH_LIST!=='undefined'?FISH_LIST.filter(([id])=>isDone('fish:'+id)).length:0;
 const fishAD=typeof FISH_LIST!=='undefined'?FISH_LIST.filter(([id])=>isDone('fishA:'+id)).length:0;
 $('lblCounts').textContent=tr('Сундуки ','Chests ')+count(STAGES.flatMap(s=>s.chests))+'/187 · '+tr('Враги ','Foes ')+count(STAGES.flatMap(s=>s.enemies.filter(e=>!e.custom&&!e.id.includes(':enx:'))))+'/336 · '+tr('Рыба ','Fish ')+fishD+'/28 (A: '+fishAD+'/28)';
 if(ru())for(const [id,en,txt] of [['left','Missables & Items','Предметы'],['right','Treasure Chests','Сундуки'],['bot','Quests & Dialogue Choices','Задания и выборы'],['exchange','Exchange Items','Обмен'],['enemies','Enemies','Враги'],['fish','Fish','Рыба']]){
  const el=$('hdr-'+id);if(el)el.textContent=el.textContent.replace(en,txt)}
 $('btnNext').disabled=PROG.stageIdx>=stageCap();$('btnPrev').disabled=PROG.stageIdx===0;
 translateControls();
 if(opened()&&!['editor','profiles','settings'].includes(currentTab))draw();
}
function remapLayout(){
 const o=opt();o.layouts??={};
 if(layoutKey)o.layouts[layoutKey]={positions:PROG.positions,sizes:PROG.sizes,hidden:PROG.hiddenPanels};
}
function adaptLayout(){
 const next=innerWidth+'x'+innerHeight+'-'+(opt().mode||'full');
 if(next!==layoutKey){
  remapLayout();const saved=opt().layouts?.[next];
  if(saved||layoutKey||Object.keys(opt().layouts||{}).length){PROG.positions=saved?.positions||{};PROG.sizes=saved?.sizes||{};PROG.hiddenPanels=saved?.hidden||{}}
  layoutKey=next;
 }
 applyLayout();for(const name of panelNames)$('panel-'+name).style.setProperty('--alpha',opt().alpha?.[name]??PROG.opacity);
}
function snapAxis(v,el,horizontal){
 const size=horizontal?el.offsetWidth:el.offsetHeight,limit=(horizontal?innerWidth:innerHeight)-size;
 const marks=[0,10,limit-10,limit];
 if(opt().magnet!==false)for(const p of document.querySelectorAll('.panel')){
  if(p===el||p.style.display==='none')continue;
  const a=horizontal?p.offsetLeft:p.offsetTop,b=a+(horizontal?p.offsetWidth:p.offsetHeight);
  marks.push(a,b-size,b+8,a-size-8);
 }
 return num(opt().magnet===false?v:marks.find(n=>Math.abs(n-v)<7)??v,0,Math.max(0,limit));
}
function changeMode(){
 remapLayout();const o=opt();o.mode=({full:'compact',compact:'mini',mini:'full'})[o.mode||'full'];adaptLayout();applyVisibility();localize();queueSave();
}
function go(i,skip=false){
 if(i<0||i>stageCap())return false;
 if(!skip&&i>PROG.stageIdx&&opt().warn!==false&&trackRows().some(t=>!isDone(t.id))){
  openTab('items');filterMissing=true;recordGroup='all';draw();
  $('notice').innerHTML=esc(tr('Проверьте незавершённые пункты. Не все из них можно пропустить навсегда.','Review unfinished entries. Not all are permanently missable.'))+' '+command('continue-'+i,tr('Продолжить','Continue'),true);return false;
 }
 PROG.stageIdx=i;selectedItem='';chooseMap();queueSave();render();
 return true;
}
function stagePicker(){
 return '<select id="jump">'+STAGES.slice(0,stageCap()+1).map((x,i)=>option(i,x.label,PROG.stageIdx)).join('')+'</select>';
}
function matches(s){return String(s).toLowerCase().includes(filterText.toLowerCase())}
function menu(list,selected,id){return '<select id="'+id+'">'+list.map(([k,t])=>option(k,t,selected)).join('')+'</select>'}
function openTab(key){
 currentTab=key;filterText='';filterMissing=false;recordGroup='all';subGroupFilter='';$('notice').textContent='';
 if(!opened())$('hub').showModal();$('journalBody').scrollTop=0;draw();
 if(key==='settings')refreshSlotList();
}
async function refreshSlotList(rootOverride){
 try{
  const r=rootOverride!==undefined?rootOverride:(PROG.saveRoot||'');
  const data=await post('slots',{root:r});
  const set=new Set(data.slots||[]);
  if(PROG.slot)set.add(PROG.slot);
  cachedSlots=Array.from(set);
  const sel=$('uSlot');
  if(sel){
   sel.replaceChildren(new Option(tr('Последний изменённый','Latest modified'),''));
   for(const s of cachedSlots)sel.add(new Option(s,s));
   sel.value=PROG.slot||'';
  }
 }catch(_){}
}
function draw(){
 const main=$('journalBody'),title=$('journalNav'),tools=$('journalTools'),o=opt();
 const prev=document.activeElement?.id,offset=main.scrollTop;
 title.innerHTML=tabs.map((k,i)=>command(k,labels()[i],k===currentTab)).join('');
 setText('journalName','👤 '+PROG.profile+(PROG.ngPlus?' · NG+':'')+' ▾');
 $('journalName').style.cursor='pointer';
 $('journalName').title=tr('Нажмите для смены профиля','Click to switch profile');
 $('journalName').onclick=()=>openTab('profiles');
 setText('journalTitle',labels()[tabs.indexOf(currentTab)]);
 let html='',bar='';
 const all=STAGES.flatMap((s,i)=>rows(i)),stage=STAGES[PROG.stageIdx];
 const list=['items','records','trophies'].includes(currentTab);
 if(['overview','items','editor'].includes(currentTab))bar+=stagePicker();
 if(list){
  if(currentTab==='items')bar+=menu([['all',tr('Все категории','All types')],...kinds.map((k,i)=>[k,groups()[i]])],recordGroup,'group');
  if(currentTab==='records')bar+=menu([['all',tr('Все записи','All records')],['0',tr('Связи','Social')],['1',tr('Коллекции','Collection')],['2',tr('Мир','World')],['3',tr('Бой','Combat')]],recordGroup,'group');
  bar+=' <input type="search" id="searchJournal" placeholder="'+tr('Поиск','Search')+'" value="'+esc(filterText)+'">'+check('missing',tr('Осталось','Missing'),filterMissing);
 }
 if(currentTab==='overview'){
  const a=trackRows(),snap=PROG.snapshot,done=count(a);
  const liveLoc=snap?.subtitle?`📍 ${esc(snap.subtitle)}${snap.location_code?' ['+esc(snap.location_code)+']':''}`:(snap?.location_code?`📍 ${esc(snap.location_code)}`:'');
  html=`<section class="summary"><small>${esc(snap?.slot||tr('Нет синхронизации','No sync yet'))} · ${timeText(PROG.lastSyncEpoch)}</small><h2>${esc(stage.label)}</h2><p>${liveLoc?liveLoc+' · ':''}${esc(snap?.title||'')} · ${snap?.mira?.toLocaleString()||'—'} Mira</p>${command('items',tr('Осталось на этапе','Remaining here')+' · '+(a.length-done),true)} ${command('map',tr('Карта','Map'))} ${command('settings',tr('Настройки','Settings'))}</section>`;
  html+='<div class="stats">'+kinds.map((k,i)=>{const list=k==='todos'?stage[k].filter(t=>!t.auto):stage[k];return stat(groups()[i],count(list),list.length)}).join('')+stat(tr('Весь этап','All entries'),done,a.length)+'</div>';
  html+=`<details class="prog-block" open style="margin-top:8px"><summary class="line"><strong>${esc(tr('Разбивка текущего этапа по группам','Current stage breakdown by group'))}</strong>${meter(done,a.length)}<span>${done} / ${a.length}</span></summary>${breakdownHtml(PROG.stageIdx,false)}</details>`;
  if(typeof FISH_LIST!=='undefined'){
   const fDone=FISH_LIST.filter(([id])=>isDone('fish:'+id)).length;
   const fADone=FISH_LIST.filter(([id])=>isDone('fishA:'+id)).length;
   const fItems=FISH_LIST.map(([id,nm])=>{const fid='fish:'+id,faid='fishA:'+id,d=isDone(fid),da=isDone(faid);return `<div class="group-pill ${d&&da?'done':''}" style="flex-direction:row;align-items:center;gap:6px;cursor:default"><label style="display:flex;align-items:center;gap:6px;flex:1;cursor:pointer"><input type="checkbox" data-mark="${fid}" ${d?'checked':''}><span style="font-size:12px">${esc(nm)}${opt().showSaveTag&&isAutoSynced(fid)?' · Save':''}</span></label><label style="display:flex;align-items:center;gap:3px;color:#ffd47c;font-weight:700;font-size:12px;cursor:pointer" title="${tr('Ранг A','Rank A')}"><input type="checkbox" data-mark="${faid}" ${da?'checked':''}>A</label></div>`;}).join('');
   html+=`<details class="prog-block"><summary class="line"><strong>${esc(tr('Рыбалка (все виды · Ранг A)','Fishing (all fish · Rank A)'))}</strong>${meter(fDone,FISH_LIST.length)}<span>${fDone}/28 · A ${fADone}/28</span></summary><div class="prog-inner"><div class="stats" style="grid-template-columns:1fr 1fr;margin-bottom:8px">${stat(tr('Поймано рыб','Fish caught'),fDone,FISH_LIST.length)}${stat(tr('Рыбы ранга A','Rank A fish'),fADone,FISH_LIST.length)}</div><div class="group-grid">${fItems}</div></div></details>`;
  }
  html+='<h3>'+tr('Прохождение (нажмите для разбивки)','Walkthrough (click to expand)')+'</h3>'+STAGES.slice(0,stageCap()+1).map((x,i)=>{const r=trackRows(i),d=count(r);return `<details class="prog-block"><summary class="line"><strong>${esc(x.label)}</strong>${meter(d,r.length)}<span>${d} / ${r.length}</span></summary>${breakdownHtml(i,true)}</details>`;}).join('');
 }else if(currentTab==='items'){
  if(subGroupFilter)bar+=` <span class="action solid" style="cursor:default">${esc(subGroupLabel(subGroupFilter))}</span> ${command('clearSub',tr('Все группы','All groups'))}`;
  const entries=rows().filter(t=>(recordGroup==='all'||recordGroup===t.kind)&&(!subGroupFilter||subGroupOf(t)===subGroupFilter)&&(!filterMissing||!isEntryDone(t))&&matches([displayName(t),t.ty,t.loc,t.notes,PROG.notes?.[t.id]]));
  html=entries.map(t=>{const autoHit=isAutoDone(t,t.stage),done=autoHit||isDone(t.id);return `<div class="entry"><input type="checkbox" data-mark="${esc(t.id)}" ${done?'checked':''} ${t.auto?'disabled':''}><div><small>${esc(t.ty||groups()[kinds.indexOf(t.kind)])} ${t.auto?' • Default':''} ${opt().showSaveTag&&!autoHit&&isAutoSynced(t.id)?' • Save':''}</small><strong>${esc(displayName(t))}</strong>${esc(t.loc||t.notes||t.steps?.[0]||'')}<p>${esc(PROG.notes?.[t.id]||'')}</p>${t.extra?.deadline?'⚠ '+esc(t.extra.deadline):''}</div><button class="action" data-edit="${esc(t.id)}">✎</button></div>`;}).join('');
 }else if(currentTab==='trophies'){
  const trophyFilters={3:['todos','4spg quest'],4:['todos','topic quest'],10:['enemies',''],11:['todos','newspaper'],13:['todos','gourmet'],14:['chests',''],15:['todos','holo core'],16:['todos','arts driver'],19:['todos','gift'],24:['todos','memento'],43:['todos','bath']};
  const a=catalog.trophies,met=(t,i)=>isDone('trophy:'+i)||(PROG.trophies.includes(t.flag)||(i===43&&[111,112,113,114].every(n=>PROG.trophies.includes(n))));
  html=stat(tr('Все трофеи','All trophies'),a.filter(met).length,a.length);
  a.forEach((t,i)=>{
   const verified=(PROG.trophies.includes(t.flag)||(i===43&&[111,112,113,114].every(n=>PROG.trophies.includes(n)))),done=met(t,i);
   if(filterMissing&&done||!matches(t.name+t.desc+t.ru))return;
   const secret=o.spoiler&&!done&&i>=40;
   let info='';
   if(i===12&&!secret&&typeof FISH_LIST!=='undefined'){
    const fDone=FISH_LIST.filter(([id])=>isDone('fish:'+id)).length;
    const fRem=FISH_LIST.filter(([id])=>!isDone('fish:'+id));
    info='<details><summary style="cursor:pointer">'+tr('Список рыб','Fish checklist')+' · '+fDone+' / '+FISH_LIST.length+'</summary><div class="group-grid" style="margin-top:6px">'+fRem.map(([id,nm])=>`<label class="group-pill" style="flex-direction:row;align-items:center;gap:6px"><input type="checkbox" data-mark="fish:${id}"><span style="font-size:12px">${esc(nm)}</span></label>`).join('')+'</div></details>';
   }else if(trophyFilters[i]&&!secret){
    const [kind,part]=trophyFilters[i];
    const eligible=all.filter(x=>x.kind===kind&&!x.custom&&!x.id.includes(':enx:')&&(x.ty||'').toLowerCase().includes(part));
    const remaining=eligible.filter(x=>x.stage<=stageCap()&&!isDone(x.id));
    info='<details><summary style="cursor:pointer">'+tr('Список гайда','Guide checklist')+' · '+count(eligible)+' / '+eligible.length+'</summary>'+remaining.map(x=>'<button class="action" data-jump="'+esc(x.id)+'">'+esc(STAGES[x.stage].label+' · '+displayName(x))+'</button>').join('')+'</details>';
   }
   html+=`<div class="entry"><input type="checkbox" data-mark="trophy:${i}" ${done?'checked':''} ${verified?'disabled':''}><div><small>${t.rank} · ${verified?tr('Игра','Save'):tr('Вручную','Manual')}</small><strong>${secret?'•••••':esc(t.name)}</strong>${secret?'':esc(ru()?t.ru:t.desc)}${info}</div></div>`
  });
 }else if(currentTab==='records'){
  const rec=Object.entries(catalog.records),flags=PROG.trophies||[];
  const recDone=rec.filter(([id])=>flags.includes(+id)).length;
  const rCats=[[0,tr('Связи','Social')],[1,tr('Коллекции','Collection')],[2,tr('Мир','World')],[3,tr('Бой','Combat')]];
  const rCards=rCats.map(([cId,lbl])=>{
   const sub=rec.filter(([id])=>(+id<24?0:+id<111?1:+id<205?2:3)===cId);
   const sd=sub.filter(([id])=>flags.includes(+id)).length;
   return `<button class="group-pill ${sd===sub.length?'done':''}" data-rec-cat="${cId}"><div class="gp-top"><span>${esc(lbl)}</span><span class="gp-cnt">${sd} / ${sub.length}</span></div>${meter(sd,sub.length)}</button>`;
  }).join('');
  html=`<details class="prog-block"><summary class="line"><strong>${esc(tr('Записи в сохранении','Save records'))}</strong>${meter(recDone,rec.length)}<span>${recDone} / ${rec.length}</span></summary><div class="prog-inner"><div class="group-grid">${rCards}</div></div></details>`;
  for(const [id,t]of rec){
   const done=flags.includes(+id),cat=+id<24?0:+id<111?1:+id<205?2:3;
   if((filterMissing&&done)||!matches(t)||recordGroup!=='all'&&+recordGroup!==cat)continue;
   html+=`<div class="entry"><b>${done?'✓':'○'}</b><div>${esc(o.spoiler&&!done&&cat===2?'••••':t)}</div><small>#${id}</small></div>`
  }
 }else if(currentTab==='history'){
  html=(PROG.history||[]).map(x=>`<article><small>${timeText(x.at)} · ${esc(x.slot)} · ${esc(x.code)}</small><strong>${esc(x.location)}</strong>${x.mira} Mira · ${groups()[1]} ${x.chests} · ${groups()[3]} ${x.foes} · ${tr('Блюда','Food')} ${x.food}${x.fish!=null?' · '+tr('Рыба','Fish')+' '+x.fish+'/28'+(x.fishA!=null?' (A: '+x.fishA+'/28)':''):''} · ${groups()[2]} ${x.quests}</article>`).join('');
 }else if(currentTab==='profiles'){
  html=`<h3>${tr('Текущий профиль','Active profile')} · ${esc(PROG.profile)}</h3><p>${tr('В новом профиле синхронизация выключена. Выберите слот и включите интервал в настройках.','Sync starts off. Select a slot and enable an interval in Settings.')}</p><div class="set-btns">${command('settings',tr('Слот, импорт и экспорт','Slot, import & export'))} ${command('openProfilesFolder',tr('📂 Открыть папку профилей','📂 Open Profiles Folder'))}</div><h3>${tr('Новое прохождение','New run')}</h3><input id="newName" maxlength="36" placeholder="${tr('Название','Name')}"> ${check('ng','NG+',false)} ${command('create',tr('Создать','Create'),true)}`;
  for(const [name,q] of Object.entries(PROG.profiles||{}))html+=`<div class="entry"><b>◈</b><div><strong>${esc(name)} ${q.ngPlus?'NG+':''}</strong>${esc(q.slot||q.lastSyncSlot||'—')}</div><button class="action" data-profile="${esc(name)}">${tr('Открыть','Switch')}</button></div>`;
 }else if(currentTab==='settings'){
  const m=Number(PROG.syncIntervalMin??10),opPct=Math.round(Math.max(0,Math.min(1,PROG.opacity??0.92))*100);
  const slotOpts=[['',tr('Последний изменённый','Latest modified')],...cachedSlots.map(s=>[s,s])];
  const syncPresets=[0,5,10,15,30].map(v=>`<button class="action ${m===v?'solid':''}" data-cmd="setInt-${v}">${v===0?tr('Выкл.','Off'):v+'m'}</button>`).join('');
  const lastTxt=PROG.lastSyncEpoch?tr('Последняя синхронизация: ','Last verified: ')+PROG.lastSyncSlot+' · '+timeText(PROG.lastSyncEpoch):tr('Синхронизация ещё не выполнялась','No verified save yet');
  html=`<div class="set-sec"><h3>${tr('Внешний вид и HUD','Appearance & HUD')}</h3>
  <div class="gridForm">
   ${tr('Язык интерфейса','Interface language')} ${menu([['en','English'],['ru','Русский']],o.lang||'en','language')}
   ${tr('Режим оверлея','Overlay mode')} ${menu([['full',tr('Полный','Full')],['compact',tr('Компактный','Compact')],['mini',tr('Одна строка','One line')]],o.mode||'full','viewMode')}
   ${tr('Размер текста и панелей','Font size (scales panels)')}<div class="set-btns">${command('fontMinus','A-')} <strong style="min-width:44px;text-align:center">${PROG.fontSize||10} pt</strong> ${command('fontPlus','A+')}</div>
   ${tr('Общая непрозрачность','Global panel opacity')}<div class="set-btns" style="width:100%"><input type="range" id="uOpR" min="0" max="100" value="${opPct}" style="flex:1"><strong id="uOpV" style="min-width:40px;text-align:right">${opPct}%</strong></div>
   ${tr('Уведомления, сек. (0 — выкл.)','Toasts, sec (0 = off)')}<input type="number" min="0" max="30" id="duration" value="${Number(o.duration??4)}">
  </div>
  <div class="gridForm">
   ${check('uHideDone',tr('Скрывать выполненное на всех панелях','Hide completed items across panels'),!!PROG.hideDone)}
   ${check('spoiler',tr('Скрыть будущие этапы HUD','Hide future HUD stages'),!!o.spoiler)}
   ${check('magnet',tr('Прилипание панелей','Snap panels'),o.magnet!==false)}
   ${check('warn',tr('Предупреждать при переходе этапа','Warn on stage change'),o.warn!==false)}
   ${check('showSaveTag',tr('Показывать метки [Save]','Show [Save] badges'),!!o.showSaveTag)}
   ${check('showPlugins',tr('Показывать и учитывать Arts Plugins','Show & count Arts Plugins'),!!o.showPlugins)}
  </div>
  <details style="margin:6px 0"><summary style="cursor:pointer;color:#79e5c4">${tr('Непрозрачность отдельных панелей','Per-panel opacity')}</summary><div class="gridForm" style="margin-top:8px">${panelNames.map((k,i)=>esc([tr('Панель','Toolbar'),tr('Трофеи','Trophies'),tr('Рыбалка','Fish'),...groups()][i])+'<input type="range" min="0" max="100" id="alpha-'+k+'" value="'+Math.round((o.alpha?.[k]??PROG.opacity)*100)+'">').join('')}</div></details>
  <div class="set-btns" style="margin-top:8px">${command('resetView',tr('Сбросить позиции и размеры','Reset positions & sizes'))}</div>
  </div>

  <div class="set-sec"><h3>${tr('Синхронизация сохранений','Save Sync')}</h3>
  <div class="gridForm">
   ${tr('Папка сохранений','Save folder')}<div class="set-btns" style="width:100%"><input id="uRoot" style="flex:1" placeholder="${tr('По умолчанию (Saved Games/Falcom/Kai)','Default (Saved Games/Falcom/Kai)')}" value="${esc(PROG.saveRoot||'')}">${command('openSaveFolder',tr('📂 Открыть папку','📂 Open Folder'))}</div>
   ${command('scanSlots',tr('Обновить слоты','Refresh slots'))} ${menu(slotOpts,PROG.slot||'','uSlot')}
   ${tr('Интервал автопроверки','Auto-sync interval')}<div class="set-btns">${syncPresets} ${command('syncIntM','-1m')} ${command('syncIntP','+1m')} <small style="margin-left:4px">${m===0?tr('Выкл.','Off'):m+tr(' мин',' min')}</small></div>
  </div>
  <div class="gridForm">
   ${check('live',tr('Следить за папкой сохранений','Watch save folder'),o.live!==false)}
   ${check('uAutoStage',tr('Переключать этап при синхронизации','Auto-switch stage on sync'),!!PROG.autoSwitchStage)}
  </div>
  <p>${esc(lastTxt)}</p>
  <div class="set-btns">${command('syncNow',tr('Синхронизировать сейчас','Sync Save Now'),true)} ${command('unmuteAuto',tr('Вернуть автоотметки','Restore auto marks'))}</div>
  </div>

  <div class="set-sec"><h3>${tr('Окно, клавиши и ввод','Window, Hotkeys & Input')}</h3>
  <div class="gridForm">
   ${tr('Монитор (0 — главный)','Monitor (0 = main window)')}<input type="number" id="uMonitor" min="0" max="32" value="${Number(PROG.monitor||0)}">
   ${tr('Блок / скрыть (F1–F12)','Lock / hide keys (F1–F12)')}<div class="set-btns"><input id="uLockKey" type="number" min="1" max="12" style="width:72px" value="${PROG.keys?.[0]||9}"> / <input id="uHideKey" type="number" min="1" max="12" style="width:72px" value="${PROG.keys?.[1]||10}"></div>
   ${check('follow',tr('Только над окном игры','Only over game window'),!!o.follow)}
   ${check('pad',tr('Геймпад в режиме правки','Gamepad in edit mode'),!!o.pad)}
   ${check('discord','Discord Rich Presence',!!o.discord)}
   ${tr('Фильтр заголовка игры (пусто — авто)','Game title filter (blank = auto)')}<input id="gameTitle" maxlength="90" value="${esc(o.gameTitle||'')}">
  </div>
  <p>${tr('Клавиши применяются сразу. Смена монитора — при повторном открытии оверлея. LB/RB — этап, Y — журнал, X — карта, B — назад.','Keys apply immediately. Monitor applies when reopening HUD. LB/RB stage, Y journal, X map, B back.')}</p>
  </div>

  <div class="set-sec"><h3>${tr('Резервные копии','Backup & Data')}</h3>
  <div class="set-btns">${command('exportJson',tr('Экспорт JSON','Export JSON'))} <label class="action">${tr('Импорт JSON','Import JSON')}<input hidden type="file" id="uImport" accept=".json"></label> ${command('openProfilesFolder',tr('📂 Папка профилей','📂 Open Profiles Folder'))} ${command('openDataFolder',tr('📂 Папка данных','📂 Open Data Folder'))}</div>
  </div>

  <div class="set-btns">${command('saveSettings',tr('Сохранить и применить','Save & Apply'),true)}</div>`;
 }else if(currentTab==='editor'){
  const a=rows(),t=a.find(t=>t.id===selectedItem)||a[0],x=t?.extra||{};selectedItem=t?.id||'';
  bar+=menu(a.map(t=>[t.id,displayName(t)]),selectedItem,'editSelect');
  html=`<div class="gridForm">${tr('Название','Name')}<input id="rename" maxlength="140" value="${esc(displayName(t))}">${tr('Подсказка','Hint')}<input id="hint" maxlength="500" value="${esc(x.hint||t?.loc||'')}">${tr('Срок и условия','Deadline & conditions')}<input id="deadline" maxlength="300" value="${esc(x.deadline||'')}">${tr('Личная заметка','Profile note')}<textarea id="note" maxlength="900">${esc(PROG.notes?.[selectedItem]||'')}</textarea>
  ${t?.kind==='enemies'?'Battle Notes ID':'Item ID'}<input type="number" id="linkId" min="0" max="${t?.kind==='enemies'?1023:4999}" value="${Number.isInteger(x.item??x.rec??t?.rec)?(x.item??x.rec??t.rec):''}"></div>
  <p>${tr('Заметка относится к профилю. Остальные изменения общие. После правки ID нажмите «Синхр.».','Notes are private to the profile. Other edits are shared. Sync after changing IDs.')}</p>
  ${command('saveEdit',tr('Записать','Save'),true)} ${command('undoEdit',tr('Сбросить правки','Revert entry'))}
  <h3>${tr('Добавить противника','Add enemy')}</h3><input id="enemyName" placeholder="Name" maxlength="120"> <input type="number" id="enemyId" placeholder="ID" min="0" max="1023"> ${command('addEnemy','+')}
  <h3>${tr('Привязать код карты к этапу','Map code override')}</h3><input id="locCode" maxlength="16" value="${esc(PROG.snapshot?.location_code||'')}"> ${command('setLoc',tr('Связать','Link'))} ${command('unlink',tr('Отвязать','Unlink'))}`;
 }else{
  html=`<article>Windows x64 · KaiGlossary 2.10.10 · WebView2<br>${esc(layoutKey)} · ${esc(PROG.lastSyncSlot||'—')} · ${timeText(PROG.lastSyncEpoch)}<br>${esc(PROG.saveRoot||'Saved Games / Falcom / Kai')} · ${esc(PROG.slot||'Latest')}<br>CRC · ${PROG.snapshot?.crc_ok?'OK':'—'} · ${esc(PROG.snapshot?.location_code||'—')}<br>${tr('Записи врагов','Enemy IDs')} · ${esc(PROG.snapshot?.recs?.join(', '))}</article><pre id="logText"></pre>`;
  Promise.all([fetch('/api/log').then(r=>r.json()),fetch('/api/hotkey_status').then(r=>r.json())]).then(([log,hk])=>setText('logText',[hk.warning,...log].filter(Boolean).join('\n')||'OK'));
 }
 if(['items','overview'].includes(currentTab)&&catalog.hints[PROG.stageIdx])html='<article>⚑ '+esc(tr(...catalog.hints[PROG.stageIdx]))+'</article>'+html;
 tools.innerHTML=bar;main.innerHTML=html||'<p>'+tr('Здесь пока нет записей.','No entries.')+'</p>';
 if(prev==='searchJournal'){$(prev)?.focus();$(prev)?.setSelectionRange(filterText.length,filterText.length)}
 main.scrollTop=offset;
}

async function saveCustom(next){
 if(custom.error)throw Error(custom.error);
 await post('custom',next);custom=next;buildStages();render();draw();showToast(tr('Сохранено','Saved'));
}
async function profile(name,create){
 if(syncing)return showToast(tr('Идёт синхронизация','Sync in progress'),'warn');
 await flush();const data=await post('profile',{name,new:create,ng:!!$('ng')?.checked});
 PROG=data.prog;$('hub').close();loadView();openTab('overview');
}
$('hub').oninput=e=>{
 if(e.target.id==='searchJournal'){filterText=e.target.value;draw()}
 if(e.target.id==='uOpR'){PROG.opacity=Number(e.target.value)/100;opt().alpha={};setText('uOpV',e.target.value+'%');applyTheme();queueSave();}
};
$('hub').onchange=async e=>{
 const x=e.target;
 if(x.dataset.mark){toggleCheck(x.dataset.mark);draw()}
 if(x.id==='group'){recordGroup=x.value;subGroupFilter='';draw()}
 if(x.id==='jump'){go(+x.value);draw()}
 if(x.id==='editSelect'){selectedItem=x.value;draw()}
 if(x.id==='missing'){filterMissing=x.checked;draw()}
 if(x.id==='uImport'){
  const f=x.files[0];x.value='';
  if(!f||!confirm(tr('Заменить все профили и настройки из JSON? Будет создана резервная копия.','Replace all profiles from JSON? The current file is backed up.')))return;
  try{
   if(f.size>8388608)throw Error('File too large');
   await flush();const data=await post('import',JSON.parse(await f.text()));
   PROG=data.prog;loadView();draw();showToast(tr('Импортировано.','Imported.'));
  }catch(err){showToast(err.message,'err')}
 }
};
$('hub').onclick=async e=>{
 const b=e.target.closest('button');if(!b)return;
 const c=b.dataset.cmd,o=opt(),v=id=>$(id).value.trim();
 try{
 if(b.dataset.grpKey){
  const si=+b.dataset.grpStage;
  if(si<=stageCap()){go(si,true);openTab('items');subGroupFilter=b.dataset.grpKey;draw()}
  return;
 }
 if(b.dataset.recCat!==undefined){
  recordGroup=b.dataset.recCat;draw();return;
 }
 if(b.dataset.jump){
  const item=STAGES.flatMap((s,i)=>rows(i)).find(t=>t.id===b.dataset.jump);
  if(item&&item.stage<=stageCap()){go(item.stage,true);openTab('items');recordGroup=item.kind;filterText=displayName(item);draw()}
  return
 }
 if(b.dataset.profile)return await profile(b.dataset.profile,false);
 if(b.dataset.edit){selectedItem=b.dataset.edit;return openTab('editor')}
 if(tabs.includes(c))return openTab(c);
 if(c==='close')return $('hub').close();
 if(c==='clearSub'){subGroupFilter='';draw();return}
 if(c==='create')return await profile(v('newName'),true);
 if(c.startsWith('stage-')){if(go(+c.slice(6)))openTab('items');return}
 if(c.startsWith('continue-')){go(+c.slice(9),true);openTab('items');return}
 if(c==='map'){if(!STAGES[PROG.stageIdx].maps.length)return showToast(tr('Для этапа нет карты','No map for stage'),'warn');$('hub').close();$('mapZoom').click();return}
 if(c==='fontMinus'){stepFont(-1);return}
 if(c==='fontPlus'){stepFont(1);return}
 if(c.startsWith('setInt-')){PROG.syncIntervalMin=+c.slice(7);scheduleAutoSync();queueSave();draw();return}
 if(c==='syncIntM'){PROG.syncIntervalMin=Math.max(0,(PROG.syncIntervalMin??10)-1);scheduleAutoSync();queueSave();draw();return}
 if(c==='syncIntP'){PROG.syncIntervalMin=Math.min(120,(PROG.syncIntervalMin??10)+1);scheduleAutoSync();queueSave();draw();return}
 if(c==='scanSlots'){await refreshSlotList(v('uRoot'));showToast(tr('Список слотов обновлён','Slots refreshed'));return}
 if(c==='openSaveFolder'){await post('open_folder',{kind:'save',root:v('uRoot')});return}
 if(c==='openProfilesFolder'){await post('open_folder',{kind:'profiles'});return}
 if(c==='openDataFolder'){await post('open_folder',{kind:'data'});return}
 if(c==='syncNow'){await doSync(true);draw();return}
 if(c==='unmuteAuto'){await flush();PROG=(await post('restore_auto')).prog;render();draw();showToast(tr('Автоотметки восстановлены','Automatic marks restored'));return}
 if(c==='exportJson'){await flush();const data=await post('export');showToast(data.msg);return}
 if(c==='resetView'){PROG.positions={};PROG.hiddenPanels={};PROG.sizes={};o.alpha={};adaptLayout();render();queueSave();draw();return}
 if(c==='saveSettings'){
  const keys=[+$('uLockKey').value,+$('uHideKey').value];
  const monitor=+$('uMonitor').value;
  if(keys[0]===keys[1]||keys.some(k=>!Number.isInteger(k)||k<1||k>12)||!Number.isInteger(monitor)||monitor<0||monitor>32)return showToast(tr('Выберите разные клавиши F1–F12 и монитор 0–32','Choose distinct keys F1–F12 and monitor 0–32'),'err');
  remapLayout();
  o.lang=v('language');o.mode=v('viewMode');o.duration=num(+v('duration'),0,30);o.gameTitle=v('gameTitle');
  for(const k of ['pad','warn','live','spoiler','magnet','follow','discord','showSaveTag','showPlugins'])o[k]=$(k).checked;
  o.alpha={};for(const k of panelNames)if(+v('alpha-'+k)!==Math.round(PROG.opacity*100))o.alpha[k]=+v('alpha-'+k)/100;
  PROG.hideDone=$('uHideDone').checked;
  PROG.autoSwitchStage=$('uAutoStage').checked;
  const srcChanged=PROG.saveRoot!==v('uRoot')||PROG.slot!==$('uSlot').value;
  PROG.saveRoot=v('uRoot');PROG.slot=$('uSlot').value;PROG.keys=keys;PROG.monitor=monitor;
  activeKeys=keys;window.onLockChange(false);
  if(srcChanged)SNAP=null;
  adaptLayout();queueSave();await flush();render();draw();showToast(tr('Настройки сохранены','Settings saved'));return
 }
 const next=structuredClone(custom);next.locations??={};const stage=PROG.stageIdx;
 if(c==='saveEdit'||c==='undoEdit'){
  const t=rows().find(x=>x.id===selectedItem);if(!t)return;
  if(c==='undoEdit'){delete next.entries[t.id];delete PROG.notes[t.id]}
  else{
   const a={stage,kind:t.kind,name:v('rename'),hint:v('hint'),deadline:v('deadline')};
   if(v('linkId')){if(!$('linkId').checkValidity())throw Error('Invalid ID');a[t.kind==='enemies'?'rec':'item']=+v('linkId')}
   next.entries[t.id]=a;PROG.notes[t.id]=v('note');
  }
  await post('settings',{notes:PROG.notes});return await saveCustom(next)
 }
 if(c==='addEnemy'){
  if(!v('enemyName')||!v('enemyId')||!$('enemyId').checkValidity())throw Error('Name / ID');
  selectedItem='custom:'+crypto.randomUUID();next.entries[selectedItem]={name:v('enemyName'),rec:+v('enemyId'),kind:'enemies',stage};return await saveCustom(next)
 }
 if(c==='setLoc'||c==='unlink'){
  const code=v('locCode');if(!/^[a-zA-Z]\d[a-zA-Z0-9_]*$/.test(code))throw Error('Invalid map ID');
  if(c==='setLoc')next.locations[code]=stage;else delete next.locations[code];return await saveCustom(next)
 }
 }catch(err){showToast(err.message,'err')}
};
function markers(){return (PROG.markers??={})[mapKey]??catalog.pins[mapKey]??[]}
function transformMap(){
 const img=$('mzImg'),view=$('mapView'),wrap=$('mapPlane');
 const factor=Math.min(view.clientWidth/(img.naturalWidth||1),view.clientHeight/(img.naturalHeight||1)) * zoom;
 const w=factor*img.naturalWidth,h=factor*img.naturalHeight;
 panX=num(panX,-w*.5,w*.5);panY=num(panY,-h*.5,h*.5);
 Object.assign(wrap.style,{width:w+'px',height:h+'px',left:((view.clientWidth-w)/2+panX)+'px',top:((view.clientHeight-h)/2+panY)+'px'});
}
function drawMap(){
 if(!catalog||$('mapModal').style.display!=='flex')return;
 const cur=typeof activeModalMap==='function'?activeModalMap():null;
 const si=cur?cur.item.stageIdx:PROG.stageIdx, mi=cur?cur.item.mapIdx:MAP_IDX;
 const key=si+'-'+mi,items=rows(si);
 if(key!==mapKey){
  zoom=1;panX=panY=0;mapKey=key;$('pinInfo').onclick=null;$('pinAdd').checked=false;
  $('pinTarget').innerHTML=option('',tr('Своя метка','Own pin'),'')+items.map(t=>option(t.id,(t.num||'')+' '+displayName(t),null)).join('');
  $('pinFilter').innerHTML=option('',tr('Все','All'),'')+[...kinds,'note','shop'].map((k,i)=>option(k,groups()[i]||[tr('Заметка','Note'),tr('Магазин','Shop')][i-5],null)).join('');
  setText('pinInfo',tr('Колесо — масштаб. Перетащите карту. Клик по точке — описание.','Scroll to zoom. Drag to pan. Click a pin for details.'));
 }
 const g=$('pinFilter').value;
 $('pinLayer').innerHTML=markers().map((p,i)=>{
  const t=items.find(a=>a.id===p.id),done=t&&isDone(t.id);
  if(g&&p.kind!==g||done&&$('pinHide').checked)return '';
  return `<button data-pin="${i}" class="pin ${done?'done':kinds.includes(p.kind)||p.kind==='shop'?p.kind:'note'}" style="left:${num(+p.x,0,1)*100}%;top:${num(+p.y,0,1)*100}%" title="${esc(t?displayName(t):p.label||tr('Сундук без привязки','Unlinked chest'))}">${done?'✓':t?.num?.split('/')[0]||i+1}</button>`
 }).join('');transformMap();
}
async function storePins(a){
 PROG.markers[mapKey]=a;await post('settings',{markers:PROG.markers});drawMap()
}
function pinFrom(x,y){
 const t=rows().find(t=>t.id===$('pinTarget').value);
 return {x,y,id:t?.id||'',kind:t?.kind||$('pinKind').value,label:$('pinLabel').value.trim()};
}
$('mapView').onwheel=e=>{e.preventDefault();zoom=num(zoom*(e.deltaY<0?1.18:1/1.18),1,7);transformMap()};
$('mapFit').onclick=()=>{zoom=1;panX=panY=0;transformMap()};
$('mzImg').onload=transformMap;
$('pinFilter').onchange=$('pinHide').onchange=drawMap;
let drag;
$('mapView').onpointerdown=e=>{
 if(e.target.closest('button'))return;
 drag=[e.clientX,e.clientY,panX,panY];e.currentTarget.setPointerCapture(e.pointerId)
};
$('mapView').onpointermove=e=>{if(drag){panX=drag[2]+e.clientX-drag[0];panY=drag[3]+e.clientY-drag[1];transformMap()}};
$('mapView').onpointerup=e=>{
 if(!drag)return;
 const tap=Math.hypot(e.clientX-drag[0],e.clientY-drag[1])<4;drag=null;
 if(tap&&$('pinAdd').checked){
  const r=$('mapPlane').getBoundingClientRect(),x=(e.clientX-r.left)/r.width,y=(e.clientY-r.top)/r.height;
  if(x>=0&&x<=1&&y>=0&&y<=1){storePins([...markers(),pinFrom(x,y)]);$('pinAdd').checked=false}
 }
};
$('mapView').onpointercancel=()=>drag=null;
$('mapView').onclick=e=>{
 const b=e.target.closest('[data-pin]');if(!b)return;
 const i=+b.dataset.pin,p=markers()[i],t=rows().find(x=>x.id===p.id);
 const isChestPin=p.kind==='chests'||(t&&t.kind==='chests');
 const delBtn=isChestPin?`<span style="font-size:11px;color:#ffd47c;margin-left:6px" title="${esc(tr('Метка сундука защищена от удаления','Chest pin protected'))}">&#128274;</span>`:command('remove',tr('Удалить','Delete'));
 $('pinInfo').innerHTML=esc(t?displayName(t)+' · '+(t.loc||t.notes||t.ty||''):p.label||tr('Выберите пункт в списке и нажмите «Связать»','Choose an entry, then Link'))+' '+(t?command('done',isDone(t.id)?tr('Снять','Undo'):tr('Готово','Done')):'')+command('link',tr('Связать','Link'))+delBtn;
 $('pinInfo').onclick=ev=>{
  const c=ev.target.dataset.cmd;if(!c)return;
  const a=markers().slice();
  if(c==='done'){toggleCheck(p.id);drawMap()}
  if(c==='link'){a[i]=pinFrom(p.x,p.y);storePins(a)}
  if(c==='remove'){
   if(isChestPin){showToast(tr('Метки сундуков нельзя удалить','Treasure chest pins cannot be deleted'),'warn');return}
   a.splice(i,1);storePins(a)
  }
  $('pinInfo').textContent='';
 }
};
$('pinReset').onclick=()=>{if(confirm(tr('Восстановить исходные точки этой карты?','Reset pins on this map?'))){storePins(catalog.pins[mapKey]||[]);$('pinInfo').textContent=''}};
$('btnMode').onclick=changeMode;if($('btnProf'))$('btnProf').onclick=()=>openTab('profiles');
window.addEventListener('keydown',e=>{if(e.key==='Escape'&&!opened()){ $('mapModal').style.display='none'}});
window.kaiLive=()=>{if(PROG.syncIntervalMin>0)doSync(false)};
setInterval(()=>{
 if(!catalog||document.hidden||!opt().pad||document.body.classList.contains('locked')||!navigator.getGamepads)return;
 const gp=Array.from(navigator.getGamepads()).find(Boolean);if(!gp)return;
 const down=gp.buttons.map(b=>b.pressed),hit=i=>down[i]&&!previousPad[i];previousPad=down;
 if(hit(1)){if(opened())$('hub').close();else{$('mapModal').style.display='none'}return}
 if(hit(3))return openTab('overview');
 if(opened()){
  const idx=tabs.indexOf(currentTab);
  if(hit(14)||hit(15))openTab(tabs[(idx+(hit(15)?1:tabs.length-1))%tabs.length]);
  if(hit(12)||hit(13))$('journalBody').scrollBy(0,hit(13)?160:-160);return
 }
 if(hit(2))$('mapZoom').click();
 if(hit(4)||hit(5))$($('mapModal').style.display==='flex'?(hit(4)?'mzPrev':'mzNext'):(hit(4)?'btnPrev':'btnNext')).click()
},90);
function setPanel(k,html){
 const el=$('body-'+k);
 if(el.lastHtml!==html){el.innerHTML=html;el.lastHtml=html}
 else for(const cb of el.querySelectorAll('input[data-cid]'))cb.checked=isDone(cb.dataset.cid)
}
const inJournal=window.parent!==window&&location.search.includes('journal');
const directMapMode=inJournal&&new URLSearchParams(location.search).get('tab')==='map';
function openMapDirectly(){
 if(!STAGES[PROG.stageIdx]?.maps?.length){
  const fallback=STAGES.findIndex((s,idx)=>idx<=stageCap()&&s.maps&&s.maps.length);
  if(fallback>=0){PROG.stageIdx=fallback;MAP_IDX=0;render();}
 }
 if(!STAGES[PROG.stageIdx]?.maps?.length){
  openTab('overview');showToast(tr('Для доступных этапов нет карты','No map available for unlocked stages'),'warn');return;
 }
 $('mapModal').style.display='flex';renderMap();
}
if(inJournal){
 $('hub').addEventListener('close',()=>setTimeout(async()=>{
  if(opened()||$('mapModal').style.display==='flex')return;
  try{await flush()}catch(e){openTab('log');return}parent.postMessage('journal-close',location.origin)
 },10));
 $('mzClose').addEventListener('click',async()=>{
  if(directMapMode){try{await flush()}catch(_){}parent.postMessage('journal-close',location.origin);return}
  openTab('overview');
 });
 const restoreJournal=()=>{
  if(opened()||$('mapModal').style.display==='flex')return;
  if(directMapMode){flush().catch(()=>{}).finally(()=>parent.postMessage('journal-close',location.origin));return}
  openTab('overview');
 };
 new MutationObserver(restoreJournal).observe($('mapModal'),{attributes:true,attributeFilter:['style']});
}
function translateControls(){
 const dict={'Hide done':'Скрыть готовые','🏆 Next Trophy Milestone':'🏆 Ближайшие трофеи'};
 for(const root of [$('chkHide').parentNode,$('panel-trophy').querySelector('.phdr')]){
  const walker=document.createTreeWalker(root,4);
  while(walker.nextNode()){
   const n=walker.currentNode,k=n.textContent.trim();
   const key=Object.keys(dict).find(en=>en===k||dict[en]===k);
   if(key)n.textContent=n.textContent.replace(k,ru()?dict[key]:key);
  }
 }
 setText('ph',tr('Скрыть готовые','Hide done'));setText('pa',tr('Добавить','Add pin'));setText('pinReset',tr('Сброс','Reset'));
 $('pinLabel').placeholder=tr('Текст','Label');
 Array.from($('pinKind').options).forEach((el,i)=>el.textContent=tr(['Заметка','Магазин','Сундук','Задание','Враг'][i],['Note','Shop','Chest','Quest','Enemy'][i]));
}
