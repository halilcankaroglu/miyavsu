#!/bin/bash
# Tanıtım videosunu kaydeder: docs/intro.mp4 ve docs/intro.gif üretir.
# Gerekenler (Linux): xvfb-run, google-chrome, ffmpeg, python3.
# Kullanım: tools/intro/record.sh
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
FLAGS="$(mktemp -d)"
RAW="$FLAGS/raw.mp4"

python3 "$HERE/serve.py" "$FLAGS" &
SERVER=$!
trap 'kill $SERVER 2>/dev/null' EXIT
sleep 1

cat > "$FLAGS/inner.sh" <<INNER
google-chrome --no-sandbox --no-first-run --no-proxy-server --test-type --disable-infobars --disable-features=Translate --user-data-dir="$FLAGS/chrome" \
  --window-position=0,0 --window-size=720,540 --app="http://127.0.0.1:8799/tools/intro/intro.html" >/dev/null 2>&1 &
CHROME=\$!
sleep 5   # sayfa yüklensin, başlık kartı görünsün
ffmpeg -loglevel error -y -f x11grab -draw_mouse 0 -framerate 30 -video_size 720x540 -i "\$DISPLAY" \
  -c:v libx264 -preset veryfast -crf 16 -pix_fmt yuv420p "$RAW" &
FFMPEG=\$!
sleep 1.5
touch "$FLAGS/recording"   # yönetmene "başla" işareti
while [ ! -e "$FLAGS/done" ]; do sleep 0.5; done
sleep 0.5
kill -INT \$FFMPEG; wait \$FFMPEG 2>/dev/null
kill \$CHROME
INNER
xvfb-run -a -s "-screen 0 720x540x24" bash "$FLAGS/inner.sh"

mkdir -p "$ROOT/docs"
# Baştaki bekleme (başlık kartı zaten sabit) kısaltılır.
ffmpeg -loglevel error -y -ss 0.6 -i "$RAW" -c:v libx264 -preset slow -crf 20 -pix_fmt yuv420p \
  -movflags +faststart "$ROOT/docs/intro.tmp.mp4"
mv "$ROOT/docs/intro.tmp.mp4" "$ROOT/docs/intro.mp4"
# README'de görünen GIF: daha küçük boyut ve kare hızı, özel renk paletiyle.
ffmpeg -loglevel error -y -i "$ROOT/docs/intro.mp4" \
  -vf "fps=10,scale=560:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=160:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" \
  "$ROOT/docs/intro.tmp.gif"
mv "$ROOT/docs/intro.tmp.gif" "$ROOT/docs/intro.gif"
ls -la "$ROOT/docs/intro.mp4" "$ROOT/docs/intro.gif"
rm -rf "$FLAGS"
