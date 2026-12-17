@echo off
setlocal
if "%~1"=="" (
    echo Ziehe eine lokale Video- oder Audiodatei (.mp4/.webm/.mp3/.wav) auf diese BAT-Datei,
    echo um sie automatisch als Patrick-Kapustochka-Sound zu importieren!
    pause
    exit /b 1
)
where ffmpeg >nul 2>nul
if errorlevel 1 (
    echo [FEHLER] ffmpeg wurde nicht gefunden. Bitte ffmpeg installieren oder ueber winget nachruesten.
    pause
    exit /b 1
)
if not exist "%~dp0sounds" mkdir "%~dp0sounds"
ffmpeg -y -i "%~1" -ar 22050 -ac 1 -c:a pcm_s16le "%~dp0sounds\patrick.wav"
if errorlevel 1 (
    echo [FEHLER] Konvertierung fehlgeschlagen.
    pause
    exit /b 1
)
echo.
echo [OK] Gespeichert als: %~dp0sounds\patrick.wav
echo Starte jetzt tierheim-bevy.exe – im HUD steht "Sound: Custom WAV (M)"!
pause
