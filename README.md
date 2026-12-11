# backup_gui — Project Mirror Backup

Aplikasi desktop Windows sederhana (Rust + [egui/eframe](https://github.com/emilk/egui)) untuk **mem-backup folder proyek ke flashdisk atau drive lain dengan cara mirror**, seperti `robocopy /MIR`, tetapi dengan antarmuka grafis, daftar pengecualian, dan mode simulasi (Dry Run).

Aplikasi ini dibuat sebagai pengganti skrip `Backup_Project.bat`.

## Download

**[⬇ Unduh backup_gui.exe (versi terbaru)](https://github.com/aguspuryanto/backup_gui/releases/latest/download/backup_gui.exe)**

Tidak perlu instalasi atau Rust. Cukup unduh lalu klik dua kali. Butuh Windows 10/11 64-bit.

- Semua versi dan catatan rilis: [halaman Releases](https://github.com/aguspuryanto/backup_gui/releases)
- Hash SHA-256 untuk verifikasi file tercantum di catatan rilis setiap versi. Cek dengan `certutil -hashfile backup_gui.exe SHA256`.
- Windows SmartScreen mungkin menampilkan peringatan karena file belum ditandatangani. Klik **More info → Run anyway**.

## Fitur

- **Sinkronisasi mirror**: folder tujuan dibuat sama persis dengan folder sumber. File baru/berubah disalin, file yang tidak lagi ada di sumber **dihapus** dari tujuan.
- **Pengecualian folder**: folder seperti `node_modules`, `.git`, `vendor`, `.next` dilewati, dan jika sudah terlanjur ada di tujuan akan ikut dibersihkan.
- **Simulasi (Dry Run)**: menampilkan apa saja yang *akan* disalin, dihapus, atau dibuat, tanpa mengubah satu file pun.
- **Pemilih folder bawaan Windows**: tombol *Pilih...* membuka dialog folder File Explorer.
- **Log real-time & anti-hang**: proses berjalan di thread terpisah sehingga jendela tetap responsif.
- **Pengaturan tersimpan otomatis**: folder sumber, tujuan, dan daftar pengecualian diingat saat aplikasi dibuka kembali.
- **Ramah flashdisk**: toleransi selisih waktu 2 detik agar file di FAT32/exFAT tidak disalin ulang terus-menerus.
- **Tanpa jendela CMD**: build release langsung membuka jendela GUI.

## Tampilan

```
┌ Project Mirror Backup ──────────────────────────────────────┐
│ Folder Sumber:  [C:\...\PROJECT                ] [Pilih...] │
│ Folder Tujuan:  [D:\PROJECT                    ] [Pilih...] │
│ Pengecualian:   [node_modules, .git, vendor, .next] (koma)  │
│                                                             │
│ [Mulai Backup Sekarang] [Simulasi (Dry Run)]                │
│ [Bersihkan Log] [Reset Default]                             │
│ ─────────────────────────────────────────────────────────── │
│ Log Aktivitas:                                              │
│ [SALIN]      D:\PROJECT\app\index.js                        │
│ [HAPUS DIR]  D:\PROJECT\app\node_modules                    │
│ SELESAI! Disalin/diperbarui: 12, Dihapus di tujuan: 1       │
└─────────────────────────────────────────────────────────────┘
```

## Kebutuhan (untuk build dari kode sumber)

- Windows 10/11
- [Rust](https://rustup.rs/) (toolchain `stable-x86_64-pc-windows-msvc`)
- **Visual Studio Build Tools** dengan workload *Desktop development with C++* (menyediakan linker `link.exe`):

  ```
  winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
  ```

## Build

```
git clone https://github.com/aguspuryanto/backup_gui.git
cd backup_gui
cargo build --release
```

Hasil build: `target\release\backup_gui.exe`. File ini berdiri sendiri. Salin ke Desktop atau folder mana pun, lalu jalankan dengan klik dua kali.

Untuk mencoba tanpa build release (jendela konsol ikut muncul untuk debug):

```
cargo run
```

> **Catatan Git Bash:** Git for Windows punya perintah `link` sendiri yang bisa tertukar dengan linker MSVC dan menyebabkan error `link: extra operand ...`. Jalankan `cargo build` dari CMD/PowerShell, atau taruh folder MSVC di depan `PATH`, misalnya:
>
> ```
> export PATH="/c/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools/VC/Tools/MSVC/<versi>/bin/Hostx64/x64:$PATH"
> ```

## Cara Pakai

1. Buka `backup_gui.exe`.
2. Isi atau pilih **Folder Sumber** (folder proyek) dan **Folder Tujuan** (misalnya folder di flashdisk).
3. Atur **Pengecualian**: nama folder dipisahkan koma, contoh `node_modules, .git, vendor, .next`.
4. Klik **Simulasi (Dry Run)** terlebih dahulu dan periksa log. Setiap baris diawali `[DRY RUN]`.
5. Jika hasil simulasi sudah sesuai, klik **Mulai Backup Sekarang**.

Tombol lain:

| Tombol | Fungsi |
| --- | --- |
| Bersihkan Log | Mengosongkan panel log |
| Reset Default | Mengembalikan folder sumber, tujuan, dan pengecualian ke nilai bawaan |

### Arti log

| Label | Arti |
| --- | --- |
| `[SALIN]` | File baru atau berubah disalin ke tujuan |
| `[HAPUS FILE]` | File di tujuan dihapus karena tidak ada di sumber |
| `[HAPUS DIR]` | Folder di tujuan dihapus (tidak ada di sumber atau termasuk pengecualian) |
| `[BUAT DIR]` | Folder tujuan akan dibuat (hanya muncul saat Dry Run) |
| `[DRY RUN]` | Awalan untuk aksi yang hanya disimulasikan |

## Cara Kerja

Untuk setiap folder, aplikasi menjalankan langkah berikut secara rekursif:

1. Membaca isi folder sumber, melewati **folder** yang namanya ada di daftar pengecualian.
2. Menghapus semua item di folder tujuan yang tidak ada di daftar tersebut.
3. Menyalin file dari sumber ke tujuan jika:
   - file belum ada di tujuan, **atau**
   - ukurannya berbeda, **atau**
   - file sumber lebih baru lebih dari 2 detik.

Catatan:

- Pengecualian hanya berlaku untuk **nama folder**, bukan nama file atau pola wildcard. Nama dicocokkan persis, di level kedalaman mana pun.
- Jika terjadi error (misalnya file terkunci atau flashdisk dicabut), proses berhenti dan pesan error ditampilkan di log.

## ⚠️ Peringatan

Mode mirror **menghapus permanen** (tidak masuk Recycle Bin) semua isi folder tujuan yang tidak ada di folder sumber. Pastikan **Folder Tujuan** benar-benar folder khusus backup, bukan root drive atau folder berisi data lain. Selalu jalankan **Simulasi (Dry Run)** dulu jika ragu.

## Lokasi Pengaturan

Pengaturan disimpan otomatis oleh eframe di:

```
%APPDATA%\Project Mirror Backup\data\app.ron
```

Hapus file tersebut untuk mengembalikan aplikasi ke kondisi awal. Nilai bawaan folder sumber, tujuan, dan pengecualian bisa diubah di `impl Default for BackupApp` pada [`src/main.rs`](src/main.rs).

## Pengujian

```
cargo test
```

Tes otomatis memastikan:

- Dry Run tidak mengubah apa pun di folder tujuan.
- Backup biasa menghasilkan jumlah salin/hapus yang sama dengan hasil simulasi, dan folder yang dikecualikan tidak ikut disalin.

## Struktur Proyek

```
.
├── Cargo.toml      # dependensi: eframe (persistence), rfd, serde
├── src/
│   └── main.rs     # GUI, logika mirror, dan tes
└── plan.md         # catatan perencanaan (Rev 1 – Rev 3)
```

## Teknologi

- [eframe / egui](https://crates.io/crates/eframe): GUI native immediate-mode
- [rfd](https://crates.io/crates/rfd): dialog pemilih folder bawaan sistem
- [serde](https://crates.io/crates/serde): serialisasi pengaturan
