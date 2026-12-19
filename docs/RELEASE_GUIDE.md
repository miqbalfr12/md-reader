# Panduan Rilis, GitHub Publish & SemVer — MD Reader

Dokumen pengingat langkah-langkah untuk publish pertama kali ke GitHub, mengelola sertifikat MSIX, autentikasi Git, dan menaikkan versi (**SemVer 2.0.0**).

---

## 1. Setup Awal GitHub (Sekali di Awal)

1. **Buat repository kosong di GitHub:**
   - Nama harus persis **`miqbalfr12/md-reader`** (karena `Cargo.toml`, `README.md`, `CHANGELOG.md`, dan `src/update.rs` mengarah ke repo ini).
   - Visibility: **Public**.
   - **Jangan** centang *Add a README*, *.gitignore*, atau *Choose a license* (semuanya sudah ada di lokal).
2. **Aktifkan Private Vulnerability Reporting:**
   - Buka **Settings → Code security and analysis** → aktifkan **Private vulnerability reporting** (agar link di `SECURITY.md` berfungsi).
3. **Lengkapi info repo (About):**
   - Tambahkan deskripsi singkat dan topics seperti: `markdown`, `rust`, `windows`, `webview2`, `pdf-exporter`.

---

## 2. Setup Secret Sertifikat MSIX (Agar Upgrade User Mulus)

> Jika secret ini diisi, semua rilis dari GitHub Actions akan memakai sertifikat `CN=MDReaderLocal` yang sama, sehingga user yang sudah pernah mempercayai sertifikat saat install tidak ditanya UAC ulang ketika upgrade.

1. Jalankan di PowerShell **di luar folder repo** (mis. `cd $env:TEMP`):
   ```powershell
   $cert = New-SelfSignedCertificate `
       -Type Custom `
       -Subject "CN=MDReaderLocal" `
       -KeyUsage DigitalSignature `
       -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}") `
       -NotAfter (Get-Date).AddYears(5) `
       -CertStoreLocation "Cert:\CurrentUser\My"

   $passPlain = "GANTI-DENGAN-PASSWORD-KUAT-ANDA"
   $pass = ConvertTo-SecureString -String $passPlain -Force -AsPlainText
   $pfxPath = "$env:TEMP\mdreader-msix.pfx"
   Export-PfxCertificate -Cert $cert -FilePath $pfxPath -Password $pass | Out-Null

   [Convert]::ToBase64String([IO.File]::ReadAllBytes($pfxPath)) | Set-Clipboard
   Write-Host "Base64 PFX sudah di-copy ke clipboard!"
   ```
2. Buka repo GitHub → **Settings → Secrets and variables → Actions → New repository secret**:
   - `MSIX_CERT_PFX_BASE64` → paste Base64 dari clipboard.
   - `MSIX_CERT_PASSWORD` → isi sama dengan `$passPlain`.
3. **Hapus file `.pfx` sementara** setelah tersimpan di GitHub Secrets:
   ```powershell
   Remove-Item "$env:TEMP\mdreader-msix.pfx" -Force
   ```

---

## 3. Login `git push` di Windows / Git Bash

Jika muncul error `Password authentication is not supported for Git operations`:

- **Cara 1 — Login via Browser (Git Credential Manager):**
  ```bash
  printf "protocol=https\nhost=github.com\n\n" | git credential reject
  git push -u origin main
  ```
  Pilih **Sign in with your browser** saat popup Git Credential Manager muncul.

- **Cara 2 — Pakai Personal Access Token (PAT):**
  - **Fine-grained token** untuk `md-reader`: beri izin **Contents: Read and write** dan **Workflows: Read and write**.
  - **Tokens (classic)**: centang **`repo`** dan **`workflow`**.
  - Saat prompt terminal muncul, isi **Username** `miqbalfr12` dan **Password** dengan PAT tersebut.

---

## 4. Aturan SemVer (`MAJOR.MINOR.PATCH[-prerelease]`)

Mengacu pada [AGENTS.md](../AGENTS.md):

| Jenis | Contoh | Kapan Dipakai |
| :--- | :--- | :--- |
| **`PATCH`** | `0.1.0` → `0.1.1` | Bug fix, perbaikan CSS/PDF layout, security fix, optimasi performa, perbaikan CI/packaging. |
| **`MINOR`** | `0.1.0` → `0.2.0` | Fitur baru yang *backward-compatible* (shortcut/UI baru, setting opsional baru dengan `#[serde(default)]`). |
| **`MAJOR`** | `0.x.y` → `1.0.0` | *Breaking change* (perubahan CLI flag/exit code, format `state.json` yang memutus versi lama). |
| **Prerelease** | `0.2.0-beta.1` | Versi uji coba (`prerelease: true` otomatis di GitHub Releases). |

---

## 5. Alur Coding Harian & Naik Versi Rilis Baru

### Saat Coding Harian (Belum Rilis)
- Jangan ubah angka versi dulu.
- Catat perubahan user-facing di bawah `## [Unreleased]` pada [CHANGELOG.md](../CHANGELOG.md) (`Added`, `Changed`, `Fixed`, `Security`, dll.).

### Saat Mau Rilis Versi Baru (mis. `0.2.0`)

1. **Bump semua file versi secara otomatis** (jangan edit manual satu-satu):
   ```powershell
   # Opsional: cek preview dulu tanpa mengubah file
   powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1 -Version 0.2.0 -DryRun

   # Terapkan bump ke seluruh manifest & lockfile
   powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1 -Version 0.2.0
   ```
   Skrip ini otomatis menyinkronkan:
   - `Cargo.toml` & `Cargo.lock`
   - `shell-ext/Cargo.toml` & `shell-ext/Cargo.lock`
   - `installer/md-reader.iss`
   - `shell-ext/package/AppxManifest.xml` (format 4-bagian: `0.2.0.0`)
   - `assets/ui/index.html` (`#appVersionLabel`)

2. **Rapikan [CHANGELOG.md](../CHANGELOG.md):**
   - Pindahkan isi `## [Unreleased]` ke `## [0.2.0] - YYYY-MM-DD`, lalu kosongkan lagi `## [Unreleased]`.
   - Perbarui link perbandingan di bagian paling bawah `CHANGELOG.md`:
     ```markdown
     [Unreleased]: https://github.com/miqbalfr12/md-reader/compare/v0.2.0...HEAD
     [0.2.0]: https://github.com/miqbalfr12/md-reader/compare/v0.1.0...v0.2.0
     ```
   - *(Opsional cek hasil ekstrak release notes)*:
     ```powershell
     powershell -ExecutionPolicy Bypass -File scripts/extract-changelog.ps1 -Version 0.2.0
     ```

3. **Jalankan verifikasi wajib** (dari Developer PowerShell / prompt dengan MSVC di `PATH`):
   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1 -VerifyOnly
   cargo fmt --check
   cargo clippy --all-targets --locked -- -D warnings
   cargo test --locked
   pushd shell-ext; cargo fmt --check; cargo clippy --all-targets --locked -- -D warnings; cargo test --locked; popd
   ```
   *(Opsional jika ingin tes packaging di lokal: `cargo build --release --locked`, `pushd shell-ext; cargo build --release --locked; popd`, lalu `powershell -ExecutionPolicy Bypass -File scripts/package-release.ps1` → hasilnya masuk ke `dist/` yang di-gitignore).*

4. **Commit, tag, dan push ke GitHub:**
   ```bash
   git add -A
   git status
   git commit -m "chore(release): v0.2.0"
   git tag v0.2.0
   git push origin main --follow-tags
   ```

---

## 6. Dimana Hasil Build Rilis Muncul?

Begitu tag `vX.Y.Z` di-push, workflow [.github/workflows/release.yml](../.github/workflows/release.yml) otomatis berjalan di GitHub Actions dan mempublish aset ke:
- `https://github.com/miqbalfr12/md-reader/releases`
- `https://github.com/miqbalfr12/md-reader/releases/latest`

File yang otomatis terlampir di setiap release:
- `md-reader-vX.Y.Z-win64-setup.exe` (Installer per-user Windows)
- `md-reader-vX.Y.Z-win64-portable.zip` (Versi portable)
- `SHA256SUMS.txt` (Checksum SHA-256)

Fitur **Check Updates** di dalam aplikasi juga otomatis membaca release terbaru dari endpoint GitHub Releases tersebut.
