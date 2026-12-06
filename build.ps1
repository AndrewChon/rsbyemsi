#Requires -Version 7.4

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$ArtifactWorkspacePath = "$PSScriptRoot\target\release-opt\publish"

Write-Host 'Building rsbyemsi.'

cargo build --profile=release-opt

Write-Host 'Building release artifact.'

$null = New-Item -Path $ArtifactWorkspacePath -ItemType Directory -Force
Copy-Item -Path "$PSScriptRoot\target\release-opt\rsbyemsi.exe" -Destination "$ArtifactWorkspacePath\rsbyemsi.exe" -Force
Copy-Item -Path "$PSScriptRoot\README.md" -Destination "$ArtifactWorkspacePath\README.md" -Force
Copy-Item -Path "$PSScriptRoot\LICENSE" -Destination "$ArtifactWorkspacePath\LICENSE" -Force
Compress-Archive -Path "$ArtifactWorkspacePath\*" -DestinationPath "$ArtifactWorkspacePath\rsbyemsi.zip" -CompressionLevel Optimal -Force
