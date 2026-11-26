# Miyavsu

Masaüstünde en üstte duran, sen klavye kullanınca klavyeye, mouse kullanınca mouse'a uzanan kedi.

![Behlül, Odin ve Ares](docs/kediler.png)

## İndir

Son sürümü [Releases](https://github.com/halilcankaroglu/miyavsu/releases/latest) sayfasından indir.

**Windows**

- `Miyavsu_x.y.z_x64-setup.exe`: kurulum dosyası (önerilen)
- `Miyavsu-portable.exe`: kurulum gerektirmeyen tek dosya

Uygulama henüz imzalı olmadığı için ilk açılışta "Windows kişisel bilgisayarınızı korudu" uyarısı çıkabilir. "Ek bilgi" bağlantısına, ardından "Yine de çalıştır" düğmesine tıkla.

macOS ve Linux sürümleri yolda.

## Kullanım

Kedi tıklamaları alttaki uygulamaya geçirir, yani işine engel olmaz. Bütün ayarlar sistem tepsisindeki kedi simgesinin menüsünde:

- **Kedi:** Behlül (Beyaz Scottish), Odin (Sarı Tekir) ya da Ares (Gri British)
- **Boyut:** küçük, orta, büyük
- **Masa:** ahşap, açık, oyuncu (renkli klavye), pastel
- **Aksesuar:** papyon, gözlük, kulaklık; ayrıca mevsimlik sürprizler (yılbaşında bere, yazın güneş gözlüğü)
- **Kediyi taşı:** işaretliyken kediyi sürükleyerek istediğin yere koy; konumu hatırlar
- **Kediyi gizle:** geçici olarak gizler
- **Ayarlar:** tam ekranda gizle, mola hatırlatması, ses, güncelleme denetimi, Windows başlangıcında aç
- En üstteki satır günün sayacını gösterir: kaç tuş, kaç tık, mouse ile kaç metre

Menü, sistem dili Türkçe ise Türkçe, değilse İngilizce görünür.

## Neler yapıyor

- Tuşa basınca ilgili patisiyle klavyeye vurur; mouse kullanınca sağ patisi mouse'a geçer.
- Hızlı yazarsan kulakları geriye yatar, ter döker; uzun süre aralıksız yazarsan yorulur ve esner.
- İmleci kafasının üstünde yavaşça gezdirirsen mırlar, kalpler çıkar. Hızlıca gezdirirsen patileriyle yakalamaya çalışır.
- Boşta kalınca patisini yalar, esner, kuyruğuna pati atar; uzun süre boşta kalınca kafasını klavyeye koyup uyur, uyanınca gerinir.
- Gece 23:00-06:00 arasında uykuludur.
- 50 dakika aralıksız çalışırsan "Mola zamanı!" diye ekranı tıklatır.
- Mouse kullanırken ara sıra "cebinden" gerçek bir fare çıkarıp mouse yerine onu kullanır.
- Başka bir uygulama tam ekrana geçince gizlenir (şimdilik yalnızca Windows'ta).

## Gizlilik

Miyavsu hangi tuşa bastığını kaydetmez. Kediyi hareket ettirmek için yalnızca "klavyenin sol/sağ yarısında bir tuşa basıldı" ve "imleç şurada" bilgisini kullanır. Günlük sayaç yalnızca sayı tutar ve bilgisayarında kalır.

İnternete tek bağlantı güncelleme denetimidir: günde bir kez GitHub'a "son sürüm hangisi" diye sorar ve hiçbir kişisel veri göndermez. Ayarlar menüsünden kapatılabilir.

## Kaynaktan derleme

Gerekenler: [Rust](https://rustup.rs) ve Tauri'nin sistem gereksinimleri.

- **Windows:** WebView2 (Windows 10/11'de hazır gelir) ve MSVC Build Tools
- **macOS:** Xcode Command Line Tools
- **Linux (Debian/Ubuntu):** `sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libx11-dev`

```
cd src-tauri
cargo run
```

Kurulum paketi üretmek için depo kökünde: `npx @tauri-apps/cli@2 build`

Platform notları:

- **macOS:** Sistem Ayarları > Gizlilik ve Güvenlik > Erişilebilirlik izni gerekir.
- **Linux:** Girdi takibi X11 üzerinden çalışır; Wayland oturumunda yalnızca XWayland uygulamalarındaki girdiler görülür.

### Yapı

- `src-tauri/src/main.rs`: pencere ve tepsi menüsü
- `src-tauri/src/input.rs`: global klavye/mouse takibi, tam ekran denetimi
- `src-tauri/src/settings.rs`, `stats.rs`, `i18n.rs`: ayarlar, günlük sayaç, menü metinleri (Türkçe/İngilizce)
- `ui/`: kedinin çizimi (SVG) ve animasyonu. Süreler ve eşikler `ui/cat.js` başındaki sabitlerdedir. `ui/index.html` tarayıcıda doğrudan açılırsa önizleme modunda çalışır (`?skin=tabby`, `?desk=gamer`, `?acc=glasses`, `?act=yawn`, `?gag` gibi; tam liste `cat.js` sonunda).

### Yeni sürüm yayınlama

1. `src-tauri/Cargo.toml` ve `src-tauri/tauri.conf.json` içindeki sürüm numarasını artır.
2. Etiketi gönder: `git tag v0.2.0 && git push origin v0.2.0`
3. GitHub Actions derlemeyi bitirince Releases sayfasındaki taslağı yayınla.

## Geliştirici

Halil Çankaroğlu · [halilcnk@gmail.com](mailto:halilcnk@gmail.com)

## Lisans

[PolyForm Noncommercial 1.0.0](LICENSE): kişisel ve ticari olmayan kullanım serbesttir. Ticari kullanım için geliştiriciyle iletişime geçin.
