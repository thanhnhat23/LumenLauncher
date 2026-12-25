$ErrorActionPreference='Stop'
. "$PSScriptRoot/../locales/build.ps1"
Set-Location "$PSScriptRoot/.."
$env:Path="C:/msys64/ucrt64/bin;"+$env:Path
$pr="$env:APPDATA/PrismLauncher"
$bin="$pr/java/java-runtime-epsilon/bin"
$mixin=(Get-ChildItem "$pr/libraries/net/fabricmc/sponge-mixin" -Filter '*.jar' -Recurse | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
New-Item -ItemType Directory -Path dist,target/meter -Force | Out-Null
rustc --edition 2024 --test client/frames.rs -o target/frame_tests.exe
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'Rust compile failed')}
& ./target/frame_tests.exe
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'Percentile test failed')}
rustc --edition 2024 --crate-type cdylib -C opt-level=3 -C strip=symbols -C panic=abort client/frames.rs -o target/lumen_frames.dll
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'Native build failed')}
& "$bin/javac.exe" -proc:none -cp $mixin -d target/meter client/FrameMixin.java client/FrameMeter.java
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'Java build failed')}
& "$bin/jar.exe" cf dist/LumenFrames-26.2.jar -C target/meter dev -C target lumen_frames.dll -C client fabric.mod.json -C client lumen.mixins.json
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'JAR build failed')}
& "$bin/java.exe" --enable-native-access=ALL-UNNAMED -cp dist/LumenFrames-26.2.jar dev.lumen.FrameMeter
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'JNI test failed')}

