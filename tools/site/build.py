#!/usr/bin/env python3
"""Miyavsu web sitesini (https://miyavsu.com) üretir: docs/index.html (Türkçe),
docs/en/index.html (İngilizce), docs/sitemap.xml, docs/robots.txt ve
docs/llms.txt.

Metinleri değiştirmek için aşağıdaki PAGES sözlüğünü düzenleyip betiği yeniden
çalıştır:

    python3 tools/site/build.py

Yayınlama: barındırmadaki Plesk, GitHub deposunu kendisi çeker ve alan adının
belge kök dizini deponun `docs` klasörüdür. Yani bu betiği çalıştırdıktan sonra
değişiklikleri `git push` ile göndermek siteyi günceller.

Site başka bir adrese taşınırsa yalnızca BASE değerini değiştirmek yeterlidir.
"""
import datetime
import html
import json
import os

BASE = "https://miyavsu.com/"
REPO = "https://github.com/halilcankaroglu/miyavsu"
DOWNLOAD = REPO + "/releases/latest"
PORTABLE = REPO + "/releases/latest/download/Miyavsu-portable.exe"
LICENSE_URL = REPO + "/blob/main/LICENSE"
AUTHOR = "Halil Çankaroğlu"
EMAIL = "halilcnk@gmail.com"

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DOCS = os.path.join(ROOT, "docs")
with open(os.path.join(ROOT, "src-tauri", "tauri.conf.json"), encoding="utf-8") as f:
    VERSION = json.load(f)["version"]
TODAY = datetime.date.today().isoformat()

PAGES = {
    "tr": {
        "path": "",
        "locale": "tr_TR",
        "title": "Miyavsu: Seni taklit eden masaüstü kedisi (Windows, ücretsiz)",
        "description": "Miyavsu, sen klavye ve mouse kullandıkça seni taklit eden ücretsiz masaüstü "
        "kedisidir. Windows 10 ve 11 için indir; hangi tuşa bastığını kaydetmez.",
        "nav": [("#ozellikler", "Özellikler"), ("#kediler", "Kediler"), ("#sss", "Sorular"), (REPO, "GitHub")],
        "other_lang": ("en/", "English"),
        "h1": "Seni taklit eden masaüstü kedisi",
        "lede": "Miyavsu, Windows için ücretsiz bir masaüstü kedisidir. Ekranının köşesinde oturur; "
        "sen klavye kullanınca klavyeye, mouse kullanınca mouse'a uzanır. Boş kalınca da kendi "
        "kendine oyalanır.",
        "download": "Windows için indir",
        "portable": "Kurulumsuz sürüm",
        "facts": [
            "Ücretsiz, reklamsız",
            "Windows 10 ve Windows 11",
            "Hangi tuşa bastığını kaydetmez",
            f"Güncel sürüm {VERSION}",
        ],
        "video_label": "Miyavsu'nun hareketlerini gösteren tanıtım videosu",
        "features_title": "Neler yapar",
        "features_intro": "Kedi yalnızca seni taklit etmez; canı sıkılır, acıkır, trip atar. "
        "Rastgele hareketlerin hepsi karışık sırayla döner, aynısı art arda gelmez.",
        "features": [
            ("yazma", "Seninle yazar", "Bastığın tuşun tarafındaki patisiyle klavyeye vurur."),
            ("mouse", "Mouse kullanır", "Sen mouse'a geçince o da geçer; tıklayınca tıklar."),
            ("kovalama", "İmleci kovalar", "İmleci üstünde hızlıca gezdirirsen yakalamaya çalışır."),
            ("sevme", "Sevilmeye bayılır", "İmleci kafasında yavaşça gezdir; mırlar, kalpler çıkar."),
            ("yalanma", "Oyalanır", "Boş kalınca yalanır, esner, kuyruğuna pati atar."),
            ("mama", "Mama yer", "Obur kedi: cebinden kuru mama çıkarıp çıtır çıtır yer."),
            ("fare", "Gerçek fare kullanır", "Bazen mouse'u kenara itip cebinden çıkardığı fareyi kullanır."),
            ("trip", "Trip atar", "Durduk yere kulaklarını yatırıp somurtur, sonra unutur."),
            ("mesaj", "Mesaj yazar", "Kendi kendine yazıp sana \"seni seviyorum\" gibi notlar bırakır."),
            ("miyav", "Kendini kaptırır", "Gittikçe hızlanarak kedi dilinde yazar: miyav miyavv mrrr."),
            ("uyku", "Uyur", "Uzun süre boş kalınca kafasını klavyeye koyup uyur, uyanınca gerinir."),
            ("mola", "Mola hatırlatır", "50 dakika aralıksız çalışırsan ekranı tıklatıp haber verir."),
        ],
        "also": "Hızlı yazınca kulaklarını yatırıp ter döker, uzun süre yazınca yorulur, gece yarısından "
        "sonra uykulu bakar. Başka bir uygulama tam ekrana geçince kendiliğinden gizlenir.",
        "looks_title": "Üç kedi, dört masa",
        "looks_intro": "Kedini, masasını ve aksesuarını kediye sağ tıklayınca açılan menüden seçersin.",
        "looks": [
            ("Kediler", "Behlül (beyaz Scottish), Odin (sarı tekir) ve Ares (gri British). Her biri erkek ya da kirpikli kız olabilir."),
            ("Masalar", "Ahşap, açık renk, renkli klavyeli oyuncu masası ve pastel."),
            ("Aksesuarlar", "Papyon, gözlük, kulaklık; kızlara iki örgü ya da yan örgü, erkeklere ters şapka. Kışın bere, yazın güneş gözlüğü."),
            ("Boyut", "Küçük, orta ya da büyük; sürükleyip istediğin yere koyarsın, yerini hatırlar."),
        ],
        "shots": [
            ("tema-sapka", "Ters beyzbol şapkalı sarı tekir kedi Odin, açık renk masada"),
            ("tema-oyuncu", "Kulaklıklı gri British kedi Ares, renkli klavyeli oyuncu masasında"),
            ("tema-orgu", "Kirpikli, iki sarı örgülü beyaz Scottish kız kedi, pastel masada"),
            ("tema-bere", "Kış beresi takmış sarı tekir kedi Odin"),
        ],
        "steps_title": "Nasıl kurulur",
        "steps": [
            ("İndir", "GitHub'daki son sürüm sayfasından kurulum dosyasını (setup.exe) indir."),
            ("Çalıştır", "Windows \"kişisel bilgisayarınızı korudu\" derse \"Ek bilgi\"ye, sonra "
             "\"Yine de çalıştır\"a tıkla. Uygulama henüz imzalı olmadığı için bu uyarı çıkar."),
            ("Ayarla", "Kedi sağ alt köşede belirir. Ayarlar için kediye sağ tıkla ya da saatin yanındaki kedi simgesini kullan."),
        ],
        "privacy_title": "Gizlilik",
        "privacy_lede": "Klavyeni izleyen bir uygulamaya güvenmek için ne yaptığını bilmen gerekir. "
        "Miyavsu'nun kaynak kodunun tamamı açıktır.",
        "privacy": [
            "Hangi tuşa bastığını kaydetmez ve göndermez. Yalnızca \"klavyenin sol ya da sağ yarısında "
            "bir tuşa basıldı\" bilgisini kullanır.",
            "Günlük sayaç (kaç tuş, kaç tık) yalnızca sayı tutar ve bilgisayarında kalır.",
            "İnternete tek bağlantısı günde bir kez yapılan güncelleme denetimidir; ayarlardan kapatılabilir.",
            "Hesap, kayıt ya da reklam yoktur.",
        ],
        "faq_title": "Sık sorulan sorular",
        "faq": [
            ("Miyavsu nedir?",
             "Miyavsu, Windows için ücretsiz bir masaüstü kedisidir. Ekranın köşesinde, diğer "
             "pencerelerin üstünde durur; sen klavye kullandığında patileriyle klavyeye, mouse "
             "kullandığında mouse'a uzanarak seni taklit eder."),
            ("Miyavsu ücretli mi?",
             "Hayır. Miyavsu ücretsizdir; kişisel ve ticari olmayan kullanım serbesttir. Reklam ya da "
             "uygulama içi satın alma yoktur."),
            ("Hangi işletim sistemlerinde çalışır?",
             "Şu an Windows 10 ve Windows 11'de çalışır. macOS ve Linux sürümleri üzerinde çalışılıyor."),
            ("Yazdıklarımı kaydediyor mu?",
             "Hayır. Kediyi hareket ettirmek için yalnızca klavyenin sol ya da sağ yarısında bir tuşa "
             "basıldığı bilgisini kullanır; hangi tuş olduğu hiçbir yere yazılmaz ve gönderilmez."),
            ("Windows neden güvenlik uyarısı gösteriyor?",
             "Uygulama henüz dijital olarak imzalı değildir, bu yüzden Windows ilk açılışta \"Windows "
             "kişisel bilgisayarınızı korudu\" uyarısını gösterebilir. \"Ek bilgi\"ye, ardından \"Yine "
             "de çalıştır\"a tıklayarak devam edebilirsin."),
            ("Çalışırken rahatsız eder mi?",
             "Kedi küçük bir yer kaplar; çevresindeki boş alan tıklamaları altındaki pencereye geçirir. "
             "Tam ekran oyun ya da video açıldığında gizlenir. Sürükleyerek başka bir yere "
             "taşıyabilir, sağ tık menüsünden küçültebilir ya da geçici olarak gizleyebilirsin."),
            ("Ayarlar nerede?",
             "Kediye sağ tıkla ya da sistem tepsisindeki (saatin yanındaki) kedi simgesini kullan. "
             "Menüde kedi, cinsiyet, boyut, masa, aksesuar, ses, dil ve Windows başlangıcında açılma "
             "seçenekleri vardır."),
            ("Kaynak kodu açık mı?",
             "Evet. Kaynak kod GitHub'da herkese açıktır ve PolyForm Noncommercial 1.0.0 lisansıyla "
             "yayınlanır: kişisel ve ticari olmayan kullanım serbesttir, ticari kullanım için "
             "geliştiriciyle iletişime geçmek gerekir."),
            ("Miyavsu'yu kim geliştirdi?",
             f"Miyavsu'yu {AUTHOR} geliştirdi. Uygulama Rust ve Tauri ile yazılmıştır."),
        ],
        "cta_title": "Masana bir kedi koy",
        "cta_text": "Kurulum bir dakikadan kısa sürer. Beğenmezsen tepsi menüsünden tek tıkla kapatırsın.",
        "source": "Kaynak kod",
        "footer_dev": "Geliştirici",
        "footer_license": "Lisans",
        "footer_updated": "Son güncelleme",
        "app_description": "Sen klavye ve mouse kullandıkça seni taklit eden ücretsiz masaüstü kedisi.",
    },
    "en": {
        "path": "en/",
        "locale": "en_US",
        "title": "Miyavsu: the desktop cat that copies your typing (free, Windows)",
        "description": "Miyavsu is a free desktop cat that copies you as you type and use the mouse. "
        "Download it for Windows 10 and 11; it never records which keys you press.",
        "nav": [("#features", "Features"), ("#cats", "Cats"), ("#faq", "Questions"), (REPO, "GitHub")],
        "other_lang": ("../", "Türkçe"),
        "h1": "The desktop cat that copies you",
        "lede": "Miyavsu is a free desktop cat for Windows. It sits in the corner of your screen, "
        "taps the keyboard when you type and reaches for the mouse when you do. Leave it alone and "
        "it keeps itself busy.",
        "download": "Download for Windows",
        "portable": "Portable version",
        "facts": [
            "Free, no ads",
            "Windows 10 and Windows 11",
            "Never records which keys you press",
            f"Current version {VERSION}",
        ],
        "video_label": "Intro video showing what Miyavsu does",
        "features_title": "What it does",
        "features_intro": "The cat does more than copy you: it gets bored, hungry and grumpy. Its random "
        "moves come in a shuffled order, and the same one never plays twice in a row.",
        "features": [
            ("yazma", "Types with you", "Taps the keyboard with the paw on the side of the key you pressed."),
            ("mouse", "Uses the mouse", "Switches to the mouse when you do, and clicks when you click."),
            ("kovalama", "Chases the pointer", "Wave the pointer over it quickly and it tries to catch it."),
            ("sevme", "Loves being petted", "Move the pointer slowly over its head; it purrs and hearts float up."),
            ("yalanma", "Keeps busy", "When idle it grooms, yawns and bats at its own tail."),
            ("mama", "Snacks", "A hungry cat: pulls kibble from its pocket and crunches away."),
            ("fare", "Uses a real mouse", "Sometimes pushes the mouse aside and uses a live one instead."),
            ("trip", "Sulks", "Flattens its ears and pouts for no reason, then forgets about it."),
            ("mesaj", "Writes to you", "Types on its own and leaves you notes like \"i love you\"."),
            ("miyav", "Gets carried away", "Types faster and faster in cat language: meow, mrrr."),
            ("uyku", "Sleeps", "After a long idle it naps on the keyboard and stretches when it wakes."),
            ("mola", "Reminds you to rest", "After 50 minutes of non-stop work it taps on the screen."),
        ],
        "also": "Type fast and its ears go back and it sweats; type for a long time and it gets tired; "
        "after midnight it looks sleepy. It hides on its own when another app goes full screen.",
        "looks_title": "Three cats, four desks",
        "looks_intro": "Right-click the cat to pick its look, desk and accessory.",
        "looks": [
            ("Cats", "Behlül (white Scottish), Odin (orange tabby) and Ares (grey British). Each can be a boy or a girl with eyelashes."),
            ("Desks", "Wood, light, a gamer desk with a rainbow keyboard, and pastel."),
            ("Accessories", "Bow tie, glasses, headphones; twin braids or a side braid for girls, a backwards cap for boys. A beanie in winter, sunglasses in summer."),
            ("Size", "Small, medium or large; drag it anywhere and it remembers the spot."),
        ],
        "shots": [
            ("tema-sapka", "Odin the orange tabby wearing a backwards baseball cap at a light desk"),
            ("tema-oyuncu", "Ares the grey British cat with headphones at a gamer desk with a rainbow keyboard"),
            ("tema-orgu", "A white Scottish girl cat with eyelashes and twin blonde braids at a pastel desk"),
            ("tema-bere", "Odin the orange tabby wearing a winter beanie"),
        ],
        "steps_title": "How to install",
        "steps": [
            ("Download", "Get the installer (setup.exe) from the latest release page on GitHub."),
            ("Run it", "If Windows says it \"protected your PC\", click \"More info\" and then \"Run "
             "anyway\". The warning appears because the app is not code-signed yet."),
            ("Set it up", "The cat appears in the bottom-right corner. Right-click it for settings, or use "
             "the cat icon next to the clock."),
        ],
        "privacy_title": "Privacy",
        "privacy_lede": "To trust an app that watches your keyboard, you need to know what it does. "
        "All of Miyavsu's source code is public.",
        "privacy": [
            "It never records or sends which keys you press. It only uses the fact that a key on the left "
            "or right half of the keyboard was pressed.",
            "The daily counter (keys, clicks) only keeps numbers, and they stay on your computer.",
            "Its only internet connection is a once-a-day update check, which you can turn off.",
            "No account, no sign-up, no ads.",
        ],
        "faq_title": "Frequently asked questions",
        "faq": [
            ("What is Miyavsu?",
             "Miyavsu is a free desktop cat for Windows. It sits in a corner of the screen on top of "
             "other windows and copies you: it taps the keyboard with its paws when you type and "
             "reaches for the mouse when you use yours."),
            ("Is Miyavsu free?",
             "Yes. Miyavsu is free for personal and non-commercial use. There are no ads and no in-app "
             "purchases."),
            ("Which operating systems does it run on?",
             "It currently runs on Windows 10 and Windows 11. macOS and Linux versions are in the works."),
            ("Does it record what I type?",
             "No. To animate the cat it only uses the fact that a key on the left or right half of the "
             "keyboard was pressed; which key it was is never stored or sent anywhere."),
            ("Why does Windows show a security warning?",
             "The app is not code-signed yet, so Windows may show \"Windows protected your PC\" the first "
             "time you run it. Click \"More info\" and then \"Run anyway\" to continue."),
            ("Does it get in the way while I work?",
             "The cat takes up a small spot, and the empty space around it lets clicks pass through to "
             "the window underneath. It hides when a game or video goes full screen. You can drag it "
             "somewhere else, or shrink or hide it from its right-click menu."),
            ("Where are the settings?",
             "Right-click the cat, or use the cat icon in the system tray (next to the clock). The menu "
             "has the cat, boy or girl, size, desk, accessory, sound, language and starting with Windows."),
            ("Is it open source?",
             "The source code is public on GitHub under the PolyForm Noncommercial 1.0.0 license: "
             "personal and non-commercial use is allowed, and commercial use requires contacting the "
             "developer."),
            ("Who made Miyavsu?",
             f"Miyavsu was made by {AUTHOR}. It is written in Rust with Tauri."),
        ],
        "cta_title": "Put a cat on your desk",
        "cta_text": "Installing takes less than a minute. If you don't like it, one click in the tray "
        "menu closes it.",
        "source": "Source code",
        "footer_dev": "Developer",
        "footer_license": "License",
        "footer_updated": "Last updated",
        "app_description": "A free desktop cat that copies you as you type and use the mouse.",
    },
}

e = html.escape


def json_ld(data):
    """Sayfaya gömülen yapılandırılmış veri; `</script>` kaçışı yapılır."""
    text = json.dumps(data, ensure_ascii=False, indent=2).replace("</", "<\\/")
    return f'<script type="application/ld+json">\n{text}\n</script>'


def render(lang, p):
    up = "../" if p["path"] else ""  # varlıkların (css, görsel) göreli yolu
    url = BASE + p["path"]
    ids = {"tr": ("ozellikler", "kediler", "kurulum", "gizlilik", "sss"),
           "en": ("features", "cats", "install", "privacy", "faq")}[lang]

    software = {
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        "name": "Miyavsu",
        "description": p["app_description"],
        "url": url,
        "image": BASE + "og.png",
        "screenshot": BASE + "img/mesaj.png",
        "applicationCategory": "DesktopEnhancementApplication",
        "operatingSystem": "Windows 10, Windows 11",
        "softwareVersion": VERSION,
        "downloadUrl": DOWNLOAD,
        "isAccessibleForFree": True,
        "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
        "license": LICENSE_URL,
        "inLanguage": ["tr", "en"],
        "author": {"@type": "Person", "name": AUTHOR, "url": "https://github.com/halilcankaroglu"},
        "sameAs": [REPO],
        "dateModified": TODAY,
    }
    faq = {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        "mainEntity": [
            {"@type": "Question", "name": q, "acceptedAnswer": {"@type": "Answer", "text": a}}
            for q, a in p["faq"]
        ],
    }

    nav = "\n".join(f'      <a class="key small" href="{e(href)}">{e(label)}</a>' for href, label in p["nav"])
    facts = "\n".join(f"        <li>{e(fact)}</li>" for fact in p["facts"])
    features = "\n".join(
        f'      <li><img src="{up}img/{name}.png" width="320" height="240" loading="lazy" alt="{e(title)}: {e(text)}">'
        f"<div><h3>{e(title)}</h3><p>{e(text)}</p></div></li>"
        for name, title, text in p["features"]
    )
    shots = "\n".join(
        f'        <img src="{up}img/{name}.png" width="320" height="240" loading="lazy" alt="{e(alt)}">'
        for name, alt in p["shots"]
    )
    looks = "\n".join(f"        <dt>{e(term)}</dt>\n        <dd>{e(desc)}</dd>" for term, desc in p["looks"])
    steps = "\n".join(f"      <li><h3>{e(title)}</h3><p>{e(text)}</p></li>" for title, text in p["steps"])
    privacy = "\n".join(f"        <li>{e(item)}</li>" for item in p["privacy"])
    faq_html = "\n".join(
        f"      <details><summary>{e(q)}</summary><p>{e(a)}</p></details>" for q, a in p["faq"]
    )
    other_href, other_label = p["other_lang"]

    return f"""<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{e(p["title"])}</title>
<meta name="description" content="{e(p["description"])}">
<link rel="canonical" href="{url}">
<link rel="alternate" hreflang="tr" href="{BASE}">
<link rel="alternate" hreflang="en" href="{BASE}en/">
<link rel="alternate" hreflang="x-default" href="{BASE}en/">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Miyavsu">
<meta property="og:title" content="{e(p["title"])}">
<meta property="og:description" content="{e(p["description"])}">
<meta property="og:url" content="{url}">
<meta property="og:image" content="{BASE}og.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:locale" content="{p["locale"]}">
<meta name="twitter:card" content="summary_large_image">
<meta name="author" content="{e(AUTHOR)}">
<meta name="theme-color" content="#dfe9f3">
<link rel="icon" type="image/png" href="{up}favicon.png">
<link rel="preload" href="{up}fonts/baloo-2-latin-wght-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="{up}site.css">
{json_ld(software)}
{json_ld(faq)}
</head>
<body>
<header class="wrap">
  <div class="top">
    <a class="brand" href="{url}"><img src="{up}favicon.png" width="40" height="40" alt="">Miyavsu</a>
    <nav>
{nav}
      <a class="key small lang" href="{other_href}" hreflang="{"en" if lang == "tr" else "tr"}">{e(other_label)}</a>
    </nav>
  </div>
  <div class="hero">
    <div>
      <h1>{e(p["h1"])}</h1>
      <p class="lede">{e(p["lede"])}</p>
      <div class="actions">
        <a class="key primary" href="{DOWNLOAD}">{e(p["download"])}</a>
        <a href="{PORTABLE}">{e(p["portable"])}</a>
      </div>
      <ul class="facts">
{facts}
      </ul>
    </div>
    <div class="window">
      <video autoplay muted loop playsinline preload="metadata" width="720" height="540" poster="{up}poster.jpg" aria-label="{e(p["video_label"])}">
        <source src="{up}intro.mp4" type="video/mp4">
      </video>
    </div>
  </div>
</header>

<main>
<section id="{ids[0]}" class="band">
  <div class="wrap">
    <h2>{e(p["features_title"])}</h2>
    <p>{e(p["features_intro"])}</p>
    <ul class="features">
{features}
    </ul>
    <p class="also">{e(p["also"])}</p>
  </div>
</section>

<section id="{ids[1]}">
  <div class="wrap">
    <h2>{e(p["looks_title"])}</h2>
    <p>{e(p["looks_intro"])}</p>
    <div class="looks">
      <div class="shots">
{shots}
      </div>
      <dl>
{looks}
      </dl>
    </div>
  </div>
</section>

<section id="{ids[2]}" class="band">
  <div class="wrap">
    <h2>{e(p["steps_title"])}</h2>
    <ol class="steps">
{steps}
    </ol>
  </div>
</section>

<section id="{ids[3]}">
  <div class="wrap privacy">
    <div>
      <h2>{e(p["privacy_title"])}</h2>
      <p style="margin-top:12px">{e(p["privacy_lede"])}</p>
    </div>
    <ul>
{privacy}
    </ul>
  </div>
</section>

<section id="{ids[4]}" class="band">
  <div class="wrap">
    <h2>{e(p["faq_title"])}</h2>
    <div class="faq">
{faq_html}
    </div>
  </div>
</section>

<section class="cta">
  <div class="wrap">
    <h2>{e(p["cta_title"])}</h2>
    <p>{e(p["cta_text"])}</p>
    <a class="key primary" href="{DOWNLOAD}">{e(p["download"])}</a>
  </div>
</section>
</main>

<footer>
  <div class="wrap">
    <div>
      <p><strong>Miyavsu {VERSION}</strong></p>
      <p>{e(p["footer_dev"])}: {e(AUTHOR)}, <a href="mailto:{EMAIL}">{EMAIL}</a></p>
    </div>
    <div>
      <p><a href="{REPO}">{e(p["source"])} (GitHub)</a></p>
      <p>{e(p["footer_license"])}: <a href="{LICENSE_URL}">PolyForm Noncommercial 1.0.0</a></p>
      <p>{e(p["footer_updated"])}: <time datetime="{TODAY}">{TODAY}</time></p>
    </div>
  </div>
</footer>
<script>
  // Hareket azaltma tercihi açıksa video kendiliğinden oynamaz; denetimler gösterilir.
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) {{
    const video = document.querySelector("video");
    video.pause();
    video.controls = true;
  }}
</script>
</body>
</html>
"""


def sitemap():
    entries = ""
    for p in PAGES.values():
        entries += f"""  <url>
    <loc>{BASE}{p["path"]}</loc>
    <lastmod>{TODAY}</lastmod>
    <xhtml:link rel="alternate" hreflang="tr" href="{BASE}"/>
    <xhtml:link rel="alternate" hreflang="en" href="{BASE}en/"/>
    <xhtml:link rel="alternate" hreflang="x-default" href="{BASE}en/"/>
  </url>
"""
    return f"""<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
{entries}</urlset>
"""


def robots():
    return f"""User-agent: *
Allow: /

Sitemap: {BASE}sitemap.xml
"""


def llms_txt():
    """Yapay zekâ araçları için düz metin özet (llms.txt)."""
    p = PAGES["en"]
    features = "\n".join(f"- {title}: {text}" for _, title, text in p["features"])
    faq = "\n\n".join(f"### {q}\n{a}" for q, a in p["faq"])
    return f"""# Miyavsu

> {p["app_description"]} Free for Windows 10 and 11. Current version: {VERSION}.

{p["lede"]}

- Website (Turkish): {BASE}
- Website (English): {BASE}en/
- Download: {DOWNLOAD}
- Source code: {REPO}
- License: PolyForm Noncommercial 1.0.0 ({LICENSE_URL})
- Developer: {AUTHOR} ({EMAIL})
- Last updated: {TODAY}

## What it does

{features}

## Privacy

""" + "\n".join(f"- {item}" for item in p["privacy"]) + f"""

## Questions

{faq}
"""


def write(relative, content):
    path = os.path.join(DOCS, relative)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(content)
    print("yazıldı:", os.path.relpath(path, ROOT))


if __name__ == "__main__":
    for lang, page in PAGES.items():
        write(page["path"] + "index.html", render(lang, page))
    write("sitemap.xml", sitemap())
    write("robots.txt", robots())
    write("llms.txt", llms_txt())
