@echo off
rem Arranca el servicio central desde el Explorador.
rem
rem POR QUE EXISTE: la integridad de un proceso se hereda del que lo lanza. Esta carcasa,
rem abierta con doble clic desde el Explorador, nace a integridad MEDIA, que es la que hace
rem falta para poner el icono en la bandeja: UIPI no deja que un proceso de integridad baja
rem alcance el area de notificacion, que es del Explorador.
rem
rem Si lo lanzas desde una consola restringida, el servicio arrancara pero sin icono, y
rem ultra-ai-daemon.exe --bandeja-diagnostico dira exactamente por que.
setlocal
cd /d "%~dp0"
echo Arrancando el servicio central de IA...
echo (cierra esta ventana o pulsa Ctrl+C para pararlo)
echo.
"%~dp0target\debug\ultra-ai-daemon.exe" %*
echo.
echo El servicio ha terminado. Pulsa una tecla para cerrar.
pause >nul
