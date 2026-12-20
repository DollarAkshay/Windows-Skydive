$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --locked --release -p windows-skydive-gui --features portable
    if ($LASTEXITCODE) { throw 'Portable build failed.' }

    New-Item -ItemType Directory -Force dist | Out-Null
    Copy-Item -LiteralPath target/release/windows-skydive-gui.exe -Destination dist/Windows-Skydive.exe -Force
    $hash = (Get-FileHash -LiteralPath dist/Windows-Skydive.exe -Algorithm SHA256).Hash
    "$hash  Windows-Skydive.exe" | Set-Content -LiteralPath dist/SHA256SUMS.txt -Encoding ascii
}
finally {
    Pop-Location
}
