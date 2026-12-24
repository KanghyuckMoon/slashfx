// The playground: settings on the page become the same two files the command line reads, and workers draw them.
{
const $ = id => document.getElementById(id);
const dec = new TextDecoder();

// ---- words

const words = {
  en: {
    lead: 'Make a sword slash from a few numbers.', element: 'Element', path: 'Swing', undo: 'Undo', reset: 'Reset', dice: 'Surprise me',
    matter: 'Matter', colour: 'Colours', motion: 'Swing shape and time', mirror: 'Swing the other way', layers: 'Fine control',
    layersSay: 'Worked out from the matter above. Move one to fix it by hand; double-click its name to let go.',
    mix: 'Fire and liquid are mixing here, which looks like neither. Move glow, roughness or weight a little.',
    export: 'Flipbook', exportSay: 'A transparent sheet of the whole slash for Unity, Godot and others.', cell: 'Picture size', grid: 'Pictures',
    straight: 'Straight alpha (most engines want this off)', ground: 'Include marks on the floor', make: 'Make flipbook', save: 'Save zip',
    files: 'Settings files', copy: 'Copy', copied: 'Copied', play: 'Play', pause: 'Pause', scrub: 'Time', speed: 'Speed',
    start: 'Starting the generator', failed: 'This browser could not start the generator.', making: 'Making', packing: 'Packing', old: 'Settings changed since this sheet was made.',
    saved: 'Saved', unsaved: 'It was not saved.', nosave: 'Files cannot be saved in this view. Open the page in a browser.', empty: 'Nothing to draw with these settings.',
    ink: { body: 'Body', dark: 'Shadow', edge: 'Edge', core: 'Core', floor: 'Floor' },
    el: { fire: 'Fire', water: 'Water', lightning: 'Lightning', crystal: 'Crystal', light: 'Light', poison: 'Poison', shadow: 'Shadow' },
    pa: { sweep: 'Sweep', spin: 'Spin', rising: 'Rising', falling: 'Falling', overhead: 'Overhead' },
    tr: { solidity: ['Solidity', 'Glass and ice that break into shards'], fluidity: ['Fluidity', 'Sheets of liquid, splashes, drops'], energy: ['Energy', 'Lines of light, bolts, sparks'], weight: ['Weight', 'Pieces fall (+) or rise (−)'], sharpness: ['Sharpness', 'Pointed or round'], glow: ['Glow', 'Light given off; low turns to smoke'], turbulence: ['Roughness', 'Ragged edges, curls, smoke'] },
    mo: { tilt: ['Tilt', '°'], height: ['Height', ' m'], blade: ['Blade length', '×'], swing: ['Swing time', ' s'], after: ['Fade time', ' s'], hit: ['Hit moment', ''] },
    la: {},
  },
  ko: {
    lead: '숫자 몇 개로 베기 이펙트를 만듭니다.', element: '속성', path: '궤적', undo: '되돌리기', reset: '처음 값으로', dice: '아무거나',
    matter: '성질', colour: '색', motion: '휘두르는 모양과 시간', mirror: '반대 방향으로 휘두르기', layers: '세부 값',
    layersSay: '위의 성질에서 자동으로 정해진 값입니다. 움직이면 그 값으로 고정되고, 이름을 두 번 누르면 다시 자동이 됩니다.',
    mix: '지금은 불과 액체가 섞여 어느 쪽으로도 보이지 않는 구간입니다. 빛남, 거칠기, 무게 가운데 하나를 조금 옮겨 보세요.',
    export: '플립북', exportSay: '유니티와 고도 등에서 쓰는, 배경이 투명한 그림 한 장입니다.', cell: '한 칸 크기', grid: '칸 수',
    straight: '일반 알파로 저장 (보통은 끕니다)', ground: '바닥 자국도 넣기', make: '플립북 만들기', save: 'ZIP 내려받기',
    files: '설정 파일', copy: '복사', copied: '복사했습니다', play: '재생', pause: '멈춤', scrub: '시간', speed: '빠르기',
    start: '생성기를 켜는 중입니다', failed: '이 브라우저에서는 생성기를 켤 수 없습니다.', making: '만드는 중', packing: '묶는 중', old: '이 플립북을 만든 뒤에 값이 바뀌었습니다.',
    saved: '저장했습니다', unsaved: '저장하지 않았습니다.', nosave: '이 화면에서는 파일을 저장할 수 없습니다. 브라우저에서 페이지를 열어 주세요.', empty: '이 값으로는 그릴 것이 없습니다.',
    ink: { body: '몸통', dark: '그늘', edge: '테두리', core: '중심', floor: '바닥' },
    el: { fire: '불', water: '물', lightning: '번개', crystal: '수정', light: '빛', poison: '독', shadow: '그림자' },
    pa: { sweep: '가로 베기', spin: '회전 베기', rising: '올려 베기', falling: '비껴 베기', overhead: '내려치기' },
    tr: { solidity: ['단단함', '유리나 얼음처럼 조각으로 깨집니다'], fluidity: ['흐름', '물결, 물보라, 물방울'], energy: ['에너지', '빛줄기, 번개, 불똥'], weight: ['무게', '조각이 떨어지거나(+) 떠오릅니다(−)'], sharpness: ['날카로움', '뾰족하거나 둥급니다'], glow: ['빛남', '내는 빛. 낮으면 연기가 됩니다'], turbulence: ['거칠기', '찢긴 가장자리, 소용돌이, 연기'] },
    mo: { tilt: ['기울기', '°'], height: ['높이', ' m'], blade: ['칼 길이', '배'], swing: ['휘두르는 시간', '초'], after: ['사라지는 시간', '초'], hit: ['맞는 순간', ''] },
    la: { facets: '깎인 면', sheet: '물막', lines: '빛줄기', burn: '불길', bolts: '번개 갈래', edges: '가장자리 선', shards: '파편', splash: '물보라', claws: '물줄기 갈퀴', droplets: '방울', sparks: '불똥', wisps: '연기', glints: '반짝임', haze: '안개빛', star: '타격 별빛', flash: '타격 섬광', ring: '충격 고리', swirl: '바닥 소용돌이', pool: '바닥 빛', dim: '주변 어둡게', aura: '둘레 빛', crest: '물마루', emission: '밝기', opacity: '진하기', gravity: '중력', drag: '공기 저항', spread: '퍼짐', curl: '휘말림', jagged: '들쭉날쭉', break_start: '부서지기 시작', break_span: '부서지는 길이', iridescence: '무지갯빛' },
  },
  ja: {
    lead: '数字をいくつか動かして斬撃エフェクトを作ります。', element: '属性', path: '軌道', undo: '元に戻す', reset: '初期値', dice: 'おまかせ',
    matter: '性質', colour: '色', motion: '振りの形と時間', mirror: '反対向きに振る', layers: '細かい値',
    layersSay: '上の性質から自動で決まった値です。動かすとその値に固定され、名前をダブルクリックすると自動に戻ります。',
    mix: '火と液体が混ざり、どちらにも見えない範囲です。輝き、荒さ、重さのどれかを少し動かしてください。',
    export: 'フリップブック', exportSay: 'UnityやGodotなどで使える、背景が透明な一枚の連続画像です。', cell: '1コマの大きさ', grid: 'コマ数',
    straight: 'ストレートアルファで保存（通常はオフ）', ground: '床の跡も入れる', make: 'フリップブックを作る', save: 'ZIPを保存',
    files: '設定ファイル', copy: 'をコピー', copied: 'コピーしました', play: '再生', pause: '停止', scrub: '時間', speed: '速さ',
    start: '生成器を起動しています', failed: 'このブラウザでは生成器を起動できません。', making: '作成中', packing: 'まとめています', old: 'このフリップブックを作った後に値が変わりました。',
    saved: '保存しました', unsaved: '保存しませんでした。', nosave: 'この画面ではファイルを保存できません。ブラウザでページを開いてください。', empty: 'この値では描くものがありません。',
    ink: { body: '本体', dark: '影', edge: '縁', core: '中心', floor: '床' },
    el: { fire: '火', water: '水', lightning: '雷', crystal: '水晶', light: '光', poison: '毒', shadow: '影' },
    pa: { sweep: '横斬り', spin: '回転斬り', rising: '斬り上げ', falling: '袈裟斬り', overhead: '振り下ろし' },
    tr: { solidity: ['硬さ', 'ガラスや氷のように砕けます'], fluidity: ['流れ', '水の膜、しぶき、しずく'], energy: ['エネルギー', '光の筋、稲妻、火花'], weight: ['重さ', '欠片が落ちる（+）か浮く（−）か'], sharpness: ['鋭さ', '尖るか丸いか'], glow: ['輝き', '放つ光。低いと煙になります'], turbulence: ['荒さ', '裂けた縁、渦、煙'] },
    mo: { tilt: ['傾き', '°'], height: ['高さ', ' m'], blade: ['刃の長さ', '倍'], swing: ['振る時間', '秒'], after: ['消える時間', '秒'], hit: ['当たる瞬間', ''] },
    la: { facets: '結晶の面', sheet: '水の膜', lines: '光の筋', burn: '炎', bolts: '稲妻の枝', edges: '縁の線', shards: '破片', splash: 'しぶき', claws: '水流の爪', droplets: 'しずく', sparks: '火花', wisps: '煙', glints: 'きらめき', haze: '光のもや', star: '命中の星', flash: '命中の閃光', ring: '衝撃の輪', swirl: '床の渦', pool: '床の光', dim: '周囲を暗く', aura: '周りの光', crest: '波頭', emission: '明るさ', opacity: '濃さ', gravity: '重力', drag: '空気抵抗', spread: '広がり', curl: '巻き', jagged: 'ぎざぎざ', break_start: '崩れ始め', break_span: '崩れる長さ', iridescence: '虹色' },
  },
  zh: {
    lead: '调几个数字，就能做出斩击特效。', element: '属性', path: '轨迹', undo: '撤销', reset: '恢复初始值', dice: '随机',
    matter: '性质', colour: '颜色', motion: '挥动的形状与时间', mirror: '反方向挥动', layers: '细节数值',
    layersSay: '这些数值由上面的性质自动得出。拖动后会固定，双击名称可恢复自动。',
    mix: '现在处于火与液体混合、两边都不像的区间。请稍微调整发光、粗糙或重量。',
    export: '序列帧', exportSay: '一张背景透明的序列图，可用于 Unity、Godot 等引擎。', cell: '单格大小', grid: '格数',
    straight: '以直通 Alpha 保存（通常关闭）', ground: '包含地面痕迹', make: '生成序列帧', save: '下载 ZIP',
    files: '设置文件', copy: '复制', copied: '已复制', play: '播放', pause: '暂停', scrub: '时间', speed: '速度',
    start: '正在启动生成器', failed: '此浏览器无法启动生成器。', making: '生成中', packing: '正在打包', old: '生成这张序列帧之后数值已更改。',
    saved: '已保存', unsaved: '未保存。', nosave: '此界面无法保存文件，请在浏览器中打开页面。', empty: '这些数值没有可绘制的内容。',
    ink: { body: '主体', dark: '暗部', edge: '边缘', core: '核心', floor: '地面' },
    el: { fire: '火', water: '水', lightning: '雷电', crystal: '水晶', light: '光', poison: '毒', shadow: '暗影' },
    pa: { sweep: '横斩', spin: '回旋斩', rising: '上挑', falling: '斜斩', overhead: '下劈' },
    tr: { solidity: ['坚硬', '像玻璃和冰一样碎裂'], fluidity: ['流动', '水膜、水花、水滴'], energy: ['能量', '光线、闪电、火星'], weight: ['重量', '碎片下落（+）或上浮（−）'], sharpness: ['锋利', '尖锐或圆润'], glow: ['发光', '发出的光，低则变成烟'], turbulence: ['粗糙', '撕裂的边缘、漩涡、烟'] },
    mo: { tilt: ['倾斜', '°'], height: ['高度', ' m'], blade: ['刀长', '倍'], swing: ['挥动时间', '秒'], after: ['消散时间', '秒'], hit: ['命中时刻', ''] },
    la: { facets: '晶面', sheet: '水膜', lines: '光线', burn: '火焰', bolts: '闪电分叉', edges: '边缘线', shards: '碎片', splash: '水花', claws: '水流钩爪', droplets: '水滴', sparks: '火星', wisps: '烟', glints: '闪烁', haze: '光雾', star: '命中星光', flash: '命中闪光', ring: '冲击环', swirl: '地面漩涡', pool: '地面光', dim: '压暗周围', aura: '周围的光', crest: '浪尖', emission: '亮度', opacity: '浓度', gravity: '重力', drag: '空气阻力', spread: '扩散', curl: '卷曲', jagged: '锯齿', break_start: '开始破碎', break_span: '破碎时长', iridescence: '虹彩' },
  },
  'zh-tw': {
    lead: '調幾個數字，就能做出斬擊特效。', element: '屬性', path: '軌跡', undo: '復原', reset: '恢復初始值', dice: '隨機',
    matter: '性質', colour: '顏色', motion: '揮動的形狀與時間', mirror: '反方向揮動', layers: '細節數值',
    layersSay: '這些數值由上面的性質自動得出。拖動後會固定，按兩下名稱可恢復自動。',
    mix: '現在處於火與液體混合、兩邊都不像的區間。請稍微調整發光、粗糙或重量。',
    export: '序列圖', exportSay: '一張背景透明的連續圖，可用於 Unity、Godot 等引擎。', cell: '單格大小', grid: '格數',
    straight: '以直通 Alpha 儲存（通常關閉）', ground: '包含地面痕跡', make: '產生序列圖', save: '下載 ZIP',
    files: '設定檔', copy: '複製', copied: '已複製', play: '播放', pause: '暫停', scrub: '時間', speed: '速度',
    start: '正在啟動產生器', failed: '此瀏覽器無法啟動產生器。', making: '產生中', packing: '正在打包', old: '產生這張序列圖之後數值已變更。',
    saved: '已儲存', unsaved: '未儲存。', nosave: '此畫面無法儲存檔案，請在瀏覽器中開啟頁面。', empty: '這些數值沒有可繪製的內容。',
    ink: { body: '主體', dark: '暗部', edge: '邊緣', core: '核心', floor: '地面' },
    el: { fire: '火', water: '水', lightning: '雷電', crystal: '水晶', light: '光', poison: '毒', shadow: '暗影' },
    pa: { sweep: '橫斬', spin: '迴旋斬', rising: '上挑', falling: '斜斬', overhead: '下劈' },
    tr: { solidity: ['堅硬', '像玻璃和冰一樣碎裂'], fluidity: ['流動', '水膜、水花、水滴'], energy: ['能量', '光線、閃電、火星'], weight: ['重量', '碎片落下（+）或上浮（−）'], sharpness: ['鋒利', '尖銳或圓潤'], glow: ['發光', '發出的光，低則變成煙'], turbulence: ['粗糙', '撕裂的邊緣、漩渦、煙'] },
    mo: { tilt: ['傾斜', '°'], height: ['高度', ' m'], blade: ['刀長', '倍'], swing: ['揮動時間', '秒'], after: ['消散時間', '秒'], hit: ['命中時刻', ''] },
    la: { facets: '晶面', sheet: '水膜', lines: '光線', burn: '火焰', bolts: '閃電分叉', edges: '邊緣線', shards: '碎片', splash: '水花', claws: '水流鉤爪', droplets: '水滴', sparks: '火星', wisps: '煙', glints: '閃爍', haze: '光霧', star: '命中星光', flash: '命中閃光', ring: '衝擊環', swirl: '地面漩渦', pool: '地面光', dim: '壓暗周圍', aura: '周圍的光', crest: '浪尖', emission: '亮度', opacity: '濃度', gravity: '重力', drag: '空氣阻力', spread: '擴散', curl: '捲曲', jagged: '鋸齒', break_start: '開始破碎', break_span: '破碎時長', iridescence: '虹彩' },
  },
};
let store = {};
try { store = JSON.parse(localStorage.getItem('slashfx') || '{}'); } catch { }
// a page that shows this one inside itself says so in the address: #ja or #ja-embed
const [asked, embed] = location.hash.slice(1).split(/-(?=embed$)/);
const guess = n => /^zh/i.test(n) ? (/tw|hk|hant/i.test(n) ? 'zh-tw' : 'zh') : n.slice(0, 2);
let lang = [asked, store.lang, guess(navigator.language)].find(l => l in words) || 'en';
document.body.classList.toggle('embed', !!embed);
const t = k => words[lang][k];

// ---- workers

const crew = [], queue = [], waiting = new Map();
let serial = 0;
const feed = () => {
  for (const w of crew) {
    if (w.busy || !queue.length) continue;
    let best = 0;
    for (let i = 1; i < queue.length; i++) if (queue[i].rank < queue[best].rank) best = i;
    const job = queue.splice(best, 1)[0];
    w.busy = true;
    waiting.set(job.msg.id, { ...job, w });
    w.postMessage(job.msg);
  }
};
/** Run one operation; a lower rank goes first. Jobs of a `group` can be dropped while they wait. */
const ask = (op, args, { scene, bytes, rank = 1, group = '' } = {}) => new Promise((ok, no) => {
  queue.push({ rank, group, ok, no, msg: { id: ++serial, op, args, bytes, key: scene?.key, files: scene?.files } });
  feed();
});
const drop = group => { for (let i = queue.length; i--;) if (queue[i].group === group) queue.splice(i, 1); };
const heard = ({ data }) => {
  const job = waiting.get(data.id);
  waiting.delete(data.id);
  job.w.busy = false;
  feed();
  data.error === undefined ? job.ok(data.out) : job.no(new Error(data.error));
};

// ---- settings

const TRAITS = { solidity: 0, fluidity: 0, energy: 0, weight: -1, sharpness: 0, glow: 0, turbulence: 0 }; // name: least value
const MOVE = { tilt: [-60, 60, 1], height: [-0.6, 0.8, 0.05], blade: [0.5, 1.8, 0.05], swing: [0.12, 0.9, 0.01], after: [0.3, 1.8, 0.05], hit: [0.1, 0.9, 0.01] };
const RANGE = { emission: [0, 2.5], opacity: [0, 1], gravity: [-3, 3], drag: [0, 6], spread: [0, 2.5], break_start: [0, 1], break_span: [0.05, 1] };
let presets, state, look = {}, past = [];

const elementOf = name => { const e = presets.elements[name]; return { element: name, traits: { ...e.traits }, colours: structuredClone(e.colours), layers: { ...e.layers } }; };
const moveOf = name => { const p = presets.paths[name]; return { path: name, move: { tilt: 0, height: 0, blade: 1, swing: p.swing, after: +(p.life - p.swing).toFixed(2), hit: p.hit, mirror: false } }; };

const n = v => { const s = (+v).toFixed(4).replace(/\.?0+$/, ''); return s.includes('.') ? s : (s === '-0' ? '0' : s) + '.0'; };
const list = v => `[${v.map(n).join(', ')}]`;

const elementText = s => [
  `name = "${s.element}"`, '[traits]', ...Object.entries(s.traits).map(([k, v]) => `${k} = ${n(v)}`),
  '[colours]', ...Object.entries(s.colours).map(([k, v]) => `${k} = ${JSON.stringify(v)}`),
  ...(Object.keys(s.layers).length ? ['[layers]', ...Object.entries(s.layers).map(([k, v]) => `${k} = ${n(v)}`)] : []), ''].join('\n');

/** Where the blade is over the floor at a share of the path. */
const under = (keys, at) => {
  const f = at * (keys.length - 1), i = Math.min(Math.floor(f), keys.length - 2), u = f - i;
  const p = k => [0, 2].map(a => k.base[a] + (k.tip[a] - k.base[a]) * 0.85);
  const a = p(keys[i]), b = p(keys[i + 1]);
  return a.map((v, j) => v + (b[j] - v) * u);
};
const bend = s => {
  const p = presets.paths[s.path], m = s.move, side = m.mirror ? -1 : 1, a = m.tilt * Math.PI / 180;
  const [px, , pz] = p.player, up = 1.2;
  const turn = ([x, y, z]) => { const dx = (x - px) * side, dy = y - up; return [px + dx * Math.cos(a) - dy * Math.sin(a), Math.max(0.06, up + dx * Math.sin(a) + dy * Math.cos(a) + m.height), z]; };
  const key = p.key.map(k => ({ base: turn(k.base), tip: turn(k.base.map((v, i) => v + (k.tip[i] - v) * m.blade)) }));
  // the target stays as far from the blade as it was
  const was = under(p.key, p.hit), now = under(key, m.hit);
  const target = [now[0] + (p.target[0] - was[0]) * side, 0, now[1] + p.target[2] - was[1]];
  return { key, player: [px, 0, pz], target };
};
const pathText = s => {
  const b = bend(s), m = s.move;
  return [`swing = ${n(m.swing)}`, `life = ${n(m.swing + m.after)}`, `hit = ${n(m.hit)}`, `player = ${list(b.player)}`, `target = ${list(b.target)}`,
    ...b.key.flatMap(k => ['[[key]]', `base = ${list(k.base)}`, `tip = ${list(k.tip)}`]), ''].join('\n');
};
let sceneKey = 0;
const sceneOf = s => ({ key: ++sceneKey, files: [pathText(s), elementText(s)] });

// ---- picture: one frame at once while a hand is on a slider, then the whole slash small, then sharper

const view = $('view'), ctx = view.getContext('2d');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
let scene, frames = [], count = 24, playing = !calm, hold = true, still = null, clock = 0.36, last = 0, liveBusy = false, liveDirty = false, settle, done = 0, whole = 1;

const picture = (rgba, w, h) => createImageBitmap(new ImageData(new Uint8ClampedArray(rgba.buffer), w, h));
const nearest = k => { for (let d = 0; d < frames.length; d++) { if (frames[k - d]) return frames[k - d].img; if (frames[k + d]) return frames[k + d].img; } };
const at = () => Math.min(count - 1, Math.floor(clock * count));
const shown = () => { const img = hold ? still : nearest(at()); if (img) { ctx.imageSmoothingQuality = 'high'; ctx.drawImage(img, 0, 0, view.width, view.height); } };

const live = async () => {
  if (liveBusy) { liveDirty = true; return; }
  liveBusy = true;
  do {
    liveDirty = false;
    const s = scene;
    try { still = await picture(await ask('shot', [playing ? 0.36 : clock, 320, 180, 1], { scene: s, rank: 0 }), 320, 180); $('note').textContent = ''; if (hold) shown(); }
    catch (e) { if (s === scene) $('note').textContent = e.message; }
  } while (liveDirty);
  liveBusy = false;
};
const progress = () => { $('work').firstChild.style.width = done >= whole ? 0 : `${100 * done / whole}%`; };

const fill = async () => {
  const s = scene;
  ask('facts', [], { scene: s, rank: 0 }).then(b => { if (s === scene) { look = JSON.parse(dec.decode(b)).look; showLayers(); } }, () => { });
  const life = state.move.swing + state.move.after, m = Math.max(16, Math.min(40, Math.round(life * 24)));
  const next = Array(m);
  // the middle of the swing first, then outwards
  const order = [...next.keys()].sort((a, b) => Math.abs(a - m * 0.35) - Math.abs(b - m * 0.35));
  done = 0; whole = m * 4; progress();
  for (const [w, h, weight, rank] of [[320, 180, 1, 2], [640, 360, 3, 2.8]]) {
    await Promise.all(order.map(async k => {
      const img = await picture(await ask('shot', [(k + 0.5) / m, w, h, 1], { scene: s, rank, group: 'fill' }), w, h).catch(() => null);
      if (s !== scene || !img) return;
      next[k] = { img };
      done += weight; progress();
      if (!hold && !playing) shown();
    }));
    if (s !== scene) return;
    if (hold) { frames = next; count = m; hold = false; if (playing) clock = 0; shown(); }
  }
  done = whole; progress();
};
/** The settings changed: show it at once, and draw the rest when the hand rests. */
const changed = (keep = true) => {
  if (keep) { past.push(kept); if (past.length > 100) past.shift(); }
  kept = JSON.stringify(state);
  scene = sceneOf(state);
  drop('fill');
  hold = true;
  live();
  clearTimeout(settle);
  settle = setTimeout(fill, 280);
  $('undo').disabled = !past.length;
  document.documentElement.style.setProperty('--hot', readable(state.colours.edge || state.colours.body[0]));
  const f = state.traits, burn = f.glow * f.turbulence;
  $('mix').hidden = !(burn > 0.4 && burn < 0.5 && f.weight < -0.25);
  if (made) $('made').textContent = t('old');
  showText();
  remember();
};
let kept;
const remember = () => { try { localStorage.setItem('slashfx', JSON.stringify({ lang, state })); } catch { } };
/** The accent follows the slash, light enough to read on the dark page. */
const readable = hex => {
  let c = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
  const lum = () => c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
  while (lum() < 135) c = c.map(v => v + (255 - v) * 0.15);
  return `rgb(${c.map(Math.round)})`;
};
const tick = now => {
  const dt = Math.min(0.1, (now - last) / 1000); last = now;
  if (playing && !hold && frames.length) {
    const life = state.move.swing + state.move.after;
    clock += dt * $('speed').value / life;
    if (clock > 1 + 0.25 / life) clock = 0; // a short rest on the empty stage
    $('scrub').value = Math.min(1, clock); track($('scrub'));
    shown();
  }
  requestAnimationFrame(tick);
};

// ---- controls

const track = e => e.style.setProperty('--at', `${100 * (e.value - e.min) / (e.max - e.min)}%`);
const slider = (box, id, [lo, hi, step], onmove) => {
  const row = document.createElement('div'); row.className = 'row';
  row.innerHTML = `<label for="${id}"><span></span><output for="${id}"></output></label><input type="range" id="${id}" min="${lo}" max="${hi}" step="${step}"><small></small>`;
  const input = row.querySelector('input');
  input.addEventListener('input', () => { onmove(+input.value); });
  $(box).append(row);
  return { row, input, name: row.querySelector('span'), out: row.querySelector('output'), small: row.querySelector('small') };
};
const set = (c, v, unit = '') => { c.input.value = v; track(c.input); c.out.textContent = `${+(+v).toFixed(2)}${unit}`; };
const ui = { traits: {}, move: {}, layers: {} };

// a drag is one step of undo: only its first move is kept
let dragging = false;
addEventListener('change', () => { dragging = false; });
addEventListener('pointerup', () => { dragging = false; });
const nudge = () => { changed(!dragging); dragging = true; };

const build = () => {
  for (const [k, lo] of Object.entries(TRAITS)) ui.traits[k] = slider('traits', `trait-${k}`, [lo, 1, 0.01], v => { state.traits[k] = v; set(ui.traits[k], v); nudge(); });
  for (const [k, r] of Object.entries(MOVE)) ui.move[k] = slider('move', `move-${k}`, r, v => { state.move[k] = v; set(ui.move[k], v, t('mo')[k][1]); nudge(); });
  for (const k of layerNames) {
    const c = ui.layers[k] = slider('layers', `layer-${k}`, [...(RANGE[k] || [0, 1.5]), 0.01], v => { state.layers[k] = v; showLayers(); nudge(); });
    c.row.querySelector('label').addEventListener('dblclick', () => { if (k in state.layers) { delete state.layers[k]; changed(); } });
  }
  for (const k of Object.keys(presets.elements)) chip('elements', k, document.createElement('canvas'), () => { Object.assign(state, elementOf(k)); show(); changed(); });
  for (const k of Object.keys(presets.paths)) chip('paths', k, sketch(presets.paths[k]), () => { Object.assign(state, moveOf(k)); show(); changed(); });
};
const chip = (box, k, art, pick) => {
  const b = document.createElement('button'); b.type = 'button'; b.id = `${box}-${k}`;
  b.append(art, document.createElement('span')); b.addEventListener('click', pick); $(box).append(b);
};
/** The swept surface, seen from behind and above. */
const sketch = p => {
  const at = ([x, y, z]) => [80 + x * 17, 58 - y * 13 + z * 9].map(v => v.toFixed(1)).join(' ');
  const svg = `<svg viewBox="0 0 160 90" aria-hidden="true"><ellipse cx="80" cy="${58 + p.player[2] * 9}" rx="6" ry="3" fill="#474d59"/><path fill="var(--hot)" d="M${[...p.key.map(k => at(k.tip)), ...p.key.map(k => at(k.base)).reverse()].join('L')}Z"/></svg>`;
  return new DOMParser().parseFromString(svg.replace('<svg', '<svg xmlns="http://www.w3.org/2000/svg"'), 'image/svg+xml').documentElement;
};
const showLayers = () => {
  for (const k of layerNames) { const c = ui.layers[k], own = k in state.layers; c.row.classList.toggle('own', own); set(c, own ? state.layers[k] : look[k] ?? 0); }
};
const showInks = () => {
  $('inks').replaceChildren(...Object.entries(state.colours).flatMap(([k, v]) => [v].flat().map((hex, i) => {
    const l = document.createElement('label'), e = document.createElement('input');
    e.type = 'color'; e.id = `ink-${k}-${i}`; e.value = hex;
    e.addEventListener('input', () => { if (Array.isArray(v)) state.colours[k][i] = e.value; else state.colours[k] = e.value; nudge(); });
    l.append(t('ink')[k] + (Array.isArray(v) && v.length > 1 ? ` ${i + 1}` : ''), e);
    return l;
  })));
};
const show = () => {
  for (const k in TRAITS) set(ui.traits[k], state.traits[k]);
  for (const k in MOVE) set(ui.move[k], state.move[k], t('mo')[k][1]);
  $('mirror').checked = state.move.mirror;
  for (const box of ['elements', 'paths']) for (const b of $(box).children) b.setAttribute('aria-pressed', b.id === `${box}-${box === 'paths' ? state.path : state.element}`);
  showInks(); showLayers();
};
const showText = () => { $('toml1').textContent = scene.files[1]; $('toml2').textContent = scene.files[0]; };
const speak = () => {
  document.documentElement.lang = { zh: 'zh-Hans', 'zh-tw': 'zh-Hant' }[lang] || lang;
  for (const e of document.querySelectorAll('[data-t]')) e.textContent = t(e.dataset.t);
  $('lang').value = lang;
  $('play').textContent = t(playing ? 'pause' : 'play');
  $('scrub').ariaLabel = t('scrub'); $('speed').ariaLabel = t('speed');
  $('copy1').textContent = `element.toml ${t('copy')}`; $('copy2').textContent = `path.toml ${t('copy')}`;
  if (!presets) return;
  for (const k in TRAITS) { [ui.traits[k].name.textContent, ui.traits[k].small.textContent] = t('tr')[k]; }
  for (const k in MOVE) ui.move[k].name.textContent = t('mo')[k][0];
  for (const k of layerNames) ui.layers[k].name.textContent = t('la')[k] || (k[0].toUpperCase() + k.slice(1)).replace('_', ' ');
  for (const [box, w] of [['elements', 'el'], ['paths', 'pa']]) for (const b of $(box).children) b.lastChild.textContent = t(w)[b.id.split('-')[1]];
};

$('lang').addEventListener('change', e => { lang = e.target.value; speak(); if (presets) { show(); remember(); } });
$('play').addEventListener('click', () => { playing = !playing; if (playing && clock >= 1) clock = 0; $('play').textContent = t(playing ? 'pause' : 'play'); });
$('scrub').addEventListener('input', e => { playing = false; $('play').textContent = t('play'); clock = +e.target.value; track(e.target); shown(); });
$('mirror').addEventListener('change', e => { state.move.mirror = e.target.checked; changed(); });
const undo = () => { if (!past.length) return; state = JSON.parse(past.pop()); show(); changed(false); };
$('undo').addEventListener('click', undo);
addEventListener('keydown', e => { if ((e.ctrlKey || e.metaKey) && e.key === 'z' && presets) { e.preventDefault(); undo(); } });
$('reset').addEventListener('click', () => { Object.assign(state, elementOf(state.element), moveOf(state.path)); show(); changed(); });
$('dice').addEventListener('click', () => {
  // start from one element's matter and another's colours, so that the parts still belong together
  const any = a => a[Math.floor(Math.random() * a.length)], names = Object.keys(presets.elements);
  Object.assign(state, elementOf(any(names)), moveOf(any(Object.keys(presets.paths))));
  state.colours = structuredClone(presets.elements[any(names)].colours);
  for (const k in TRAITS) state.traits[k] = +Math.min(1, Math.max(TRAITS[k], state.traits[k] + (Math.random() - 0.5) * 0.24)).toFixed(2);
  state.move.tilt = Math.round((Math.random() - 0.5) * 40); state.move.mirror = Math.random() < 0.5;
  show(); changed();
});
for (const [b, pre] of [['copy1', 'toml1'], ['copy2', 'toml2']]) $(b).addEventListener('click', async () => {
  const was = $(b).textContent;
  try { await navigator.clipboard.writeText($(pre).textContent); $(b).textContent = t('copied'); setTimeout(() => { $(b).textContent = was; }, 1200); }
  catch { getSelection().selectAllChildren($(pre)); }
});

// ---- flipbook

let made = null;
const makeBook = async () => {
  const s = sceneOf(state), name = `${state.element}_${state.path}`;
  const c = +$('cell').value, g = +$('grid').value, straight = $('straight').checked, all = g * g;
  const shape = [c, c, g, g], ground = $('ground').checked;
  const size = c * g, px = new Uint8Array(size * size * 4), sheet = $('sheet'), draw = sheet.getContext('2d'), side = sheet.width / g;
  made = null; $('save').hidden = true; $('make').disabled = true;
  $('made').textContent = `${t('making')} 0 / ${all}`;
  try {
    const f = await ask('frame', [...shape, ground], { scene: s });
    if (!f.length) throw new Error(t('empty'));
    const box = [...new Float32Array(f.buffer)];
    draw.clearRect(0, 0, sheet.width, sheet.height); sheet.hidden = false;
    let ready = 0;
    await Promise.all(Array.from({ length: all }, async (_, k) => {
      const cell = await ask('cell', [...shape, straight, ground, ...box, k], { scene: s, rank: 1.5 });
      const X = k % g, Y = Math.floor(k / g);
      for (let y = 0; y < c; y++) px.set(cell.subarray(y * c * 4, (y + 1) * c * 4), ((Y * c + y) * size + X * c) * 4);
      // shown over the page's dark ground
      for (let i = 0; i < cell.length; i += 4) {
        const a = cell[i + 3] / 255, m = straight ? a : 1;
        for (const [j, back] of [40, 44, 51].entries()) cell[i + j] = Math.min(255, cell[i + j] * m + back * (1 - a));
        cell[i + 3] = 255;
      }
      draw.drawImage(await picture(cell, c, c), X * side, Y * side, side, side);
      $('made').textContent = `${t('making')} ${++ready} / ${all}`;
    }));
    $('made').textContent = t('packing');
    const info = await ask('info', [...shape, straight, ground, ...box], { scene: s });
    const png = await ask('png', [size, size], { bytes: px });
    const text = new TextEncoder();
    made = { name: `slashfx_${name}.zip`, data: zip([['flipbook.png', png], ['flipbook.json', info], ['path.toml', text.encode(s.files[0])], ['element.toml', text.encode(s.files[1])]]) };
    $('made').textContent = `${size} × ${size}, ${(made.data.size / 1e6).toFixed(1)} MB`;
    $('save').hidden = false;
  } catch (e) { $('made').textContent = e.message; }
  $('make').disabled = false;
};
$('make').addEventListener('click', makeBook);
/** A plain archive: the picture is packed already. */
const zip = files => {
  const crc = b => { let c = ~0; for (const v of b) { c ^= v; for (let i = 0; i < 8; i++) c = c >>> 1 ^ (c & 1 ? 0xedb88320 : 0); } return ~c >>> 0; };
  const text = new TextEncoder(), parts = [], index = [];
  let at = 0;
  const words = (...v) => { const b = new DataView(new ArrayBuffer(v.reduce((s, [n]) => s + n, 0))); let i = 0; for (const [n, x] of v) { n === 4 ? b.setUint32(i, x, true) : b.setUint16(i, x, true); i += n; } return new Uint8Array(b.buffer); };
  for (const [name, data] of files) {
    const nm = text.encode(name), same = [[2, 0], [2, 0], [2, 0], [2, 33], [4, crc(data)], [4, data.length], [4, data.length], [2, nm.length], [2, 0]];
    parts.push(words([4, 0x04034b50], [2, 20], ...same), nm, data);
    index.push(words([4, 0x02014b50], [2, 20], [2, 20], ...same, [2, 0], [2, 0], [2, 0], [4, 0], [4, at]), nm);
    at += 30 + nm.length + data.length;
  }
  const len = index.reduce((s, p) => s + p.length, 0);
  return new Blob([...parts, ...index, words([4, 0x06054b50], [2, 0], [2, 0], [2, files.length], [2, files.length], [4, len], [4, at], [2, 0])], { type: 'application/zip' });
};
// on claude.ai saving goes through the viewer; anywhere else it is an ordinary download
const host = window.claude?.use ? window.claude.use('downloads') : undefined;
$('save').addEventListener('click', async () => {
  if (!host) {
    const a = document.createElement('a'); a.href = URL.createObjectURL(made.data); a.download = made.name; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 60000);
    return;
  }
  const d = await host;
  if (!d) { $('made').textContent = t('nosave'); return; }
  try { await d.save({ filename: made.name, data: made.data }); $('made').textContent = t('saved'); }
  catch (e) { $('made').textContent = ['declined', 'rate_limited'].includes(e.code) ? t('unsaved') : t('nosave'); }
});

// ---- start

let layerNames = [];
const start = async back => {
  speak();
  $('note').textContent = t('start');
  try {
    const module = await WebAssembly.compile(await (await fetch('slashfx.wasm')).arrayBuffer());
    for (let i = Math.max(2, Math.min(8, (navigator.hardwareConcurrency || 4) - 1)); i--;) { const w = new Worker('worker.js'); w.onmessage = heard; w.postMessage({ wasm: module }); crew.push(w); }
    const raw = JSON.parse(dec.decode(await ask('presets', [])));
    presets = { paths: Object.fromEntries(raw.paths), elements: Object.fromEntries(raw.elements) };
    state = { ...elementOf('fire'), ...moveOf('spin') };
    layerNames = Object.keys(JSON.parse(dec.decode(await ask('facts', [], { scene: sceneOf(state) }))).look);
    const old = back?.state || store.state;
    if (old && presets.elements[old.element] && presets.paths[old.path]) state = { ...state, ...old, traits: { ...state.traits, ...old.traits }, move: { ...state.move, ...old.move } };
  } catch (e) { console.error(e); $('note').textContent = t('failed'); return; }
  build(); speak(); show(); track($('scrub'));
  kept = JSON.stringify(state);
  changed(false);
  requestAnimationFrame(tick);
  for (const k of Object.keys(presets.elements)) {
    const c = $(`elements-${k}`).firstChild; c.width = 224; c.height = 126;
    ask('shot', [0.36, 224, 126, 1], { scene: sceneOf({ ...elementOf(k), ...moveOf('sweep') }), rank: 2.5 }).then(b => c.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(b.buffer), 224, 126), 0, 0));
  }
};
const hot = window.claude?.hot;
hot?.snapshot?.(() => ({ state }));
hot?.ready ? hot.ready(start) : start(hot?.data);
}
