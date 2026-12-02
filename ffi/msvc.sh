#!/usr/bin/env bash
# Run a Windows FFI command with the installed x64 MSVC tools and SDK.
set -euo pipefail

# PowerShell expands these variables in the child.
# shellcheck disable=SC2016
settings=$(pwsh -NoProfile -NonInteractive -Command '
    $ErrorActionPreference = "Stop"
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    $vs = & $vswhere -latest -products "*" -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($LASTEXITCODE -ne 0 -or !$vs) {
        throw "Install Visual Studio or Build Tools with the MSVC x64/x86 tools and a Windows SDK."
    }
    & "$vs\Common7\Tools\Launch-VsDevShell.ps1" -Arch amd64 -HostArch amd64 -SkipAutomaticLocation | Out-Null
    if (!$env:WindowsSdkDir -or !$env:INCLUDE -or !$env:LIB -or !$env:LIBPATH) {
        throw "The MSVC developer shell at $vs did not initialize the Windows SDK."
    }
    [Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
    [Console]::Write((@($env:PATH, $env:INCLUDE, $env:LIB, $env:LIBPATH) -join "`n"))
')
mapfile -t msvc_env <<<"$settings"

# Leave VCINSTALLDIR to rustc's toolchain discovery.
msvc_path=$(cygpath -up "${msvc_env[0]}")
export PATH="$msvc_path" INCLUDE="${msvc_env[1]}" LIB="${msvc_env[2]}" LIBPATH="${msvc_env[3]}"
exec "$@"
