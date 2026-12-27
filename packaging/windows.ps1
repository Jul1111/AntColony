# Builds dist/AntColony-windows.zip, which holds AntColony.exe.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

cargo build --release --locked -p forage_viz --features desktop
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$folder = "dist/AntColony"
Remove-Item -Recurse -Force $folder, "dist/AntColony-windows.zip" -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $folder | Out-Null
Copy-Item "target/release/forage_viz.exe" "$folder/AntColony.exe"
Copy-Item "LICENSE" "$folder/LICENSE.txt"
Copy-Item "assets/fonts/OFL.txt" "$folder/OFL.txt"
Compress-Archive -Path $folder -DestinationPath "dist/AntColony-windows.zip"
Write-Output "dist/AntColony-windows.zip"
