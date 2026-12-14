# Собирает Rust-ядро и кладёт рядом готовый Python-модуль.
#
# Особый случай: если в пути к профилю пользователя есть не-ASCII символы
# (например, C:\Users\Пользователь), binutils из MinGW не умеет открывать
# такие пути, и линковка падает. Тогда скрипт один раз готовит ASCII-«тень»
# тулчейна (по умолчанию в C:\Users\Public\vg): копию rustc/cargo и junction
# на cargo-кэш и MinGW, после чего собирает через неё.
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

function Test-Ascii([string]$value) {
    return ($value -notmatch '[^\x00-\x7F]')
}

$isWindowsHost = $env:OS -eq "Windows_NT"
$asciiRoot = if ($env:VISGUI_ASCII_ROOT) { $env:VISGUI_ASCII_ROOT } else { "C:\Users\Public\vg" }
$cargo = "cargo"
$mingw = $null

if ($isWindowsHost) {
    # Ищем MinGW: явная настройка, локальный тулчейн, затем ASCII-тень.
    $mingwReal = $null
    if ($env:VISGUI_MINGW -and (Test-Path (Join-Path $env:VISGUI_MINGW "gcc.exe"))) {
        $mingw = $env:VISGUI_MINGW
        $mingwReal = Split-Path (Split-Path $mingw -Parent) -Parent
    } elseif (Test-Path (Join-Path $env:LOCALAPPDATA "visgui-toolchain\mingw64\bin\gcc.exe")) {
        $mingw = Join-Path $env:LOCALAPPDATA "visgui-toolchain\mingw64\bin"
        $mingwReal = Split-Path (Split-Path $mingw -Parent) -Parent
    }

    # Кириллица в пути ломает MinGW ld — берём ASCII-копию toolchain.
    if (-not (Test-Ascii $env:USERPROFILE)) {
        $shadowMingw = Join-Path $asciiRoot "mingw"
        $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE ".cargo" }
        $shadowCargoHome = Join-Path $asciiRoot "cargo"

        # cargo-кэш и MinGW подключаем junction'ами — это мгновенно.
        if (-not (Test-Path $shadowCargoHome)) {
            New-Item -ItemType Directory -Force -Path $asciiRoot | Out-Null
            New-Item -ItemType Junction -Path $shadowCargoHome -Target $cargoHome | Out-Null
        }
        if ($mingwReal -and -not (Test-Path (Join-Path $shadowMingw "bin\gcc.exe"))) {
            New-Item -ItemType Junction -Path $shadowMingw -Target $mingwReal | Out-Null
        }

        # Сам rustc/cargo копируем: они резолвят свой sysroot в реальный путь.
        $sysroot = (& rustc --print sysroot).Trim()
        $toolchainName = Split-Path $sysroot -Leaf
        $shadowToolchain = Join-Path $asciiRoot "toolchains\$toolchainName"
        $shadowCargo = Join-Path $shadowToolchain "bin\cargo.exe"
        if (-not (Test-Path $shadowCargo)) {
            Write-Host "==> Готовлю ASCII-копию Rust-тулчейна в $asciiRoot (один раз, ~1 ГБ)..." -ForegroundColor Cyan
            robocopy $sysroot $shadowToolchain /E /NFL /NDL /NJH /NJS /NP /MT:16 | Out-Null
            if ($LASTEXITCODE -ge 8) { throw "не удалось скопировать Rust-тулчейн" }
        }

        $cargo = $shadowCargo
        $env:RUSTC = Join-Path $shadowToolchain "bin\rustc.exe"
        $env:CARGO_HOME = $shadowCargoHome
        if (Test-Path (Join-Path $shadowMingw "bin\gcc.exe")) {
            $mingw = Join-Path $shadowMingw "bin"
        } elseif (-not $mingw -and (Test-Path (Join-Path $asciiRoot "mingw\bin\gcc.exe"))) {
            $mingw = Join-Path $asciiRoot "mingw\bin"
        }
    }
}

if ($mingw) { $env:PATH = "$mingw;$env:PATH" }

Write-Host "==> $cargo build --release" -ForegroundColor Cyan
& $cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

if ($isWindowsHost) {
    $source = "target\release\visgui.dll"
    $extension = "pyd"
    # MinGW-сборка нуждается в своих runtime-DLL рядом с модулем.
    foreach ($dll in @("libgcc_s_seh-1.dll", "libstdc++-6.dll", "libwinpthread-1.dll")) {
        if ($mingw) {
            $candidate = Join-Path $mingw $dll
            if (Test-Path $candidate) { Copy-Item -Force $candidate $PSScriptRoot }
        }
    }
    # GNU-сборка wry грузит WebView2Loader.dll динамически.
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE ".cargo" }
    $registry = Join-Path $cargoHome "registry\src"
    if (Test-Path $registry) {
        $loader = Get-ChildItem $registry -Recurse -Filter "WebView2Loader.dll" -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -like "*webview2-com-sys*" -and $_.FullName -like "*\x64\*" } |
            Select-Object -First 1
        if ($loader) { Copy-Item -Force $loader.FullName $PSScriptRoot }
    }
} elseif ($IsMacOS) {
    $source = "target\release\libvisgui.dylib"
    $extension = "so"
} else {
    $source = "target\release\libvisgui.so"
    $extension = "so"
}

$target = Join-Path $PSScriptRoot "visgui.$extension"
Copy-Item -Force $source $target

Write-Host "==> $target готов" -ForegroundColor Green
Write-Host "    python examples\demo.py"
