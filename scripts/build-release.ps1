$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$CargoToml = Get-Content (Join-Path $Root "Cargo.toml") -Raw
if ($CargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
    $Version = $Matches[1]
} else {
    throw "Could not parse version from Cargo.toml"
}

$DistDir = Join-Path $Root "dist"
$PortableDir = Join-Path $DistDir "MqTorrent-$Version-win64-portable"
$ZipPath = Join-Path $DistDir "MqTorrent-$Version-win64-portable.zip"
$SetupExe = Join-Path $DistDir "MqTorrent-$Version-Setup.exe"

# Ensure cargo and MinGW windres/gcc are in PATH
$mingwDir = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs*" -Directory -ErrorAction SilentlyContinue | Select-Object -First 1
if ($mingwDir) {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$($mingwDir.FullName)\mingw64\bin;$env:PATH"
} else {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
}

Write-Host "[1/6] Stopping running MqTorrent instances..."
Get-Process -Name "MqTorrent" -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 300

Write-Host "[2/6] Running unit tests and Clippy..."
Push-Location $Root
try {
    cargo test
    if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }
    cargo clippy --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed" }
} finally {
    Pop-Location
}

Write-Host "[3/6] Building optimized release binary (v$Version)..."
Push-Location $Root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
} finally {
    Pop-Location
}

$ExeSrc = Join-Path $Root "target\release\MqTorrent.exe"
$DllSrc = Join-Path $Root "target\release\WebView2Loader.dll"
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE ".cargo" }
$foundDll = Get-ChildItem (Join-Path $Root "target\release\build") -Recurse -Filter "WebView2Loader.dll" -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match "\\webview2-com-sys-" -and $_.FullName -match "\\out\\x64\\" } |
    Sort-Object LastWriteTimeUtc -Descending |
    Select-Object -First 1
if (-not $foundDll) {
    $foundDll = Get-ChildItem (Join-Path $cargoHome "registry\src") -Recurse -Filter "WebView2Loader.dll" -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -match "\\x64\\" } |
        Sort-Object LastWriteTimeUtc -Descending |
        Select-Object -First 1
}
if ($foundDll) {
    $needCopy = $true
    if (Test-Path $DllSrc) {
        $srcHash = (Get-FileHash $foundDll.FullName -Algorithm SHA256).Hash
        $dstHash = (Get-FileHash $DllSrc -Algorithm SHA256).Hash
        if ($srcHash -eq $dstHash) { $needCopy = $false }
    }
    if ($needCopy) {
        Copy-Item $foundDll.FullName $DllSrc -Force
    }
} elseif (-not (Test-Path $DllSrc)) {
    throw "WebView2Loader.dll not found"
}

Write-Host "[4/6] Assembling portable package with docs and licenses..."
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
if (Test-Path $PortableDir) { Remove-Item $PortableDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $PortableDir | Out-Null

Copy-Item $ExeSrc $PortableDir -Force
Copy-Item $DllSrc $PortableDir -Force
foreach ($doc in @("README.md", "CHANGELOG.md", "LICENSE", "THIRD-PARTY-LICENSES.txt")) {
    $srcDoc = Join-Path $Root $doc
    if (Test-Path $srcDoc) {
        Copy-Item $srcDoc $PortableDir -Force
    }
}

$guide = @"
MqTorrent $Version (Windows x64 Portable)
=========================================

БЫСТРЫЙ СТАРТ
-------------
1. Распакуйте все файлы архива в отдельную папку.
   (WebView2Loader.dll обязательно должен лежать рядом с MqTorrent.exe.)
2. Запустите MqTorrent.exe.
3. При необходимости привяжите .torrent и magnet: в меню «Настройки -> Система».

ДОБАВЛЕНИЕ ТОРРЕНТОВ
--------------------
- Ctrl+O  — выбрать .torrent-файл (или перетащить файл в окно)
- Ctrl+M  — вставить Magnet-ссылку, HTTP/HTTPS URL или Info-Hash
- Ctrl+V  — быстро добавить ссылку из буфера обмена

СОЗДАНИЕ И РАЗДАЧА
------------------
- Меню «Файл -> Создать .torrent...»
- При включении «Частный торрент» публичные трекеры очищаются автоматически —
  укажите announce-URL вашего приватного трекера.
- Для стабильной раздачи проверьте индикатор рядом с «Порт:» внизу окна и
  вкладку «Журнал». В «Настройки -> Подключение» можно нажать «Случайный» для
  выбора свободного порта, а в контекстном меню — «Обновить трекеры / пиров».

УТЕРЯННЫЕ ФАЙЛЫ И СТАБИЛЬНОСТЬ
------------------------------
- Если файлы завершённого торрента удалены с диска, клиент покажет статус
  «Файл утерян» и не станет скачивать их заново автоматически (для повторной
  загрузки выберите «Скачать заново» в контекстном меню).
- При сбое или завершении процесса WebView2 интерфейс восстановится
  автоматически без остановки загрузок и раздач.

ПОТОКОВОЕ ВОСПРОИЗВЕДЕНИЕ
-------------------------
- MP4 / WebM / MP3 / OGG воспроизводятся прямо во встроенном плеере.
- Для AVI / MKV / AC3 нажмите «Ссылка для VLC» и откройте URL в VLC или MPV.

ГОРЯЧИЕ КЛАВИШИ
---------------
  Ctrl+O           Добавить .torrent-файл
  Ctrl+M           Добавить Magnet / URL / Info-Hash
  Ctrl+V           Добавить ссылку из буфера обмена
  Ctrl+F           Поиск / фильтр торрентов
  Ctrl+A           Выделить все торренты
  Ctrl+,           Настройки
  Ctrl+Q           Полный выход из приложения
  Ctrl+= / - / 0   Масштаб интерфейса (75%-150%)
  Space            Пауза / возобновить выбранные торренты
  Вверх / Вниз     Навигация по списку
  Delete           Удалить выбранные торренты

ГДЕ ХРАНЯТСЯ ДАННЫЕ
-------------------
  %LOCALAPPDATA%\MqTorrent\MqTorrent\data

ДОКУМЕНТАЦИЯ И ЛИЦЕНЗИИ
-----------------------
  README.md                 — полная документация (RU / EN)
  CHANGELOG.md              — история изменений
  LICENSE                   — лицензия MIT
  THIRD-PARTY-LICENSES.txt  — лицензии сторонних библиотек и шрифтов
"@
[System.IO.File]::WriteAllText((Join-Path $PortableDir "ИНСТРУКЦИЯ.txt"), $guide, (New-Object System.Text.UTF8Encoding($true)))

if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }
Compress-Archive -Path "$PortableDir\*" -DestinationPath $ZipPath -CompressionLevel Optimal

Write-Host "[5/6] Building Windows Installer via Inno Setup..."
if (Test-Path $SetupExe) { Remove-Item $SetupExe -Force }
$iscc = @(
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles}\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1

$builtSetup = $false
if ($iscc) {
    & $iscc "/DMyAppVersion=$Version" (Join-Path $Root "installer\MqTorrent.iss")
    if ($LASTEXITCODE -ne 0) { throw "ISCC failed" }
    $builtSetup = $true
} else {
    Write-Warning "Inno Setup 6 (ISCC.exe) not found; skipping Setup.exe"
}

Write-Host "[6/6] Copying release notes & writing SHA256SUMS.txt..."
Copy-Item (Join-Path $Root "README.md") (Join-Path $DistDir "README.md") -Force
Copy-Item (Join-Path $Root "CHANGELOG.md") (Join-Path $DistDir "CHANGELOG.md") -Force
Copy-Item (Join-Path $Root "LICENSE") (Join-Path $DistDir "LICENSE") -Force
Copy-Item (Join-Path $Root "THIRD-PARTY-LICENSES.txt") (Join-Path $DistDir "THIRD-PARTY-LICENSES.txt") -Force

$artifacts = @($ZipPath)
if ($builtSetup -and (Test-Path $SetupExe)) { $artifacts += $SetupExe }
$lines = foreach ($f in $artifacts) {
    $h = (Get-FileHash -Path $f -Algorithm SHA256).Hash.ToLower()
    "$h  $(Split-Path -Leaf $f)"
}
[System.IO.File]::WriteAllLines((Join-Path $DistDir "SHA256SUMS.txt"), $lines, (New-Object System.Text.UTF8Encoding($false)))

Write-Host "`nRelease v$Version artifacts ready in ${DistDir}:"
Get-ChildItem $DistDir | Select-Object Name, Length | Format-Table -AutoSize
