param([string]$JdkHome=$env:JAVA_HOME)
$ErrorActionPreference="Stop"
. "$PSScriptRoot/locales/build.ps1"
if(!$JdkHome){throw (Get-LumenBuildMessage 'Set JAVA_HOME or pass -JdkHome with the path to a JDK 25 installation.')}
Push-Location $PSScriptRoot
try{
$j="$JdkHome/bin"; New-Item -ItemType Directory -Path target/bench -Force |Out-Null
'Premain-Class: HeapLayout' |Set-Content target/bench/agent.mf -Encoding ascii
& "$j/javac.exe" -d target/bench HeapLayout.java
if($LASTEXITCODE){throw (Get-LumenBuildMessage 'javac failed')}
& "$j/jar.exe" cfm target/layout.jar target/bench/agent.mf -C target/bench .
foreach($flag in '-XX:-UseCompactObjectHeaders','-XX:+UseCompactObjectHeaders'){Write-Host $flag;1..3|ForEach-Object {& "$j/java.exe" -Xms256m -Xmx256m -XX:+UseG1GC $flag '-javaagent:target/layout.jar' -cp target/layout.jar HeapLayout;if($LASTEXITCODE){throw (Get-LumenBuildMessage 'java failed')}}}

}finally{Pop-Location}
