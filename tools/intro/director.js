// Tanıtım videosunun "yönetmeni": gerçek kedi arayüzünü (ui/index.html) bir
// iframe içinde açar ve ona sahte klavye/mouse girdisi göndererek sahneleri
// sırayla oynatır. Kayıt için bkz. record.sh.
//
// Sahne başlıklarını ve sürelerini değiştirmek için en alttaki `run()` içine bak.

const stage = document.getElementById("stage");
const captionEl = document.getElementById("caption");
const cursorEl = document.getElementById("cursor");
const STAGE = { x: 80, y: 22, w: 560, h: 420 };

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const lerp = (a, b, t) => a + (b - a) * t;

let cw; // kedinin penceresi
const run = (code) => cw.eval(code); // kedinin kendi değişkenlerine erişim
const sim = {
  device: "keyboard", leftHeld: false, rightHeld: false, leftTaps: 0, rightTaps: 0,
  mouseDown: false, x: 0.5, y: 0.5, cx: 3, cy: 3,
};
const push = () => cw.onInput({ ...sim });

/** Kedi kendi kendine bir şey başlatmasın, uyuklamasın. */
let awake = true;
function hold() {
  run("nextIdleAct = Infinity; nextSurpriseCheck = Infinity; nextBreakAt = Infinity;");
  if (awake) run("lastActivity = performance.now();");
}

async function caption(text) {
  captionEl.classList.add("out");
  await sleep(180);
  captionEl.textContent = text;
  captionEl.classList.remove("out");
}

/** Sahte imleci kedi penceresine göre (0..1) konuma taşır; null ise gizler. */
function cursor(cx, cy) {
  if (cx == null) {
    cursorEl.style.display = "none";
    sim.cx = 3;
    sim.cy = 3;
    return;
  }
  cursorEl.style.display = "block";
  cursorEl.style.left = STAGE.x + cx * STAGE.w - 4 + "px";
  cursorEl.style.top = STAGE.y + cy * STAGE.h - 2 + "px";
  sim.cx = cx;
  sim.cy = cy;
}

/** `ms` boyunca saniyede `rate` tuşla yazar. */
async function type(ms, rate) {
  const end = performance.now() + ms;
  sim.device = "keyboard";
  while (performance.now() < end) {
    sim[(Math.random() < 0.5 ? "left" : "right") + "Taps"]++;
    push();
    await sleep((1000 / rate) * (0.7 + Math.random() * 0.6));
  }
}

/** Ekrandaki imleci (kedinin dışındayken) `ms` boyunca noktalar arasında gezdirir. */
async function mouse(ms, points, clicks = []) {
  const start = performance.now();
  sim.device = "mouse";
  for (;;) {
    const t = (performance.now() - start) / ms;
    if (t >= 1) break;
    const f = t * (points.length - 1);
    const i = Math.min(Math.floor(f), points.length - 2);
    const u = f - i;
    const e = u * u * (3 - 2 * u);
    sim.x = lerp(points[i][0], points[i + 1][0], e);
    sim.y = lerp(points[i][1], points[i + 1][1], e);
    sim.mouseDown = clicks.some(([from, to]) => t >= from && t < to);
    push();
    await sleep(16);
  }
  sim.mouseDown = false;
  push();
}

const act = (name) => cw.startAct(name, cw.performance.now());
const endAct = () => run("act = null;");
const look = (settings) => cw.applySettings(settings);

async function timeline() {
  // ---- Açılış ----
  await sleep(1900);
  document.getElementById("title").classList.add("out");
  endAct(); // açılıştaki gerinmeyi kes

  await caption("Sen yazarsın, o da yazar");
  await type(2200, 5);

  await caption("Mouse'u da kullanır");
  await mouse(2400, [[0.5, 0.5], [0.85, 0.3], [0.2, 0.75], [0.7, 0.8], [0.45, 0.4]], [[0.42, 0.52], [0.8, 0.9]]);

  await caption("Hızlı yazınca ter döker");
  await type(2100, 13);

  await caption("İmleci yakalamaya çalışır");
  sim.device = "mouse";
  for (let i = 0; i < 40; i++) {
    cursor(0.18 + Math.random() * 0.62, 0.2 + Math.random() * 0.5);
    push();
    await sleep(58);
  }
  cursor(null);
  push();

  await sleep(450); // av heyecanı yatışsın
  await caption("Sevilmeye bayılır");
  // Yavaş okşama: hızlı hareket avı başlatır, yavaşı mırlatır.
  for (let i = 0; i < 135; i++) {
    cursor(0.42 + Math.sin(i / 20) * 0.1, 0.33 + Math.cos(i / 14) * 0.03);
    push();
    await sleep(20);
  }
  cursor(null);
  push();
  await sleep(350);

  await caption("Canı sıkılınca yalanır");
  act("groom");
  await sleep(2000);
  endAct();

  await caption("Cebinden mama çıkarıp yer");
  act("snack");
  await sleep(3500);
  endAct();

  await caption("Bazen mouse yerine gerçek fare kullanır");
  sim.device = "mouse";
  push();
  cw.setGagPhase("reach", cw.performance.now());
  await sleep(500);
  await mouse(2900, [[0.5, 0.5], [0.3, 0.3], [0.7, 0.7], [0.35, 0.65], [0.6, 0.35]], [[0.3, 0.4], [0.55, 0.65], [0.8, 0.9]]);
  sim.device = "keyboard"; // klavyeye geçince fare kaçar
  push();
  await sleep(900);

  await caption("Durduk yere trip atar");
  act("grump");
  await sleep(2600);
  endAct();

  await caption("Sana mesaj yazar");
  act("message");
  run(`act.text = "seni seviyorum ♥"; act.ms = 400 + act.text.length * TYPE_MS + MESSAGE_HOLD_MS; act.until = act.since + act.ms;`);
  await sleep(4700);
  endAct();

  await caption("Bazen kendini kaptırır...");
  act("frenzy");
  await sleep(6400);
  endAct();

  await caption("Yorulunca klavyede uyur");
  awake = false;
  run("lastActivity = performance.now() - 100000; deepSince = performance.now();");
  await sleep(2500);
  awake = true;
  push(); // uyandır
  await sleep(300);

  await caption("Mola zamanını hatırlatır");
  act("knock");
  await sleep(2400);
  endAct();

  await caption("Üç kedi, dört masa, aksesuarlar");
  const looks = [
    { skin: "tabby", desk: "light", accessory: "glasses" },
    { skin: "british", desk: "gamer", accessory: "headphones" },
    { skin: "scottish", desk: "pastel", accessory: "bowtie" },
    { skin: "tabby", desk: "wood", accessory: "none", winter: true },
    { skin: "british", desk: "light", accessory: "bowtie" },
  ];
  for (const { winter, ...settings } of looks) {
    run(`clock = () => new Date("${winter ? "2026-12-25" : "2026-10-10"}T14:00:00");`);
    look(settings);
    await type(720, 7);
  }
  look({ skin: "scottish", desk: "wood", accessory: "none" });
  await type(500, 6);

  // ---- Kapanış ----
  captionEl.classList.add("out");
  document.getElementById("end").classList.remove("out");
  await sleep(2300);
  fetch("/done").catch(() => {});
}

stage.addEventListener("load", async () => {
  cw = stage.contentWindow;
  cw.document.body.style.background = "transparent";
  setInterval(hold, 80);
  hold();
  // Kayıt başlayana kadar başlık kartında bekle (record.sh /go ile haber verir).
  for (;;) {
    try {
      const response = await fetch("/go");
      if (response.status === 200) break;
    } catch { /* sunucu yoksa doğrudan başla */ break; }
    await sleep(100);
  }
  timeline();
});
