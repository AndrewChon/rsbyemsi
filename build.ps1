$ErrorActionPreference = 'Stop'

$params = @{
    FilePath     = 'cargo.exe'
    ArgumentList = @(
        'build'
        '--profile=release-opt'
    )
    NoNewWindow  = $true
    PassThru     = $true
    Wait         = $true
}

$Process = Start-Process @params
if ($Process.ExitCode -ne 0)
{
    Write-Host "Build failed (return code: $($Process.ExitCode))." -ForegroundColor Red
    exit 1
}

$null = New-Item -Path "$PSScriptRoot\publish" -ItemType Directory -Force
Copy-Item -Path "$PSScriptRoot\target\release-opt\rsbyemsi.exe" -Destination "$PSScriptRoot\publish\rsbyemsi.exe" -Force
Copy-Item -Path "$PSScriptRoot\README.md" -Destination "$PSScriptRoot\publish\README.md" -Force
