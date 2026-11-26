// Kedinin animasyonu. Rust tarafı "cat-input" olayıyla şu yükü gönderir:
// { device: "keyboard" | "mouse", leftHeld, rightHeld, leftTaps, rightTaps,
//   mouseDown, x, y, cx, cy }
// x, y  : imlecin ekrandaki 0..1 konumu
// cx, cy: imlecin kedi penceresine göre konumu (0..1 pencerenin içi; dışarıda
//         negatif ya da 1'den büyük olabilir, bilinmiyorsa null)

const svg = document.getElementById("cat");
const SVG_NS = "http://www.w3.org/2000/svg";
const VIEW = { w: 320, h: 240 };

// ---- Sahne ölçüleri (SVG koordinatları) ----
const KB = { x: 34, y: 175, w: 150, h: 40, cols: 12, rows: 3 };
const MOUSE_HOME = { x: 250, y: 195 };
const MOUSE_RANGE = { x: 26, y: 8 }; // mouse'un altlık üstünde gezebildiği alan
// Kedi, klavyenin arkasında otursun diye sahnede sola kaydırılmıştır
// (index.html içindeki translate(-26 0) ile aynı değer).
const CAT_DX = -26;
const FACE = { x: 160 + CAT_DX, y: 100 }; // iki gözün ortası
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

// ---- Zamanlamalar (ms) ----
const TAP_MS = 130; // bir vuruşta patinin aşağıda kalacağı en kısa süre
const LIFT_MS = 45; // art arda vuruşlar arasında patinin kalktığı süre
const SLEEP_MS = 6000; // bu kadar süre girdi yoksa kedi gözlerini kapatır
const GROOM_FIRST_MS = 3500; // boşta kaldıktan sonra ilk yalanma
const GROOM_EVERY_MS = [14000, 24000]; // sonraki yalanmalar arası (rastgele)
const GROOM_MS = 2800; // bir yalanmanın süresi
const BLINK_EVERY_MS = [2500, 6000];
const BLINK_MS = 130;

// ---- Av (imleci kovalama) ayarları ----
const HUNT_MARGIN = 12; // imleç pencerenin bu kadar dışına kadar "üstünde" sayılır
const HUNT_DECAY_MS = 600; // hareket enerjisinin sönme süresi
const HUNT_START = 260; // enerji bunu geçince av başlar
const HUNT_STOP = 60; // enerji bunun altına inince av biter
const HUNT_REACH = 92; // patinin omuzdan uzanabildiği en uzak mesafe
const SWIPE_MS = 260; // pati değiştirme aralığı
// Pati bu yüksekliğin üstüne çıkınca kol kafanın önüne geçer.
const ARM_FRONT_Y = 147;

// ---- "Cebinden gerçek fare çıkarma" şakası ----
const GAG = {
  FIRST_MS: 10000, // açılıştan sonra en erken
  CHECK_MS: 1000, // mouse kullanılırken bu aralıkla zar atılır
  CHANCE: 0.05, // her zarda şakanın başlama olasılığı
  COOLDOWN_MS: 45000, // iki şaka arası en kısa süre
  REACH_MS: 450, // patinin cebe uzanma süresi
  USE_MS: 9000, // fareyi mouse gibi kullanma süresi
  FLEE_MS: 900, // farenin kaçma süresi
};

// ---- Klavye tuşlarını çiz ----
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
      keysGroup.appendChild(el);
      keyEls[r].push({ el, cx: x + kw / 2, cy: y + kh / 2 });
    }
  }
}

// ---- Durum ----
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
const pupilEls = [...document.querySelectorAll(".pupil-g")];
const mousePos = { ...MOUSE_HOME }; // imleci izleyen "sanal" mouse konumu
const pcMouse = { ...MOUSE_HOME, rot: 0 }; // çizilen bilgisayar mouse'u
const ratPos = { ...POCKET };
const gag = { phase: "none", since: 0, allowedAt: performance.now() + GAG.FIRST_MS, nextCheck: 0 };
const head = { x: 0, y: 0, rot: 0 };
const look = { x: 0, y: 0, scale: 1 };

const rand = ([min, max]) => min + Math.random() * (max - min);
let lastActivity = performance.now();
let cursor = null; // imlecin SVG koordinatlarındaki konumu (biliniyorsa)
let huntEnergy = 0;
let hunting = false;
let groomStart = -Infinity; // süren yalanmanın başlangıcı
let nextGroom = lastActivity + GROOM_FIRST_MS;
let nextBlink = lastActivity + rand(BLINK_EVERY_MS);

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
}

function cursorOverCat() {
  return cursor !== null &&
    cursor.x > -HUNT_MARGIN && cursor.x < VIEW.w + HUNT_MARGIN &&
    cursor.y > -HUNT_MARGIN && cursor.y < VIEW.h + HUNT_MARGIN;
}

function onInput(next) {
  for (let i = next.leftTaps - input.leftTaps; i > 0; i--) tap("left");
  for (let i = next.rightTaps - input.rightTaps; i > 0; i--) tap("right");
  Object.assign(input, next);

  // İmleç kedinin üstündeyken kat ettiği yol "av enerjisi" olarak birikir.
  const before = cursor;
  cursor = input.cx == null ? null : { x: input.cx * VIEW.w, y: input.cy * VIEW.h };
  if (before && cursorOverCat()) {
    huntEnergy += Math.hypot(cursor.x - before.x, cursor.y - before.y);
  }

  const now = performance.now();
  lastActivity = now;
  groomStart = -Infinity; // girdi gelince yalanmayı bırak
  nextGroom = now + GROOM_FIRST_MS;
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
      if (usingMouse && !hunting && now >= gag.nextCheck) {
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

// ---- Çizim döngüsü ----
const lerp = (a, b, t) => a + (b - a) * t;
const clamp = (v, min, max) => Math.max(min, Math.min(max, v));

/** `from` noktasından `to` noktasına doğru, en çok `max` uzunlukta bir adım. */
function toward(from, to, max) {
  const dx = to.x - from.x, dy = to.y - from.y;
  const dist = Math.hypot(dx, dy) || 1;
  const len = Math.min(dist, max);
  return { x: from.x + (dx / dist) * len, y: from.y + (dy / dist) * len };
}

function pawTarget(name, now, grooming) {
  const paw = paws[name];

  // Av: patiler sırayla imlece doğru hamle yapar, diğeri havada bekler.
  if (hunting) {
    const turn = Math.floor(now / SWIPE_MS) % 2 === 0 ? "left" : "right";
    if (name === turn) return toward(paw.shoulder, cursor, HUNT_REACH);
    return { x: paw.rest.x, y: paw.rest.y - 8 };
  }
  // Şaka: sağ pati önce cebe uzanır, sonra farenin sırtında durur.
  if (name === "right" && gag.phase === "reach") return POCKET;
  if (name === "right" && gag.phase === "use") {
    return { x: ratPos.x, y: ratPos.y + (input.mouseDown ? 17 : 15) };
  }
  // Yalanma: sol pati ağza gider ve küçük hareketlerle yalanır.
  if (grooming && name === "left") {
    return { x: FACE.x - 19 + head.x, y: 131 + Math.sin(now / 90) * 3.5 };
  }
  // Mouse kullanılırken sağ pati mouse'un üstünde durur.
  if (name === "right" && input.device === "mouse") {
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
  // Kare hızından bağımsız yumuşatma katsayıları.
  const dt = Math.min(now - prev, 50);
  prev = now;
  const k = 1 - Math.exp(-dt / 28);
  const kSlow = 1 - Math.exp(-dt / 90);
  const idle = now - lastActivity;

  // --- Av durumu ---
  huntEnergy *= Math.exp(-dt / HUNT_DECAY_MS);
  if (!cursorOverCat()) hunting = false;
  else if (huntEnergy > HUNT_START) hunting = true;
  else if (huntEnergy < HUNT_STOP) hunting = false;

  // --- Yalanma durumu (yalnızca boştayken) ---
  if (idle > GROOM_FIRST_MS && now >= nextGroom) {
    groomStart = now;
    nextGroom = now + GROOM_MS + rand(GROOM_EVERY_MS);
  }
  const grooming = !hunting && now - groomStart < GROOM_MS;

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

  // --- Kafa: avda imlece döner, yalanırken patiye eğilip sallanır ---
  let hx = 0, hy = 0, hrot = 0;
  if (hunting) {
    hx = clamp((cursor.x - FACE.x) / 160, -1, 1) * 6;
    hy = clamp((cursor.y - 92) / 120, -1, 1) * 4;
    hrot = clamp((cursor.x - FACE.x) / 160, -1, 1) * 4;
  } else if (grooming) {
    hx = -3;
    hy = 5 + Math.sin(now / 90) * 1.5;
    hrot = -7;
  }
  head.x = lerp(head.x, hx, kSlow);
  head.y = lerp(head.y, hy, kSlow);
  head.rot = lerp(head.rot, hrot, kSlow);
  headEl.setAttribute(
    "transform",
    `translate(${head.x.toFixed(2)} ${head.y.toFixed(2)}) rotate(${head.rot.toFixed(2)} 160 140)`,
  );

  // --- Patiler ---
  for (const name of Object.keys(paws)) {
    const paw = paws[name];
    const target = pawTarget(name, now, grooming);
    paw.pos.x = lerp(paw.pos.x, target.x, k);
    paw.pos.y = lerp(paw.pos.y, target.y, k);
    for (const line of paw.lines) {
      line.setAttribute("x2", paw.pos.x.toFixed(2));
      line.setAttribute("y2", paw.pos.y.toFixed(2));
    }
    paw.paw.setAttribute("transform", `translate(${paw.pos.x.toFixed(2)} ${paw.pos.y.toFixed(2)})`);
    // Pati aşağıdayken kol kafanın altından çıkar; havaya kalkınca öne geçer.
    const front = paw.pos.y < ARM_FRONT_Y;
    if (front !== paw.front) {
      paw.front = front;
      armLayers[front ? "front" : "back"].appendChild(paw.arm);
    }
  }

  // --- Gözler: imlece bakar; avda göz bebekleri büyür ---
  let lx, ly;
  if (cursor) {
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
  look.scale = lerp(look.scale, hunting ? 1.3 : 1, kSlow);
  const pupilTransform =
    `translate(${look.x.toFixed(2)} ${look.y.toFixed(2)}) scale(${look.scale.toFixed(3)})`;
  for (const el of pupilEls) el.setAttribute("transform", pupilTransform);

  // --- Göz kırpma, uyuklama ---
  if (now >= nextBlink + BLINK_MS) nextBlink = now + rand(BLINK_EVERY_MS);
  const blinking = now >= nextBlink;
  const sleepy = idle > SLEEP_MS;
  svg.classList.toggle("eyes-shut", !hunting && (grooming || sleepy || blinking));
  svg.classList.toggle("grooming", grooming);
  svg.classList.toggle("hunting", hunting);
  svg.classList.toggle("clicking", input.mouseDown);
  svg.classList.toggle("rat-mode", ratOut);

  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);

// ---- Kedi seçimi ----
const SKINS = ["tabby", "scottish", "british"];
function setSkin(skin) {
  if (!SKINS.includes(skin)) return;
  for (const s of SKINS) svg.classList.toggle("skin-" + s, s === skin);
}

// ---- Girdi kaynağı ----
if (window.__TAURI__) {
  const { event, core } = window.__TAURI__;
  event.listen("cat-input", (e) => onInput(e.payload));
  event.listen("cat-skin", (e) => setSkin(e.payload));
  core.invoke("get_skin").then(setSkin);
} else {
  // Tarayıcı önizlemesi: index.html doğrudan açıldığında sayfanın kendi
  // klavye/mouse olaylarıyla aynı yükü üretir (Rust tarafı olmadan deneme).
  // Kedi adres satırından seçilir: index.html?skin=british
  const params = new URLSearchParams(location.search);
  setSkin(params.get("skin") ?? "scottish");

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

  // index.html?gag ile şaka hemen başlatılır (önizleme için).
  if (params.has("gag")) {
    sim.device = "mouse";
    push();
    setGagPhase("reach", performance.now());
  }
}
