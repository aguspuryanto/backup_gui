Untuk menggantikan Backup_Project.bat dengan versi Rust, Anda bisa membuat aplikasi CLI kecil dan mengompilasinya menjadi file Backup_Project.exe. Versi Rust ini bekerja mandiri (standalone), sangat cepat, dan dapat dijalankan dengan klik dua kali persis seperti file .bat.

1. Buat Proyek Rust Baru

Buka terminal (CMD/PowerShell) dan jalankan perintah berikut untuk menyiapkan proyek baru:
cmd
cargo new backup_project
cd backup_project
Gunakan kode dengan hati-hati.

2. Kode Lengkap (src/main.rs)

Ganti seluruh isi file src/main.rs dengan kode di bawah ini. Kode ini menggunakan pustaka standar Rust (std) sepenuhnya sehingga tidak memerlukan dependensi tambahan di Cargo.toml.
rust
use std::collections::HashSet;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::time::SystemTime;

fn main() {
    let sumber = Path::new(r"C:\Users\agusp\Downloads\PROJECT");
    let tujuan = Path::new(r"D:\PROJECT");
    let exclude_dirs: HashSet<&str> = ["node_modules", ".git", "vendor", ".next"]
        .into_iter()
        .collect();

    println!("===================================================");
    println!("   PROSES SINKRONISASI PROYEK KE FLASHDISK (RUST)");
    println!("===================================================");
    println!("Dari : {}", sumber.display());
    println!("Ke   : {}", tujuan.display());
    println!("Skip : node_modules, .git, vendor, .next\n");

    // Cek apakah drive D:\ terpasang
    if !Path::new(r"D:\").exists() {
        eprintln!("[ERROR] Drive D:\\ tidak ditemukan!");
        eprintln!("Pastikan flashdisk sudah terpasang dengan benar di drive D:\\.\n");
        pause();
        return;
    }

    if !sumber.exists() {
        eprintln!("[ERROR] Folder sumber tidak ditemukan: {}", sumber.display());
        pause();
        return;
    }

    // Jalankan proses sinkronisasi mirror
    match sync_mirror(sumber, tujuan, &exclude_dirs) {
        Ok((copied, deleted)) => {
            println!("\n===================================================");
            println!("   PROSES SELESAI!");
            println!("   File disalin/diperbarui : {}", copied);
            println!("   Item dihapus di tujuan  : {}", deleted);
            println!("===================================================");
        }
        Err(e) => {
            eprintln!("\n[ERROR] Terjadi kesalahan saat sinkronisasi: {}", e);
        }
    }

    pause();
}

fn sync_mirror(
    src: &Path,
    dst: &Path,
    excludes: &HashSet<&str>,
) -> io::Result<(usize, usize)> {
    let mut copied_count = 0;
    let mut deleted_count = 0;

    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }

    // 1. Kumpulkan daftar nama item yang valid di folder sumber
    let mut valid_src_names = HashSet::new();
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();

        if entry.file_type()?.is_dir() && excludes.contains(name_str.as_ref()) {
            continue;
        }
        valid_src_names.insert(file_name);
    }

    // 2. Hapus item di tujuan yang tidak ada di sumber atau masuk daftar exclude (Mirroring)
    for entry in fs::read_dir(dst)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let dst_path = entry.path();

        if !valid_src_names.contains(&file_name) {
            if entry.file_type()?.is_dir() {
                println!("[HAPUS DIR]  {}", dst_path.display());
                fs::remove_dir_all(&dst_path)?;
            } else {
                println!("[HAPUS FILE] {}", dst_path.display());
                fs::remove_file(&dst_path)?;
            }
            deleted_count += 1;
        }
    }

    // 3. Salin atau perbarui file/folder dari sumber ke tujuan
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();
        let src_path = entry.path();
        let dst_path = dst.join(&file_name);

        if entry.file_type()?.is_dir() {
            if excludes.contains(name_str.as_ref()) {
                continue;
            }
            let (c, d) = sync_mirror(&src_path, &dst_path, excludes)?;
            copied_count += c;
            deleted_count += d;
        } else if needs_copy(&src_path, &dst_path)? {
            println!("[SALIN]      {}", dst_path.display());
            fs::copy(&src_path, &dst_path)?;
            copied_count += 1;
        }
    }

    Ok((copied_count, deleted_count))
}

// Cek apakah file perlu disalin (belum ada, ukuran beda, atau waktu modifikasi lebih baru)
fn needs_copy(src: &Path, dst: &Path) -> io::Result<bool> {
    if !dst.exists() {
        return Ok(true);
    }

    let src_meta = fs::metadata(src)?;
    let dst_meta = fs::metadata(dst)?;

    if src_meta.len() != dst_meta.len() {
        return Ok(true);
    }

    let src_time = src_meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    let dst_time = dst_meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);

    // Toleransi 2 detik untuk sistem file FAT32/exFAT pada flashdisk
    match src_time.duration_since(dst_time) {
        Ok(diff) => Ok(diff.as_secs() > 2),
        Err(_) => Ok(false),
    }
}

// Menahan jendela terminal agar tidak langsung tertutup setelah selesai
fn pause() {
    print!("\nTekan Enter untuk keluar...");
    let _ = io::stdout().flush();
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
}
Gunakan kode dengan hati-hati.

3. Cara Kompilasi dan Penggunaan

• Kompilasi ke Mode Release: Jalankan perintah berikut di folder proyek Rust Anda untuk menghasilkan file eksekusi yang optimal:cmd
cargo build --release
Gunakan kode dengan hati-hati.
• Ambil File .exe: File siap pakai akan berada di lokasi target\release\backup_project.exe.
• Jalankan: Salin backup_project.exe ke Desktop atau folder pilihan Anda, lalu klik dua kali kapan saja saat ingin melakukan backup.

Keunggulan Versi Rust Ini

• Toleransi Timestamp Flashdisk: Menggunakan selisih toleransi 2 detik pada fungsi needs_copy agar tidak menyalin ulang file yang sama pada flashdisk berformat FAT32 atau exFAT.
• Pembersihan Otomatis (Mirror): Menghapus folder node_modules, .git, vendor, atau .next yang sudah terlanjur ada di D:\PROJECT secara otomatis, persis seperti opsi /MIR pada Robocopy.
• Tanpa Dependensi Eksternal: Tidak perlu mengunduh crate tambahan sehingga proses kompilasi selesai dalam hitungan detik.
Apakah Anda ingin menambahkan dukungan argumen CLI (agar path sumber/tujuan bisa diubah tanpa kompilasi ulang) atau multithreading menggunakan crate rayon agar penyalinan ribuan file kecil berjalan lebih cepat?

---
# Rev 2
Bisa. Anda dapat membuat aplikasi desktop GUI native di Windows menggunakan kombinasi crate eframe (framework GUI berbasis egui) dan rfd (untuk memunculkan jendela File Explorer bawaan Windows saat memilih folder). [1] (https://crates.io/crates/eframe), [2] (https://crates.io/crates/rfd/0.16.0/dependencies), [3] (https://github.com/emilk/egui/blob/main/examples/file_dialog/src/main.rs)
Aplikasi ini juga sudah berjalan menggunakan background thread sehingga antarmuka tidak akan macet (not responding) saat menyalin ribuan file, lengkap dengan log aktivitas secara real-time.

1. Siapkan Proyek & Dependensi

Buka terminal di dalam folder proyek Rust Anda (atau buat proyek baru dengan cargo new backup_gui), lalu buka file Cargo.toml dan tambahkan dependensi berikut:
toml
[package]
name = "backup_gui"
version = "0.1.0"
edition = "2021"

[dependencies]
eframe = "0.31"
rfd = "0.15"
Gunakan kode dengan hati-hati.
(Catatan: Jika Anda menggunakan Rust versi terbaru, Anda juga bisa memakai versi eframe = "0.38" atau menjalankan perintah cargo add eframe rfd di terminal agar otomatis mengambil versi yang paling cocok dengan kompiler Anda). [1] (https://crates.io/crates/eframe)

2. Kode Lengkap GUI (src/main.rs)

Salin dan ganti seluruh isi file src/main.rs dengan kode di bawah ini:
rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use rfd::FileDialog;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::SystemTime;

enum WorkerMsg {
    Log(String),
    Done(usize, usize),
    Error(String),
}

struct BackupApp {
    src_path: String,
    dst_path: String,
    exclude_input: String,
    logs: Vec<String>,
    is_running: bool,
    rx: Option<Receiver<WorkerMsg>>,
}

impl Default for BackupApp {
    fn default() -> Self {
        Self {
            src_path: r"C:\Users\agusp\Downloads\PROJECT".to_owned(),
            dst_path: r"D:\PROJECT".to_owned(),
            exclude_input: "node_modules, .git, vendor, .next".to_owned(),
            logs: vec!["Aplikasi siap. Pilih folder lalu klik Mulai Backup.".to_owned()],
            is_running: false,
            rx: None,
        }
    }
}

impl BackupApp {
    fn start_sync(&mut self) {
        let src = PathBuf::from(self.src_path.trim());
        let dst = PathBuf::from(self.dst_path.trim());

        if !src.exists() {
            self.logs.push("[ERROR] Folder sumber tidak ditemukan!".to_owned());
            return;
        }
        if self.dst_path.trim().is_empty() {
            self.logs.push("[ERROR] Folder tujuan belum diisi!".to_owned());
            return;
        }

        let excludes: HashSet<String> = self
            .exclude_input
            .split(',')
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect();

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.is_running = true;
        self.logs.clear();
        self.logs.push("Memulai sinkronisasi mirror...".to_owned());

        thread::spawn(move || {
            match run_mirror(&src, &dst, &excludes, &tx) {
                Ok((copied, deleted)) => {
                    let _ = tx.send(WorkerMsg::Done(copied, deleted));
                }
                Err(e) => {
                    let _ = tx.send(WorkerMsg::Error(e.to_string()));
                }
            }
        });
    }
}

impl eframe::App for BackupApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(rx) = &self.rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    WorkerMsg::Log(line) => self.logs.push(line),
                    WorkerMsg::Done(c, d) => {
                        self.logs.push(format!(
                            "SELESAI! Disalin/diperbarui: {}, Dihapus di tujuan: {}",
                            c, d
                        ));
                        self.is_running = false;
                    }
                    WorkerMsg::Error(err) => {
                        self.logs.push(format!("[ERROR] {}", err));
                        self.is_running = false;
                    }
                }
            }
            if self.is_running {
                ctx.request_repaint();
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Project Mirror Backup");
            ui.add_space(10.0);

            egui::Grid::new("form_grid")
                .num_columns(3)
                .spacing([8.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Folder Sumber:");
                    ui.add(egui::TextEdit::singleline(&mut self.src_path).desired_width(340.0));
                    if ui.add_enabled(!self.is_running, egui::Button::new("Pilih...")).clicked() {
                        if let Some(folder) = FileDialog::new().pick_folder() {
                            self.src_path = folder.display().to_string();
                        }
                    }
                    ui.end_row();

                    ui.label("Folder Tujuan:");
                    ui.add(egui::TextEdit::singleline(&mut self.dst_path).desired_width(340.0));
                    if ui.add_enabled(!self.is_running, egui::Button::new("Pilih...")).clicked() {
                        if let Some(folder) = FileDialog::new().pick_folder() {
                            self.dst_path = folder.display().to_string();
                        }
                    }
                    ui.end_row();

                    ui.label("Pengecualian:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.exclude_input)
                            .desired_width(340.0)
                            .hint_text("Pisahkan dengan koma, misal: node_modules, .git"),
                    );
                    ui.label("(pisahkan koma)");
                    ui.end_row();
                });

            ui.add_space(12.0);

            ui.horizontal(|ui| {
                let btn_label = if self.is_running {
                    "Sedang Menyinkronkan..."
                } else {
                    "Mulai Backup Sekarang"
                };
                if ui.add_enabled(!self.is_running, egui::Button::new(btn_label)).clicked() {
                    self.start_sync();
                }
                if ui.add_enabled(!self.is_running, egui::Button::new("Bersihkan Log")).clicked() {
                    self.logs.clear();
                }
            });

            ui.add_space(10.0);
            ui.separator();
            ui.label("Log Aktivitas:");

            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for line in &self.logs {
                        ui.monospace(line);
                    }
                });
        });
    }
}

fn run_mirror(
    src: &Path,
    dst: &Path,
    excludes: &HashSet<String>,
    tx: &Sender<WorkerMsg>,
) -> io::Result<(usize, usize)> {
    let mut copied = 0;
    let mut deleted = 0;

    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }

    let mut valid_names = HashSet::new();
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if entry.file_type()?.is_dir() && excludes.contains(name_str.as_ref()) {
            continue;
        }
        valid_names.insert(name);
    }

    for entry in fs::read_dir(dst)? {
        let entry = entry?;
        let name = entry.file_name();
        let target = entry.path();
        if !valid_names.contains(&name) {
            if entry.file_type()?.is_dir() {
                let _ = tx.send(WorkerMsg::Log(format!("[HAPUS DIR]  {}", target.display())));
                fs::remove_dir_all(&target)?;
            } else {
                let _ = tx.send(WorkerMsg::Log(format!("[HAPUS FILE] {}", target.display())));
                fs::remove_file(&target)?;
            }
            deleted += 1;
        }
    }

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        let s_path = entry.path();
        let d_path = dst.join(&name);

        if entry.file_type()?.is_dir() {
            if excludes.contains(name_str.as_ref()) {
                continue;
            }
            let (c, d) = run_mirror(&s_path, &d_path, excludes, tx)?;
            copied += c;
            deleted += d;
        } else if should_copy(&s_path, &d_path)? {
            let _ = tx.send(WorkerMsg::Log(format!("[SALIN]      {}", d_path.display())));
            fs::copy(&s_path, &d_path)?;
            copied += 1;
        }
    }

    Ok((copied, deleted))
}

fn should_copy(src: &Path, dst: &Path) -> io::Result<bool> {
    if !dst.exists() {
        return Ok(true);
    }
    let s_meta = fs::metadata(src)?;
    let d_meta = fs::metadata(dst)?;
    if s_meta.len() != d_meta.len() {
        return Ok(true);
    }
    let s_time = s_meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    let d_time = d_meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    match s_time.duration_since(d_time) {
        Ok(diff) => Ok(diff.as_secs() > 2),
        Err(_) => Ok(false),
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Project Mirror Backup",
        options,
        Box::new(|_cc| Ok(Box::new(BackupApp::default()))),
    )
}
Gunakan kode dengan hati-hati.

3. Cara Menjalankan & Membuat File .exe

• Uji Coba Langsung: Jalankan perintah cargo run di terminal untuk melihat jendela aplikasinya.
• Kompilasi Jadi Aplikasi Mandiri: Jalankan perintah cargo build --release. File backup_gui.exe akan muncul di dalam folder target\release\.
• Tanpa Jendela Hitam CMD: Baris paling atas pada kode (#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]) membuat aplikasi langsung membuka jendela GUI bersih tanpa memunculkan jendela terminal hitam di belakangnya saat file .exe diklik dua kali. [1] (https://docs.rs/eframe/latest/eframe/), [2] (https://www.myridia.com/dev_posts/view/3380)

Fitur yang Tersedia di Antarmuka

• Tombol Pilih Folder: Mengklik tombol Pilih... akan membuka dialog folder asli Windows sehingga Anda tinggal klik folder sumber maupun drive flashdisk tujuan.
• Input Pengecualian Dinamis: Anda bisa menambah atau menghapus daftar folder yang dikecualikan langsung dari kotak teks (cukup dipisahkan tanda koma) tanpa perlu mengubah kode atau kompilasi ulang.
• Log Real-Time & Anti-Hang: Seluruh proses penyalinan dan pembersihan dijalankan di thread terpisah sehingga jendela aplikasi tetap responsif. [1] (https://github.com/emilk/egui/blob/main/examples/file_dialog/src/main.rs)
Apakah Anda ingin menambahkan fitur penyimpanan pengaturan otomatis (agar pilihan folder terakhir dan daftar pengecualian tetap tersimpan saat aplikasi ditutup dan dibuka kembali), atau menambahkan mode Dry Run untuk simulasi sebelum file benar-benar dihapus?

----
# Rev 3
Untuk menambahkan fitur penyimpanan pengaturan otomatis, Anda bisa menggunakan fitur bawaan persistence dari eframe yang dipadukan dengan serde. Pengaturan seperti folder sumber, folder tujuan, dan daftar pengecualian akan otomatis tersimpan ke disk saat aplikasi ditutup, lalu dimuat kembali saat aplikasi dibuka.

1. Perbarui Cargo.toml

Buka file Cargo.toml Anda, lalu aktifkan fitur persistence pada eframe dan tambahkan crate serde:
toml
[package]
name = "backup_gui"
version = "0.1.0"
edition = "2021"

[dependencies]
eframe = { version = "0.31", features = ["persistence"] }
rfd = "0.15"
serde = { version = "1.0", features = ["derive"] }
Gunakan kode dengan hati-hati.

2. Perbarui Kode Lengkap (src/main.rs)

Ganti seluruh isi file src/main.rs dengan kode terbaru di bawah ini. Field logs, is_running, dan rx diberi atribut #[serde(skip)] agar hanya pengaturan form yang disimpan ke disk, sementara log aktivitas tetap segar setiap kali aplikasi dibuka.
rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::SystemTime;

enum WorkerMsg {
    Log(String),
    Done(usize, usize),
    Error(String),
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct BackupApp {
    src_path: String,
    dst_path: String,
    exclude_input: String,

    #[serde(skip)]
    logs: Vec<String>,
    #[serde(skip)]
    is_running: bool,
    #[serde(skip)]
    rx: Option<Receiver<WorkerMsg>>,
}

impl Default for BackupApp {
    fn default() -> Self {
        Self {
            src_path: r"C:\Users\agusp\Downloads\PROJECT".to_owned(),
            dst_path: r"D:\PROJECT".to_owned(),
            exclude_input: "node_modules, .git, vendor, .next".to_owned(),
            logs: vec!["Aplikasi siap. Pengaturan terakhir otomatis dimuat.".to_owned()],
            is_running: false,
            rx: None,
        }
    }
}

impl BackupApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Muat pengaturan tersimpan jika ada
        if let Some(storage) = cc.storage {
            return eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default();
        }
        Self::default()
    }

    fn start_sync(&mut self) {
        let src = PathBuf::from(self.src_path.trim());
        let dst = PathBuf::from(self.dst_path.trim());

        if !src.exists() {
            self.logs.push("[ERROR] Folder sumber tidak ditemukan!".to_owned());
            return;
        }
        if self.dst_path.trim().is_empty() {
            self.logs.push("[ERROR] Folder tujuan belum diisi!".to_owned());
            return;
        }

        let excludes: HashSet<String> = self
            .exclude_input
            .split(',')
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect();

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.is_running = true;
        self.logs.clear();
        self.logs.push("Memulai sinkronisasi mirror...".to_owned());

        thread::spawn(move || {
            match run_mirror(&src, &dst, &excludes, &tx) {
                Ok((copied, deleted)) => {
                    let _ = tx.send(WorkerMsg::Done(copied, deleted));
                }
                Err(e) => {
                    let _ = tx.send(WorkerMsg::Error(e.to_string()));
                }
            }
        });
    }
}

impl eframe::App for BackupApp {
    // Otomatis dipanggil eframe secara berkala dan saat aplikasi ditutup
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(rx) = &self.rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    WorkerMsg::Log(line) => self.logs.push(line),
                    WorkerMsg::Done(c, d) => {
                        self.logs.push(format!(
                            "SELESAI! Disalin/diperbarui: {}, Dihapus di tujuan: {}",
                            c, d
                        ));
                        self.is_running = false;
                    }
                    WorkerMsg::Error(err) => {
                        self.logs.push(format!("[ERROR] {}", err));
                        self.is_running = false;
                    }
                }
            }
            if self.is_running {
                ctx.request_repaint();
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Project Mirror Backup");
            ui.add_space(10.0);

            egui::Grid::new("form_grid")
                .num_columns(3)
                .spacing([8.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Folder Sumber:");
                    ui.add(egui::TextEdit::singleline(&mut self.src_path).desired_width(340.0));
                    if ui.add_enabled(!self.is_running, egui::Button::new("Pilih...")).clicked() {
                        if let Some(folder) = FileDialog::new().pick_folder() {
                            self.src_path = folder.display().to_string();
                        }
                    }
                    ui.end_row();

                    ui.label("Folder Tujuan:");
                    ui.add(egui::TextEdit::singleline(&mut self.dst_path).desired_width(340.0));
                    if ui.add_enabled(!self.is_running, egui::Button::new("Pilih...")).clicked() {
                        if let Some(folder) = FileDialog::new().pick_folder() {
                            self.dst_path = folder.display().to_string();
                        }
                    }
                    ui.end_row();

                    ui.label("Pengecualian:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.exclude_input)
                            .desired_width(340.0)
                            .hint_text("Pisahkan dengan koma, misal: node_modules, .git"),
                    );
                    ui.label("(pisahkan koma)");
                    ui.end_row();
                });

            ui.add_space(12.0);

            ui.horizontal(|ui| {
                let btn_label = if self.is_running {
                    "Sedang Menyinkronkan..."
                } else {
                    "Mulai Backup Sekarang"
                };
                if ui.add_enabled(!self.is_running, egui::Button::new(btn_label)).clicked() {
                    self.start_sync();
                }
                if ui.add_enabled(!self.is_running, egui::Button::new("Bersihkan Log")).clicked() {
                    self.logs.clear();
                }
                if ui.add_enabled(!self.is_running, egui::Button::new("Reset Default")).clicked() {
                    *self = Self::default();
                    self.logs = vec!["Pengaturan dikembalikan ke bawaan.".to_owned()];
                }
            });

            ui.add_space(10.0);
            ui.separator();
            ui.label("Log Aktivitas:");

            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for line in &self.logs {
                        ui.monospace(line);
                    }
                });
        });
    }
}

fn run_mirror(
    src: &Path,
    dst: &Path,
    excludes: &HashSet<String>,
    tx: &Sender<WorkerMsg>,
) -> io::Result<(usize, usize)> {
    let mut copied = 0;
    let mut deleted = 0;

    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }

    let mut valid_names = HashSet::new();
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if entry.file_type()?.is_dir() && excludes.contains(name_str.as_ref()) {
            continue;
        }
        valid_names.insert(name);
    }

    for entry in fs::read_dir(dst)? {
        let entry = entry?;
        let name = entry.file_name();
        let target = entry.path();
        if !valid_names.contains(&name) {
            if entry.file_type()?.is_dir() {
                let _ = tx.send(WorkerMsg::Log(format!("[HAPUS DIR]  {}", target.display())));
                fs::remove_dir_all(&target)?;
            } else {
                let _ = tx.send(WorkerMsg::Log(format!("[HAPUS FILE] {}", target.display())));
                fs::remove_file(&target)?;
            }
            deleted += 1;
        }
    }

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        let s_path = entry.path();
        let d_path = dst.join(&name);

        if entry.file_type()?.is_dir() {
            if excludes.contains(name_str.as_ref()) {
                continue;
            }
            let (c, d) = run_mirror(&s_path, &d_path, excludes, tx)?;
            copied += c;
            deleted += d;
        } else if should_copy(&s_path, &d_path)? {
            let _ = tx.send(WorkerMsg::Log(format!("[SALIN]      {}", d_path.display())));
            fs::copy(&s_path, &d_path)?;
            copied += 1;
        }
    }

    Ok((copied, deleted))
}

fn should_copy(src: &Path, dst: &Path) -> io::Result<bool> {
    if !dst.exists() {
        return Ok(true);
    }
    let s_meta = fs::metadata(src)?;
    let d_meta = fs::metadata(dst)?;
    if s_meta.len() != d_meta.len() {
        return Ok(true);
    }
    let s_time = s_meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    let d_time = d_meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    match s_time.duration_since(d_time) {
        Ok(diff) => Ok(diff.as_secs() > 2),
        Err(_) => Ok(false),
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Project Mirror Backup",
        options,
        Box::new(|cc| Ok(Box::new(BackupApp::new(cc)))),
    )
}
Gunakan kode dengan hati-hati.

3. Kompilasi Ulang & Cara Kerja

• Kompilasi Ulang: Jalankan cargo build --release di terminal untuk memperbarui file target\release\backup_gui.exe.
• Penyimpanan Otomatis di Windows: eframe otomatis menyimpan file konfigurasi aplikasi (app.ron) ke dalam folder sistem Windows C:\Users\<NamaUser>\AppData\Roaming\Project Mirror Backup\data\, sehingga file .exe Anda tetap bersih dan bisa diletakkan di mana saja (misalnya di Desktop).
• Tombol Reset Default: Ditambahkan tombol Reset Default di samping tombol log jika sewaktu-waktu Anda ingin mengembalikan semua isian ke pengaturan awal.
Apakah Anda ingin menambahkan fitur Dry Run (mode simulasi untuk mengecek file apa saja yang akan disalin/dihapus tanpa menyentuh flashdisk), atau aplikasi ini sudah siap Anda gunakan?
