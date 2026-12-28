# Baut Notizbuch unter Windows, testet, packt und haengt das Paket an den Release der Version aus Cargo.toml.
# Aufruf im Repo-Ordner (einmal vorher: gh auth login; Git, Rust und die C++-Build-Tools muessen installiert sein):
#   powershell -ExecutionPolicy Bypass -File scripts\release-windows.ps1
# Was passiert:
#   1. Version aus Cargo.toml lesen; gibt es den Release vX.Y.Z noch nicht, legt das Skript ihn an (Text aus CHANGELOG.md,
#      ohne "Latest"; das setzt das Mac-Skript). Reihenfolge Mac, Linux und Windows ist egal.
#   2. cargo test und cargo build --release (--locked); Paket dist\Notizbuch-vX.Y.Z-windows-x64.zip + .sha256
#   3. beide Dateien an den Release haengen (gh release upload --clobber). "Latest" bleibt unberuehrt.
# Genau diese beiden Dateien sucht die Update-Funktion der App unter Windows.
# Mit $env:NUR_BAUEN = "1" wird gebaut und gepackt, aber nichts veroeffentlicht.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
function Check($what) { if ($LASTEXITCODE -ne 0) { throw "$what ist fehlgeschlagen (Exit $LASTEXITCODE)" } }

$untracked = git status --porcelain --untracked-files=no
if ($untracked) { throw "Es liegen nicht eingecheckte Aenderungen im Ordner (git status)." }
git switch main; Check "git switch"
git pull --ff-only; Check "git pull"

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$tag = "v$version"
$publish = $env:NUR_BAUEN -ne "1"
if ($publish) {
    gh auth status *> $null; Check "gh auth status (gh auth login?)"
}

cargo test --locked --release; Check "cargo test"
cargo build --locked --release; Check "cargo build"

$name = "Notizbuch-$tag-windows-x64"
$pack = Join-Path "dist" $name
Remove-Item -Recurse -Force $pack, "dist\$name.zip", "dist\$name.zip.sha256" -ErrorAction SilentlyContinue
New-Item -ItemType Directory $pack -Force | Out-Null
Copy-Item target\release\notizbuch.exe "$pack\Notizbuch.exe"
Copy-Item LICENSE, LIZENZEN.txt, NOTICE, THIRD-PARTY-LICENSES.md, README.md $pack
Copy-Item assets\fonts\OFL-Inter.txt $pack
Compress-Archive -Path "$pack\*" -DestinationPath "dist\$name.zip"
$hash = (Get-FileHash "dist\$name.zip" -Algorithm SHA256).Hash.ToLower()
# Eine Zeile "<hash>  <name>", LF, ohne BOM (wie sha256sum und shasum)
[IO.File]::WriteAllText((Join-Path (Get-Location) "dist\$name.zip.sha256"), "$hash  $name.zip`n", (New-Object Text.UTF8Encoding($false)))
Write-Host "Fertig: dist\$name.zip"; Get-Content "dist\$name.zip.sha256"

if (-not $publish) { Write-Host "Gebaut, nicht veroeffentlicht."; exit 0 }
# gh meldet "release not found" auf stderr: unter Stop wuerde das abbrechen, darum kurz auf Continue.
$ErrorActionPreference = "Continue"
gh release view $tag --json tagName *> $null
$gibtEs = $LASTEXITCODE -eq 0
$ErrorActionPreference = "Stop"
if (-not $gibtEs) {
    # Noch kein Release: anlegen (Text aus dem CHANGELOG-Abschnitt der Version), "Latest" setzt das Mac-Skript.
    $notes = Join-Path $env:TEMP "notizbuch-notes.md"
    $on = $false; $lines = @()
    foreach ($l in (Get-Content CHANGELOG.md -Encoding UTF8)) {
        if ($l.StartsWith("## [$version]")) { $on = $true; continue }
        if ($on -and $l.StartsWith("## [")) { break }
        if ($on) { $lines += ($l -replace '^### ', '## ') }
    }
    if (-not $lines) { $lines = @("Siehe CHANGELOG.md") }
    [IO.File]::WriteAllText($notes, ($lines -join "`n"), (New-Object Text.UTF8Encoding($false)))
    gh release create $tag --target main --title "Notizbuch $version" --notes-file $notes --latest=false
    # Hat inzwischen ein anderes Skript den Release angelegt, geht es unten mit dem Anhaengen weiter.
}
gh release upload $tag "dist\$name.zip" "dist\$name.zip.sha256" --clobber; Check "gh release upload"
Write-Host "Fertig: $(gh release view $tag --json url -q .url)"
Write-Host "Neueste Version laut GitHub: $(gh release list --limit 20 --json tagName,isLatest -q '.[]|select(.isLatest)|.tagName')"
