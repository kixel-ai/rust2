# Print the compiler path and environment for an x64 MSVC compile.
$ErrorActionPreference = 'Stop'
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if ($LASTEXITCODE -ne 0 -or !$vs) {
    throw 'Install Visual Studio or Build Tools with the MSVC x64/x86 tools and a Windows SDK.'
}
& "$vs\Common7\Tools\Launch-VsDevShell.ps1" -Arch amd64 -HostArch amd64 -SkipAutomaticLocation 6>$null | Out-Null
if (!$env:WindowsSdkDir -or !$env:INCLUDE -or !$env:LIB -or !$env:LIBPATH) {
    throw "The MSVC developer shell at $vs did not initialize the Windows SDK."
}
$cl = (Get-Command cl.exe -CommandType Application).Source
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
[Console]::Write((@($cl, $env:PATH, $env:INCLUDE, $env:LIB, $env:LIBPATH) -join "`n"))
