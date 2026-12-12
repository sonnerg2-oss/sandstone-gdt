param(
    [Parameter(Mandatory=$true)]
    [string]$RepoUrl
)

$ErrorActionPreference = "Stop"

Write-Host "[1/4] Yerel Rust kontrolu..."
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    cargo fmt --all
    cargo test --workspace
    cargo run --bin gdt-validator
} else {
    Write-Host "      (Yerel Rust yok - derleme GitHub Actions uzerinde otomatik yapilacak.)"
}

Write-Host "[2/4] Git deposu hazirlaniyor..."
if (-not (Test-Path ".git")) {
    git init
}
git add .
$staged = git diff --staged --name-only
if ($staged) {
    git commit -m "feat: launch Sandstone Top-100 Rust/WASM live terminal"
}
git branch -M main

Write-Host "[3/4] Uzak repo baglaniyor: $RepoUrl"
$hasOrigin = git remote | Select-String -Pattern "^origin$"
if ($hasOrigin) {
    git remote set-url origin $RepoUrl
} else {
    git remote add origin $RepoUrl
}

Write-Host "[4/4] GitHub'a gonderiliyor..."
git push -u origin main

Write-Host ""
Write-Host "TAMAMLANDI! GitHub'da Settings -> Pages -> Source: 'GitHub Actions' secin."
