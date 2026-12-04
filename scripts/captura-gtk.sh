#!/bin/bash
# Variante con renderizado por software: en Xvfb no hay dispositivo Vulkan ni EGL, asi que GTK
# no consigue crear la superficie y la ventana nunca se mapea (0 children en la raiz de X).
# Con GSK_RENDERER=cairo y LIBGL_ALWAYS_SOFTWARE se dibuja en CPU y la ventana aparece.
set -u
cd ~/ultra-creative-suite-rs || exit 1

pkill -f 'Xvfb :99' 2>/dev/null
pkill -f ultra-ai-settings 2>/dev/null
sleep 1
rm -f /tmp/shot.png /tmp/app.log /tmp/informe.txt

setsid Xvfb :99 -screen 0 1400x900x24 </dev/null >/tmp/xvfb.log 2>&1 &
sleep 3
setsid env DISPLAY=:99 GDK_BACKEND=x11 GSK_RENDERER=cairo LIBGL_ALWAYS_SOFTWARE=1 \
  ./target/debug/ultra-ai-settings </dev/null >/tmp/app.log 2>&1 &
sleep 15

{
  echo "VIVOS=$(pgrep -fc ultra-ai-settings 2>/dev/null || echo 0)"
  echo "--- ventanas ---"
  DISPLAY=:99 xwininfo -root -children 2>&1 | head -14
  echo "--- log ---"
  tail -8 /tmp/app.log 2>/dev/null
} > /tmp/informe.txt

DISPLAY=:99 scrot -o /tmp/shot.png 2>>/tmp/informe.txt
echo "SHOT=$(stat -c %s /tmp/shot.png 2>/dev/null || echo 0)" >> /tmp/informe.txt
pkill -f ultra-ai-settings 2>/dev/null
pkill -f 'Xvfb :99' 2>/dev/null
exit 0
