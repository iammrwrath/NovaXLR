$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$Exe = Join-Path $Root "target\release\novaxlr-uac2-bridge.exe"

if (-not (Test-Path $Exe)) {
    Write-Host "Building standalone novaxlr-uac2-bridge.exe (release)..." -ForegroundColor Cyan
    cargo build --release --manifest-path (Join-Path $Root "Cargo.toml")
}

while ($true) {
    Write-Host ""
    Write-Host "==========================================" -ForegroundColor Cyan
    Write-Host "   NovaXLR UAC2 Bridge - Easy Test Menu   " -ForegroundColor Cyan
    Write-Host "==========================================" -ForegroundColor Cyan
    Write-Host "  1) Windows Driver & USB Health Check"
    Write-Host "  2) Inspect GoXLR USB & Audio Endpoints"
    Write-Host "  3) Show GoXLR UAC2 Channel Map"
    Write-Host "  4) Dry-Run Playback Router (Safe)"
    Write-Host "  5) Dry-Run Capture Splitter (Safe)"
    Write-Host "  6) Start Live Playback Router (Ctrl+C to stop)"
    Write-Host "  7) Exit"
    Write-Host ""

    $choice = Read-Host "Select an option (1-7)"
    Write-Host ""

    switch ($choice) {
        "1" { & $Exe health }
        "2" { & $Exe inspect }
        "3" { & $Exe map }
        "4" { & $Exe route --output "GoXLR" --map "game=System" --dry-run }
        "5" { & $Exe route-capture --input "GoXLR" --map "chat-mic=Chat" --dry-run }
        "6" {
            $outDev = Read-Host "Target GoXLR output substring [default: GoXLR]"
            if ([string]::IsNullOrWhiteSpace($outDev)) { $outDev = "GoXLR" }
            $pair = Read-Host "GoXLR fader pair (system/game/chat/music/sample) [default: game]"
            if ([string]::IsNullOrWhiteSpace($pair)) { $pair = "game" }
            $inDev = Read-Host "Source input device substring (e.g. CABLE Output)"
            if (-not [string]::IsNullOrWhiteSpace($inDev)) {
                & $Exe route --output $outDev --map "$pair=$inDev"
            } else {
                Write-Host "Cancelled: no source input device provided." -ForegroundColor Yellow
            }
        }
        "7" { break }
        default { Write-Host "Invalid choice, please enter 1-7." -ForegroundColor Yellow }
    }
}
