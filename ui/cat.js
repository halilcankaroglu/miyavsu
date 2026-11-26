// Kedinin animasyonu.
//
// Rust tarafından gelen olaylar:
//   "cat-input"    { device: "keyboard" | "mouse", leftHeld, rightHeld, leftTaps,
//                    rightTaps, mouseDown, x, y, cx, cy }
//                  x, y  : imlecin ekrandaki 0..1 konumu
//                  cx, cy: imlecin kedi penceresine göre konumu (0..1 pencerenin
//                          içi; dışarıda negatif ya da 1'den büyük, yoksa null)
//   "cat-settings" { skin, desk, accessory, seasonal, sound, breakReminder,
//                    updateCheck, lang, visible, ... }
//   "cat-visible"  true | false

const svg = document.getElementById("cat");
const SVG_NS = "http://www.w3.org/2000/svg";
const VIEW = { w: 320, h: 240 };

// ---------------------------------------------------------------------------
// Sahne ölçüleri (SVG koordinatları)
// ---------------------------------------------------------------------------
const KB = { x: 34, y: 175, w: 150, h: 40, cols: 12, rows: 3 };
const MOUSE_HOME = { x: 250, y: 195 };
const MOUSE_RANGE = { x: 26, y: 8 }; // mouse'un altlık üstünde gezebildiği alan
// Kedi, klavyenin arkasında otursun diye sahnede sola kaydırılmıştır
// (index.html içindeki translate(-26 0) ile aynı değer).
const CAT_DX = -26;
const FACE = { x: 160 + CAT_DX, y: 100 }; // iki gözün ortası
const HEAD = { x: 160 + CAT_DX, y: 90, rx: 80, ry: 62 }; // sevme bölgesi
const POCKET = { x: 214, y: 158 }; // kedinin fareyi çıkardığı "cep" (sağ yanı)
const RAT_SCALE = 1.5;
const RAT_MAX_X = 258; // fare, kenara itilen mouse'a çarpmasın
const MOUSE_ASIDE = { x: 303, y: 198, rot: 32 }; // fare gelince mouse'un itildiği yer
const SIDES = {
  left: {
    arm: document.getElementById("arm-left"),
    shoulder: { x: 86, y: 128 },
    rest: { x: 98, y: 163 },
    cols: [0, 5], // bu patinin bastığı tuş sütunları
  },
  right: {
    arm: document.getElementById("arm-right"),
    shoulder: { x: 182, y: 128 },
    rest: { x: 170, y: 163 },
    cols: [6, 11],
  },
};

// ---------------------------------------------------------------------------
// Zamanlamalar (ms) ve eşikler
// ---------------------------------------------------------------------------
const TAP_MS = 130; // bir vuruşta patinin aşağıda kalacağı en kısa süre
const LIFT_MS = 45; // art arda vuruşlar arasında patinin kalktığı süre
const BLINK_EVERY_MS = [2500, 6000];
const BLINK_MS = 130;

// Boşta kalma
const SLEEP_MS = 6000; // gözlerini kapatır
const DEEP_SLEEP_MS = 45000; // kafasını klavyeye koyup uyur
const NIGHT_HOURS = [23, 6]; // bu saatler arasında kedi uykuludur
const NIGHT_SLEEP_MS = 3000;
const NIGHT_DEEP_SLEEP_MS = 20000;
const STRETCH_AFTER_SLEEP_MS = 20000; // en az bu kadar uyuduysa uyanınca gerinir
const IDLE_FIRST_MS = 3500; // boşta kaldıktan sonra ilk hareket
const IDLE_EVERY_MS = [12000, 22000]; // sonraki hareketler arası (rastgele)

// Kedinin kendi başına yaptığı hareketler. `cancel`: girdi gelince bırakılır.
const ACTS = {
  groom: { ms: 2800, cancel: true }, // patisini yalar
  yawn: { ms: 1700, cancel: true }, // esner
  tailchase: { ms: 3200, cancel: true }, // kuyruğuna pati atar
  stretch: { ms: 1800, cancel: false }, // gerinir
  knock: { ms: 7000, cancel: false }, // "mola zamanı" diye ekranı tıklatır
};
const IDLE_ACTS = ["groom", "groom", "yawn", "tailchase"]; // groom iki kat olası

// Yazma hızı ve yorgunluk
const RATE_WINDOW_MS = 3000;
const FAST_RATE = 5; // saniyede bu kadar tuş "hızlı" sayılır
const STREAK_GAP_MS = 8000; // bu kadar ara verilince yazma serisi biter
const TIRED_AFTER_MS = 3 * 60000; // bu kadar aralıksız yazınca kedi yorulur
const TIRED_LINGER_MS = 40000; // yazmayı bırakınca yorgunluğun sürdüğü süre

// Mola hatırlatması
const WORK_MS = 50 * 60000; // bu kadar çalışınca mola hatırlatır
const BREAK_GAP_MS = 5 * 60000; // bu kadar boşta kalmak mola sayılır
const BREAK_REPEAT_MS = 10 * 60000; // mola verilmezse tekrar aralığı

// Av (imleci kovalama)
const HUNT_MARGIN = 12; // imleç pencerenin bu kadar dışına kadar "üstünde" sayılır
const HUNT_DECAY_MS = 600; // hareket enerjisinin sönme süresi
const HUNT_START = 260; // enerji bunu geçince av başlar
const HUNT_STOP = 60; // enerji bunun altına inince av biter
const HUNT_REACH = 92; // patinin omuzdan uzanabildiği en uzak mesafe
const SWIPE_MS = 260; // pati değiştirme aralığı

// Sevme: imleç kafanın üstünde yavaşça gezdirilince
const PET_DECAY_MS = 500;
const PET_MIN = 10; // en az bu kadar hareket olmalı (imleç öylece durmasın)
const PET_DELAY_MS = 350; // imleç bu kadar süre kafanın üstünde kalmalı
const PET_LINGER_MS = 500;
const HEART_EVERY_MS = 420;

// Kolun kafanın önüne/arkasına geçtiği yükseklikler (titremesin diye iki eşik).
const ARM_FRONT_Y = 144;
const ARM_BACK_Y = 150;

// "Cebinden gerçek fare çıkarma" şakası
const GAG = {
  FIRST_MS: 10000, // açılıştan sonra en erken
  CHECK_MS: 1000, // mouse kullanılırken bu aralıkla zar atılır
  CHANCE: 0.05, // her zarda şakanın başlama olasılığı
  COOLDOWN_MS: 45000, // iki şaka arası en kısa süre
  REACH_MS: 450, // patinin cebe uzanma süresi
  USE_MS: 9000, // fareyi mouse gibi kullanma süresi
  FLEE_MS: 900, // farenin kaçma süresi
};

const UPDATE_URL = "https://api.github.com/repos/halilcankaroglu/miyavsu/releases/latest";
const UPDATE_FIRST_MS = 15000;
const UPDATE_EVERY_MS = 24 * 3600 * 1000;

const TEXT = {
  tr: { squeak: "cik!", breakTime: "Mola zamanı!" },
  en: { squeak: "squeak!", breakTime: "Break time!" },
};

// ---------------------------------------------------------------------------
// Yardımcılar
// ---------------------------------------------------------------------------
const lerp = (a, b, t) => a + (b - a) * t;
const clamp = (v, min, max) => Math.max(min, Math.min(max, v));
const rand = ([min, max]) => min + Math.random() * (max - min);

/** `from` noktasından `to` noktasına doğru, en çok `max` uzunlukta bir adım. */
function toward(from, to, max) {
  const dx = to.x - from.x, dy = to.y - from.y;
  const dist = Math.hypot(dx, dy) || 1;
  const len = Math.min(dist, max);
  return { x: from.x + (dx / dist) * len, y: from.y + (dy / dist) * len };
}

/** Şimdiki zaman. Önizlemede adres satırından değiştirilebilir (?date=, ?hour=). */
let clock = () => new Date();

// ---------------------------------------------------------------------------
// Klavye tuşlarını çiz
// ---------------------------------------------------------------------------
const keysGroup = document.getElementById("keys");
const keyEls = [];
{
  const pad = 6, gap = 2;
  const kw = (KB.w - pad * 2 - gap * (KB.cols - 1)) / KB.cols;
  const kh = (KB.h - pad * 2 - gap * (KB.rows - 1)) / KB.rows;
  for (let r = 0; r < KB.rows; r++) {
    keyEls.push([]);
    for (let c = 0; c < KB.cols; c++) {
      const el = document.createElementNS(SVG_NS, "rect");
      const x = KB.x + pad + c * (kw + gap);
      const y = KB.y + pad + r * (kh + gap);
      el.setAttribute("x", x);
      el.setAttribute("y", y);
      el.setAttribute("width", kw);
      el.setAttribute("height", kh);
      el.setAttribute("rx", 1.5);
      el.setAttribute("class", "key");
      el.style.setProperty("--hue", c * 28 + r * 10); // oyuncu klavyesinin renkleri
      keysGroup.appendChild(el);
      keyEls[r].push({ el, cx: x + kw / 2, cy: y + kh / 2 });
    }
  }
}

// ---------------------------------------------------------------------------
// Ayarlar
// ---------------------------------------------------------------------------
const settings = {
  skin: "scottish", desk: "wood", accessory: "none", seasonal: true, sound: false,
  breakReminder: true, updateCheck: true, lang: "tr", visible: true,
};
const SKINS = ["tabby", "scottish", "british"];
const DESKS = ["wood", "light", "gamer", "pastel"];
const ACCESSORIES = ["none", "bowtie", "glasses", "headphones"];

/** Mevsimlik süs: yılbaşı döneminde bere, temmuz-ağustosta güneş gözlüğü. */
function season(date) {
  const month = date.getMonth() + 1, day = date.getDate();
  if ((month === 12 && day >= 15) || (month === 1 && day <= 5)) return "winter";
  if (month === 7 || month === 8) return "summer";
  return null;
}

function setOneClass(prefix, values, chosen) {
  for (const v of values) svg.classList.toggle(prefix + v, v === chosen);
}

function applySettings(next) {
  Object.assign(settings, next);
  setOneClass("skin-", SKINS, settings.skin);
  setOneClass("desk-", DESKS, settings.desk);
  setOneClass("acc-", ACCESSORIES, settings.accessory);
  setOneClass("season-", ["winter", "summer"], settings.seasonal ? season(clock()) : null);
  svg.classList.toggle("hidden", !settings.visible);

  const text = TEXT[settings.lang] ?? TEXT.en;
  document.getElementById("squeak").textContent = text.squeak;
  document.getElementById("bubble-text").textContent = text.breakTime;
  if (!settings.sound) setPurr(false);
}

// ---------------------------------------------------------------------------
// Ses (varsayılan kapalı): hazır ses dosyası yok, sesler burada üretilir
// ---------------------------------------------------------------------------
const audio = { ctx: null, purr: null };

function audioContext() {
  if (!settings.sound) return null;
  if (!audio.ctx) {
    try {
      audio.ctx = new AudioContext();
    } catch {
      return null;
    }
  }
  if (audio.ctx.state === "suspended") audio.ctx.resume().catch(() => {});
  return audio.ctx;
}

/** Kısa bir ses: frekans `points` içindeki [saniye, Hz] noktalarından geçer. */
function blip(points, { gain = 0.08, type = "sine", delay = 0 } = {}) {
  const ctx = audioContext();
  if (!ctx) return;
  const t0 = ctx.currentTime + delay;
  const end = points[points.length - 1][0];
  const osc = ctx.createOscillator();
  const vol = ctx.createGain();
  osc.type = type;
  osc.frequency.setValueAtTime(points[0][1], t0);
  for (const [t, hz] of points.slice(1)) osc.frequency.exponentialRampToValueAtTime(hz, t0 + t);
  vol.gain.setValueAtTime(0.0001, t0);
  vol.gain.exponentialRampToValueAtTime(gain, t0 + 0.015);
  vol.gain.exponentialRampToValueAtTime(0.0001, t0 + end);
  osc.connect(vol).connect(ctx.destination);
  osc.start(t0);
  osc.stop(t0 + end + 0.02);
}

const playSqueak = () => blip([[0, 1700], [0.05, 2700], [0.14, 1500]]);
function playChime() {
  blip([[0, 880], [0.45, 880]], { gain: 0.06 });
  blip([[0, 1318], [0.6, 1318]], { gain: 0.06, delay: 0.14 });
}

/** Mırlama: alçak bir uğultunun saniyede ~24 kez titretilmesi. */
function setPurr(on) {
  if (!on) {
    const purr = audio.purr;
    if (!purr) return;
    audio.purr = null;
    const t = audio.ctx.currentTime;
    purr.master.gain.setTargetAtTime(0, t, 0.08);
    for (const node of purr.sources) node.stop(t + 0.5);
    return;
  }
  if (audio.purr) return;
  const ctx = audioContext();
  if (!ctx) return;
  const master = ctx.createGain();
  const tremolo = ctx.createGain();
  const filter = ctx.createBiquadFilter();
  filter.type = "lowpass";
  filter.frequency.value = 380;
  master.gain.value = 0;
  tremolo.gain.value = 0.5;
  const sources = [55, 82.5].map((hz) => {
    const osc = ctx.createOscillator();
    osc.type = "sawtooth";
    osc.frequency.value = hz;
    osc.connect(filter);
    return osc;
  });
  const lfo = ctx.createOscillator();
  const lfoDepth = ctx.createGain();
  lfo.frequency.value = 24;
  lfoDepth.gain.value = 0.5;
  lfo.connect(lfoDepth).connect(tremolo.gain);
  filter.connect(tremolo).connect(master).connect(ctx.destination);
  sources.push(lfo);
  for (const node of sources) node.start();
  master.gain.setTargetAtTime(0.14, ctx.currentTime, 0.15);
  audio.purr = { master, sources };
}

// ---------------------------------------------------------------------------
// Durum
// ---------------------------------------------------------------------------
const input = {
  device: "keyboard", leftHeld: false, rightHeld: false,
  leftTaps: 0, rightTaps: 0, mouseDown: false, x: 0.5, y: 0.5, cx: null, cy: null,
};
const paws = {};
for (const [name, side] of Object.entries(SIDES)) {
  paws[name] = {
    ...side,
    lines: side.arm.querySelectorAll("line"),
    paw: side.arm.querySelector(".paw"),
    pos: { ...side.rest },
    scale: 1,
    key: null, // şu an hedeflenen tuş
    downUntil: 0,
    liftUntil: 0,
    front: false, // kol kafanın önündeki katmanda mı
  };
}
const armLayers = {
  back: document.getElementById("arms-back"),
  front: document.getElementById("arms-front"),
};
const mouseEl = document.getElementById("mouse");
const ratEl = document.getElementById("rat");
const headEl = document.getElementById("head");
const yawnEl = document.getElementById("yawn");
const heartsEl = document.getElementById("hearts");
const pupilEls = [...document.querySelectorAll(".pupil-g")];

const mousePos = { ...MOUSE_HOME }; // imleci izleyen "sanal" mouse konumu
const pcMouse = { ...MOUSE_HOME, rot: 0 }; // çizilen bilgisayar mouse'u
const ratPos = { ...POCKET };
const head = { x: 0, y: 0, rot: 0 };
const look = { x: 0, y: 0, scale: 1 };

const startedAt = performance.now();
let lastActivity = startedAt;
let cursor = null; // imlecin SVG koordinatlarındaki konumu (biliniyorsa)
let nextBlink = startedAt + rand(BLINK_EVERY_MS);

// Av ve sevme
let huntEnergy = 0;
let hunting = false;
let petEnergy = 0;
let petHoverSince = null;
let petUntil = 0;
let petting = false;
let nextHeart = 0;

// Kendi başına hareketler
let act = null; // { name, since, until }
let nextIdleAct = startedAt + IDLE_FIRST_MS;
let deepSince = null; // derin uykunun başladığı an

// Yazma hızı, yorgunluk, mola
const tapTimes = [];
let lastTapAt = -Infinity;
let streakStart = null;
let tiredYawned = false;
let workStart = startedAt;
let nextBreakAt = startedAt + WORK_MS;

const gag = { phase: "none", since: 0, allowedAt: startedAt + GAG.FIRST_MS, nextCheck: 0 };

function isNight() {
  const hour = clock().getHours();
  return hour >= NIGHT_HOURS[0] || hour < NIGHT_HOURS[1];
}

function startAct(name, now) {
  act = { name, since: now, until: now + ACTS[name].ms };
  if (name === "knock") playChime();
}

/** Süren hareketin 0..1 arası ilerlemesi (o hareket sürmüyorsa null). */
function actProgress(name, now) {
  if (!act || act.name !== name) return null;
  return clamp((now - act.since) / ACTS[name].ms, 0, 1);
}

function tap(name) {
  const paw = paws[name];
  const now = performance.now();
  const [c0, c1] = paw.cols;
  const row = Math.floor(Math.random() * KB.rows);
  const col = c0 + Math.floor(Math.random() * (c1 - c0 + 1));
  // Pati zaten aşağıdaysa önce kısa bir an kalksın ki vuruş görünsün.
  if (paw.key) paw.liftUntil = now + LIFT_MS;
  paw.key = keyEls[row][col];
  paw.downUntil = now + LIFT_MS + TAP_MS;

  const el = paw.key.el;
  el.classList.add("hit");
  setTimeout(() => el.classList.remove("hit"), TAP_MS);

  // Yazma hızı ve aralıksız yazma serisi.
  if (now - lastTapAt > STREAK_GAP_MS) {
    streakStart = now;
    tiredYawned = false;
  }
  lastTapAt = now;
  tapTimes.push(now);
}

function cursorOverCat() {
  return cursor !== null &&
    cursor.x > -HUNT_MARGIN && cursor.x < VIEW.w + HUNT_MARGIN &&
    cursor.y > -HUNT_MARGIN && cursor.y < VIEW.h + HUNT_MARGIN;
}

function cursorOverHead() {
  if (cursor === null) return false;
  const dx = (cursor.x - HEAD.x) / HEAD.rx, dy = (cursor.y - HEAD.y) / HEAD.ry;
  return dx * dx + dy * dy < 1;
}

function onInput(next) {
  const now = performance.now();
  for (let i = next.leftTaps - input.leftTaps; i > 0; i--) tap("left");
  for (let i = next.rightTaps - input.rightTaps; i > 0; i--) tap("right");
  // Fare şakası sırasında her tıklamada fare ciyaklar.
  if (next.mouseDown && !input.mouseDown && gag.phase === "use") playSqueak();
  Object.assign(input, next);

  // İmlecin kedinin üstünde kat ettiği yol: hızlıysa av, yavaş ve kafadaysa sevme.
  const before = cursor;
  cursor = input.cx == null ? null : { x: input.cx * VIEW.w, y: input.cy * VIEW.h };
  if (before && cursor) {
    const moved = Math.hypot(cursor.x - before.x, cursor.y - before.y);
    if (cursorOverCat()) huntEnergy += moved;
    if (cursorOverHead()) petEnergy += moved;
  }

  // Uzun bir aradan sonra çalışma süresi baştan sayılır.
  if (now - lastActivity > BREAK_GAP_MS) {
    workStart = now;
    nextBreakAt = workStart + WORK_MS;
  }
  // Uykudan uyanınca gerinir; diğer boşta hareketleri yarıda bırakır.
  if (deepSince !== null && now - deepSince > STRETCH_AFTER_SLEEP_MS) startAct("stretch", now);
  else if (act && ACTS[act.name].cancel) act = null;
  deepSince = null;
  lastActivity = now;
  nextIdleAct = now + IDLE_FIRST_MS;
}

function setGagPhase(phase, now) {
  gag.phase = phase;
  gag.since = now;
  if (phase === "use") Object.assign(ratPos, POCKET);
  if (phase === "none") gag.allowedAt = now + GAG.COOLDOWN_MS;
}

/** Şakanın aşamaları: none -> reach (cebe uzan) -> use (fareyi kullan) -> flee (fare kaçar). */
function updateGag(now, idle) {
  const elapsed = now - gag.since;
  switch (gag.phase) {
    case "none": {
      const usingMouse = input.device === "mouse" && idle < 400;
      if (usingMouse && !hunting && !petting && !act && now >= gag.nextCheck) {
        gag.nextCheck = now + GAG.CHECK_MS;
        if (now >= gag.allowedAt && Math.random() < GAG.CHANCE) setGagPhase("reach", now);
      }
      break;
    }
    case "reach":
      if (elapsed > GAG.REACH_MS) setGagPhase("use", now);
      break;
    case "use":
      // Klavyeye geçilince ya da süre dolunca fare kaçar.
      if (input.device !== "mouse" || elapsed > GAG.USE_MS) setGagPhase("flee", now);
      break;
    case "flee":
      if (elapsed > GAG.FLEE_MS) setGagPhase("none", now);
      break;
  }
}

function spawnHeart() {
  const heart = document.createElementNS(SVG_NS, "path");
  const x = HEAD.x + (Math.random() - 0.5) * 90;
  const y = 58 + Math.random() * 24;
  heart.setAttribute("class", "heart");
  heart.setAttribute("d", "M0 3 C -6 -3, -3 -8, 0 -4 C 3 -8, 6 -3, 0 3 Z");
  // Animasyon öğenin kendi dönüşümünü kullandığı için konum dış gruptadır.
  const holder = document.createElementNS(SVG_NS, "g");
  holder.setAttribute("transform", `translate(${x.toFixed(1)} ${y.toFixed(1)}) scale(2)`);
  holder.appendChild(heart);
  heartsEl.appendChild(holder);
  heart.addEventListener("animationend", () => holder.remove());
}

// ---------------------------------------------------------------------------
// Çizim döngüsü
// ---------------------------------------------------------------------------
function pawTarget(name, now) {
  const paw = paws[name];
  const other = name === "left" ? -1 : 1;

  // Av: patiler sırayla imlece doğru hamle yapar, diğeri havada bekler.
  if (hunting) {
    const turn = Math.floor(now / SWIPE_MS) % 2 === 0 ? "left" : "right";
    if (name === turn) return toward(paw.shoulder, cursor, HUNT_REACH);
    return { x: paw.rest.x, y: paw.rest.y - 8 };
  }
  if (act && !petting) {
    const t = (now - act.since) / ACTS[act.name].ms;
    switch (act.name) {
      case "groom": // sol pati ağza gider ve küçük hareketlerle yalanır
        if (name === "left") return { x: FACE.x - 19 + head.x, y: 131 + Math.sin(now / 90) * 3.5 };
        break;
      case "tailchase": // sağ pati kuyruğun dibine vurur
        if (name === "right") {
          return { x: 216 + Math.sin(now / 110) * 9, y: 148 - Math.abs(Math.sin(now / 150)) * 12 };
        }
        break;
      case "stretch": { // iki pati öne doğru uzanır
        const reach = Math.sin(Math.PI * clamp(t, 0, 1));
        return { x: paw.rest.x + other * 12 * reach, y: paw.rest.y + 27 * reach };
      }
      case "knock": // sol pati kalkıp "cama" vurur
        if (name === "left") return { x: 56, y: 112, scale: 1 + Math.abs(Math.sin(now / 140)) * 0.28 };
        break;
    }
  }
  // Şaka: sağ pati önce cebe uzanır, sonra farenin sırtında durur.
  if (name === "right" && gag.phase === "reach") return POCKET;
  if (name === "right" && gag.phase === "use") {
    return { x: ratPos.x, y: ratPos.y + (input.mouseDown ? 17 : 15) };
  }
  // Mouse kullanılırken sağ pati mouse'un üstünde durur.
  if (name === "right" && input.device === "mouse" && deepSince === null) {
    return { x: mousePos.x, y: mousePos.y + (input.mouseDown ? 4 : 1) };
  }
  const held = name === "left" ? input.leftHeld : input.rightHeld;
  const down = paw.key && (held || now < paw.downUntil) && now >= paw.liftUntil;
  if (down) return { x: paw.key.cx, y: paw.key.cy - 2 };
  if (paw.key && !held && now >= paw.downUntil) paw.key = null;
  // Kalkmışken, bir sonraki tuşun üstünde havada bekle.
  return paw.key ? { x: paw.key.cx, y: paw.rest.y } : paw.rest;
}

let prev = performance.now();
function frame(now) {
  // Gizliyken çizim yapılmaz; seyrek aralıklarla tekrar bakılır.
  if (!settings.visible) {
    prev = now;
    setTimeout(() => requestAnimationFrame(frame), 400);
    return;
  }
  // Kare hızından bağımsız yumuşatma katsayıları.
  const dt = Math.min(now - prev, 50);
  prev = now;
  const k = 1 - Math.exp(-dt / 28);
  const kSlow = 1 - Math.exp(-dt / 90);
  const idle = now - lastActivity;
  const night = isNight();

  // --- Av ve sevme ---
  huntEnergy *= Math.exp(-dt / HUNT_DECAY_MS);
  petEnergy *= Math.exp(-dt / PET_DECAY_MS);
  if (!cursorOverCat()) hunting = false;
  else if (huntEnergy > HUNT_START) hunting = true;
  else if (huntEnergy < HUNT_STOP) hunting = false;

  if (!cursorOverHead()) petHoverSince = null;
  else if (petHoverSince === null) petHoverSince = now;
  if (petHoverSince !== null && !hunting && petEnergy > PET_MIN && now - petHoverSince > PET_DELAY_MS) {
    petUntil = now + PET_LINGER_MS;
  }
  petting = !hunting && now < petUntil;
  if (petting && now >= nextHeart) {
    spawnHeart();
    nextHeart = now + HEART_EVERY_MS;
  }
  setPurr(petting);

  // --- Yazma hızı ve yorgunluk ---
  while (tapTimes.length && now - tapTimes[0] > RATE_WINDOW_MS) tapTimes.shift();
  const fast = tapTimes.length / (RATE_WINDOW_MS / 1000) >= FAST_RATE;
  const tired = streakStart !== null && lastTapAt - streakStart > TIRED_AFTER_MS &&
    now - lastTapAt < TIRED_LINGER_MS;

  // --- Kendi başına hareketler ---
  if (act && now >= act.until) {
    act = null;
    nextIdleAct = now + rand(IDLE_EVERY_MS);
  }
  const busy = hunting || petting || act !== null || gag.phase !== "none";
  if (!busy) {
    if (tired && !tiredYawned && now - lastTapAt > 1500) {
      // Uzun yazma serisinden sonra ilk fırsatta esner.
      tiredYawned = true;
      startAct("yawn", now);
    } else if (settings.breakReminder && now >= nextBreakAt && idle < 60000) {
      nextBreakAt = now + BREAK_REPEAT_MS;
      startAct("knock", now);
    } else if (deepSince === null && idle > (night ? NIGHT_DEEP_SLEEP_MS : DEEP_SLEEP_MS)) {
      deepSince = now;
    } else if (deepSince === null && idle > IDLE_FIRST_MS && now >= nextIdleAct) {
      startAct(IDLE_ACTS[Math.floor(Math.random() * IDLE_ACTS.length)], now);
    }
  }
  const deep = deepSince !== null && !hunting && !petting;
  const acting = act && !hunting && !petting ? act.name : null;

  updateGag(now, idle);
  const ratOut = gag.phase === "use" || gag.phase === "flee";

  // --- Mouse: imlecin ekrandaki konumunu altlık üstünde küçük ölçekte izler ---
  const mx = MOUSE_HOME.x + (input.x - 0.5) * 2 * MOUSE_RANGE.x;
  const my = MOUSE_HOME.y + (input.y - 0.5) * 2 * MOUSE_RANGE.y;
  mousePos.x = lerp(mousePos.x, mx, k);
  mousePos.y = lerp(mousePos.y, my, k);
  // Şaka sırasında bilgisayar mouse'u kenara itilir, yerini gerçek fare alır.
  const pcTarget = gag.phase === "reach" || gag.phase === "use" ? MOUSE_ASIDE : { ...mousePos, rot: 0 };
  const kPc = gag.phase === "none" ? k : kSlow;
  pcMouse.x = lerp(pcMouse.x, pcTarget.x, kPc);
  pcMouse.y = lerp(pcMouse.y, pcTarget.y, kPc);
  pcMouse.rot = lerp(pcMouse.rot, pcTarget.rot, kPc);
  mouseEl.setAttribute(
    "transform",
    `translate(${pcMouse.x.toFixed(2)} ${pcMouse.y.toFixed(2)}) rotate(${pcMouse.rot.toFixed(1)})`,
  );

  if (gag.phase === "use") {
    ratPos.x = lerp(ratPos.x, Math.min(mousePos.x, RAT_MAX_X), kSlow);
    ratPos.y = lerp(ratPos.y, mousePos.y, kSlow);
    ratEl.setAttribute(
      "transform",
      `translate(${ratPos.x.toFixed(2)} ${ratPos.y.toFixed(2)}) scale(${RAT_SCALE})`,
    );
  } else if (gag.phase === "flee") {
    // Fare sağa dönüp zıplaya zıplaya ekrandan kaçar.
    ratPos.x += dt * 0.16;
    const hop = Math.abs(Math.sin((now - gag.since) / 55)) * 4;
    ratEl.setAttribute(
      "transform",
      `translate(${ratPos.x.toFixed(2)} ${(ratPos.y - hop).toFixed(2)}) rotate(90) scale(${RAT_SCALE})`,
    );
  }

  // --- Kafa duruşu ---
  let hx = 0, hy = 0, hrot = 0;
  if (hunting) {
    hx = clamp((cursor.x - FACE.x) / 160, -1, 1) * 6;
    hy = clamp((cursor.y - 92) / 120, -1, 1) * 4;
    hrot = clamp((cursor.x - FACE.x) / 160, -1, 1) * 4;
  } else if (petting) {
    // Sevilirken kafasını ele doğru yaslar.
    hx = clamp((cursor.x - FACE.x) / 60, -1, 1) * 3;
    hy = 2 + Math.sin(now / 160) * 1.2;
    hrot = clamp((cursor.x - FACE.x) / 60, -1, 1) * 3;
  } else if (acting === "groom") {
    hx = -3;
    hy = 5 + Math.sin(now / 90) * 1.5;
    hrot = -7;
  } else if (acting === "yawn") {
    hy = -3 * Math.sin(Math.PI * actProgress("yawn", now));
  } else if (acting === "tailchase") {
    hx = 7;
    hy = 2;
    hrot = 7;
  } else if (acting === "stretch") {
    hy = 8 * Math.sin(Math.PI * actProgress("stretch", now));
  } else if (deep) {
    hy = 38;
    hrot = -5;
  }
  head.x = lerp(head.x, hx, kSlow);
  head.y = lerp(head.y, hy, kSlow);
  head.rot = lerp(head.rot, hrot, kSlow);
  headEl.setAttribute(
    "transform",
    `translate(${head.x.toFixed(2)} ${head.y.toFixed(2)}) rotate(${head.rot.toFixed(2)} 160 140)`,
  );

  // Esneme ağzı
  const yawnT = acting === "yawn" ? Math.sin(Math.PI * actProgress("yawn", now)) : 0;
  yawnEl.setAttribute("transform", `translate(160 119) scale(${yawnT.toFixed(3)})`);

  // --- Patiler ---
  for (const name of Object.keys(paws)) {
    const paw = paws[name];
    const target = pawTarget(name, now);
    paw.pos.x = lerp(paw.pos.x, target.x, k);
    paw.pos.y = lerp(paw.pos.y, target.y, k);
    paw.scale = lerp(paw.scale, target.scale ?? 1, k);
    for (const line of paw.lines) {
      line.setAttribute("x2", paw.pos.x.toFixed(2));
      line.setAttribute("y2", paw.pos.y.toFixed(2));
    }
    paw.paw.setAttribute(
      "transform",
      `translate(${paw.pos.x.toFixed(2)} ${paw.pos.y.toFixed(2)}) scale(${paw.scale.toFixed(3)})`,
    );
    // Pati aşağıdayken kol kafanın altından çıkar; havaya kalkınca öne geçer.
    const front = paw.front ? paw.pos.y < ARM_BACK_Y : paw.pos.y < ARM_FRONT_Y;
    if (front !== paw.front) {
      paw.front = front;
      armLayers[front ? "front" : "back"].appendChild(paw.arm);
    }
  }

  // --- Gözler ---
  let lx, ly;
  if (acting === "tailchase") {
    lx = 3.2;
    ly = 1.6;
  } else if (acting === "knock") {
    lx = 0;
    ly = 0; // doğrudan sana bakar
  } else if (cursor) {
    // İmlecin pencereye göre yönü; yakındayken bakış daha az sapar.
    const gaze = toward(FACE, cursor, 90);
    lx = ((gaze.x - FACE.x) / 90) * 3.2;
    ly = ((gaze.y - FACE.y) / 90) * 3.2;
  } else {
    lx = (input.x - 0.5) * 6;
    ly = (input.y - 0.5) * 5;
  }
  look.x = lerp(look.x, lx, k);
  look.y = lerp(look.y, ly, k);
  look.scale = lerp(look.scale, hunting ? 1.3 : fast ? 0.85 : 1, kSlow);
  const pupilTransform =
    `translate(${look.x.toFixed(2)} ${look.y.toFixed(2)}) scale(${look.scale.toFixed(3)})`;
  for (const el of pupilEls) el.setAttribute("transform", pupilTransform);

  if (now >= nextBlink + BLINK_MS) nextBlink = now + rand(BLINK_EVERY_MS);
  const blinking = now >= nextBlink;
  const sleepy = idle > (night ? NIGHT_SLEEP_MS : SLEEP_MS) && acting === null;
  const happy = petting;
  const shut = !hunting && !happy &&
    (deep || sleepy || blinking || acting === "groom" || acting === "yawn" || acting === "stretch");
  const lids = !hunting && !happy && !shut && acting !== "knock" && (tired || night);

  svg.classList.toggle("eyes-shut", shut);
  svg.classList.toggle("eyes-happy", happy);
  svg.classList.toggle("lids", lids);
  svg.classList.toggle("fast", fast && !hunting && !petting);
  svg.classList.toggle("grooming", acting === "groom");
  svg.classList.toggle("yawning", acting === "yawn");
  svg.classList.toggle("knocking", acting === "knock");
  svg.classList.toggle("deep-sleep", deep);
  svg.classList.toggle("hunting", hunting || acting === "tailchase");
  svg.classList.toggle("clicking", input.mouseDown);
  svg.classList.toggle("rat-mode", ratOut);

  requestAnimationFrame(frame);
}

// ---------------------------------------------------------------------------
// Başlangıç ve girdi kaynağı
// ---------------------------------------------------------------------------
applySettings({});
requestAnimationFrame(frame);
// Açılışta bir gerinir. Mevsimlik süs için tarih saatte bir yeniden denetlenir.
setTimeout(() => startAct("stretch", performance.now()), 600);
setInterval(() => applySettings({}), 3600 * 1000);

if (window.__TAURI__) {
  const { event, core } = window.__TAURI__;
  event.listen("cat-input", (e) => onInput(e.payload));
  event.listen("cat-settings", (e) => applySettings(e.payload));
  event.listen("cat-visible", (e) => applySettings({ visible: e.payload }));
  core.invoke("get_settings").then(applySettings);

  // Güncelleme denetimi: GitHub'daki son sürümün etiketi Rust tarafına
  // bildirilir; daha yeniyse tepsi menüsünde indirme satırı belirir.
  const checkForUpdate = async () => {
    if (!settings.updateCheck) return;
    try {
      const response = await fetch(UPDATE_URL, { headers: { Accept: "application/vnd.github+json" } });
      if (!response.ok) return;
      const release = await response.json();
      if (typeof release.tag_name === "string") {
        await core.invoke("report_latest_version", { tag: release.tag_name });
      }
    } catch {
      // Çevrimdışı olmak hata değildir; bir sonraki denetimde tekrar denenir.
    }
  };
  setTimeout(checkForUpdate, UPDATE_FIRST_MS);
  setInterval(checkForUpdate, UPDATE_EVERY_MS);
} else {
  // Tarayıcı önizlemesi: index.html doğrudan açıldığında sayfanın kendi
  // klavye/mouse olaylarıyla aynı yükü üretir (Rust tarafı olmadan deneme).
  // Adres satırı seçenekleri: ?skin= &desk= &acc= &lang= &sound=1
  //   &date=2026-12-25 &hour=2 (tarih/saat), &act=yawn|tailchase|stretch|knock|groom,
  //   &idle=60 (şu kadar saniyedir boşta), &typing=8 (saniyede tuş), &tired, &gag
  const params = new URLSearchParams(location.search);
  if (params.has("date") || params.has("hour")) {
    const base = params.has("date") ? new Date(params.get("date") + "T12:00:00") : new Date();
    if (params.has("hour")) base.setHours(Number(params.get("hour")));
    clock = () => base;
  }
  applySettings({
    skin: params.get("skin") ?? "scottish",
    desk: params.get("desk") ?? "wood",
    accessory: params.get("acc") ?? "none",
    lang: params.get("lang") ?? "tr",
    sound: params.has("sound"),
  });

  const sim = { ...input };
  const held = { left: new Set(), right: new Set() };
  const LEFT = new Set("qwertasdfgzxcvb12345`".split("").concat(["Tab", "Escape", "CapsLock"]));
  const sideOf = (e) =>
    LEFT.has(e.key.length === 1 ? e.key.toLowerCase() : e.key) || e.location === 1 ? "left" : "right";
  const push = () => onInput({ ...sim });
  addEventListener("keydown", (e) => {
    if (e.repeat) return;
    const s = sideOf(e);
    held[s].add(e.code);
    sim[s + "Taps"]++;
    sim[s + "Held"] = true;
    sim.device = "keyboard";
    push();
  });
  addEventListener("keyup", (e) => {
    for (const s of ["left", "right"]) {
      held[s].delete(e.code);
      sim[s + "Held"] = held[s].size > 0;
    }
    push();
  });
  addEventListener("mousemove", (e) => {
    sim.x = sim.cx = e.clientX / innerWidth;
    sim.y = sim.cy = e.clientY / innerHeight;
    sim.device = "mouse";
    push();
  });
  addEventListener("mousedown", () => { sim.mouseDown = true; sim.device = "mouse"; push(); });
  addEventListener("mouseup", () => { sim.mouseDown = false; push(); });
  document.body.style.background = "#dfe6ee";

  const now = performance.now();
  if (params.has("gag")) {
    sim.device = "mouse";
    push();
    setGagPhase("reach", now);
  }
  if (params.has("act")) setTimeout(() => startAct(params.get("act"), performance.now()), 900);
  if (params.has("idle")) lastActivity = now - Number(params.get("idle")) * 1000;
  if (params.has("tired")) {
    streakStart = now - TIRED_AFTER_MS - 1000;
    lastTapAt = now;
    tiredYawned = true;
  }
  if (params.has("typing")) {
    setInterval(() => {
      const s = Math.random() < 0.5 ? "left" : "right";
      sim[s + "Taps"]++;
      sim.device = "keyboard";
      push();
    }, 1000 / Number(params.get("typing")));
  }
}
