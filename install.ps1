$ErrorActionPreference = "Stop"
$Repo = "Vicky404-git/sosei"
$InstallDir = "$env:USERPROFILE\.sosei\bin"
$Asset = "sosei-windows-x86_64.exe"

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$Dest = "$InstallDir\sosei.exe"

Write-Host "Installing Sosei into $Dest..."
Invoke-WebRequest -Uri "https://github.com/$Repo/releases/latest/download/$Asset" -OutFile $Dest

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
    $env:Path += ";$InstallDir"
}

& $Dest init
Write-Host "Installed Sosei! Restart your terminal if 'sosei' is not recognized."
