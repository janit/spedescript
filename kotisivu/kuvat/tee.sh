#!/bin/sh
set -eu
cd "$(dirname "$0")"
CHROME="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
for kuva in jako jako-peli; do
  "$CHROME" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 \
    --window-size=1200,630 --screenshot="../julkinen/$kuva.png" "file://$PWD/$kuva.html" 2>/dev/null
done
ls -l ../julkinen/jako.png ../julkinen/jako-peli.png
