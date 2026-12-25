param([switch]$WithMeter)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/locales/build.ps1"
Set-Location $PSScriptRoot
$env:Path="C:/msys64/ucrt64/bin;"+$env:Path
if(!(Test-Path node_modules/.bin/vite.cmd)){
 npm.cmd ci
 if($LASTEXITCODE){throw (Get-LumenBuildMessage 'npm ci failed')}
}
node make-icon.mjs
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'Icon build failed')}
npm.cmd run build
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'Frontend build failed')}
npm.cmd test
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'UI smoke test failed')}
cargo test --release --locked -j 4
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'Rust tests failed')}
cargo build --release --locked -j 4
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'Build failed')}
New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item -LiteralPath target/release/lumen_launcher.exe -Destination dist/Lumen.exe -Force
if($WithMeter){ & ./client/build.ps1
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'Client build failed')} }


Copy-Item README.md,README.vi.md,README.ja.md,README.ko.md,shadcn-LICENSE.txt -Destination dist -Force
Copy-Item node_modules/@fontsource/be-vietnam-pro/LICENSE dist/BeVietnamPro-LICENSE.txt -Force
Copy-Item target/release/WebView2Loader.dll dist/ -Force


