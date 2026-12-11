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
    #[serde(skip)]
    dry_run: bool,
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
            dry_run: false,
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

    fn start_sync(&mut self, dry_run: bool) {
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
        self.dry_run = dry_run;
        self.logs.clear();
        if dry_run {
            self.logs.push(
                "[DRY RUN] Mode simulasi: tidak ada file yang disalin atau dihapus.".to_owned(),
            );
        } else {
            self.logs.push("Memulai sinkronisasi mirror...".to_owned());
        }

        thread::spawn(move || {
            match run_mirror(&src, &dst, &excludes, dry_run, &tx) {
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
                        if self.dry_run {
                            self.logs.push(format!(
                                "SIMULASI SELESAI! Akan disalin/diperbarui: {}, Akan dihapus di tujuan: {}",
                                c, d
                            ));
                        } else {
                            self.logs.push(format!(
                                "SELESAI! Disalin/diperbarui: {}, Dihapus di tujuan: {}",
                                c, d
                            ));
                        }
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
                    self.start_sync(false);
                }
                if ui
                    .add_enabled(!self.is_running, egui::Button::new("Simulasi (Dry Run)"))
                    .on_hover_text("Tampilkan apa yang akan disalin/dihapus tanpa mengubah file apa pun")
                    .clicked()
                {
                    self.start_sync(true);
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
    dry_run: bool,
    tx: &Sender<WorkerMsg>,
) -> io::Result<(usize, usize)> {
    let mut copied = 0;
    let mut deleted = 0;
    // Awalan log: dalam mode simulasi setiap aksi ditandai [DRY RUN]
    let tag = if dry_run { "[DRY RUN] " } else { "" };

    let dst_exists = dst.exists();
    if !dst_exists {
        if dry_run {
            let _ = tx.send(WorkerMsg::Log(format!("{}[BUAT DIR]   {}", tag, dst.display())));
        } else {
            fs::create_dir_all(dst)?;
        }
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

    // Dalam dry run folder tujuan mungkin belum ada, jadi tidak ada yang perlu dihapus
    if dst_exists {
        for entry in fs::read_dir(dst)? {
            let entry = entry?;
            let name = entry.file_name();
            let target = entry.path();
            if !valid_names.contains(&name) {
                if entry.file_type()?.is_dir() {
                    let _ = tx.send(WorkerMsg::Log(format!(
                        "{}[HAPUS DIR]  {}",
                        tag,
                        target.display()
                    )));
                    if !dry_run {
                        fs::remove_dir_all(&target)?;
                    }
                } else {
                    let _ = tx.send(WorkerMsg::Log(format!(
                        "{}[HAPUS FILE] {}",
                        tag,
                        target.display()
                    )));
                    if !dry_run {
                        fs::remove_file(&target)?;
                    }
                }
                deleted += 1;
            }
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
            let (c, d) = run_mirror(&s_path, &d_path, excludes, dry_run, tx)?;
            copied += c;
            deleted += d;
        } else if should_copy(&s_path, &d_path)? {
            let _ = tx.send(WorkerMsg::Log(format!("{}[SALIN]      {}", tag, d_path.display())));
            if !dry_run {
                fs::copy(&s_path, &d_path)?;
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(name: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("backup_test_{}", name));
        let _ = fs::remove_dir_all(&root);
        let src = root.join("src");
        let dst = root.join("dst");
        fs::create_dir_all(src.join("sub")).unwrap();
        fs::create_dir_all(src.join("node_modules")).unwrap();
        fs::write(src.join("a.txt"), "a").unwrap();
        fs::write(src.join("sub").join("b.txt"), "b").unwrap();
        fs::create_dir_all(dst.join("old_dir")).unwrap();
        fs::write(dst.join("old.txt"), "old").unwrap();
        (src, dst)
    }

    fn excludes() -> HashSet<String> {
        ["node_modules".to_owned()].into_iter().collect()
    }

    #[test]
    fn dry_run_tidak_mengubah_tujuan() {
        let (src, dst) = setup("dry");
        let (tx, rx) = mpsc::channel();
        let (c, d) = run_mirror(&src, &dst, &excludes(), true, &tx).unwrap();
        assert_eq!((c, d), (2, 2));
        assert!(dst.join("old.txt").exists());
        assert!(dst.join("old_dir").exists());
        assert!(!dst.join("a.txt").exists());
        assert!(!dst.join("sub").exists());
        drop(tx);
        assert!(rx.iter().all(|m| match m {
            WorkerMsg::Log(l) => l.starts_with("[DRY RUN]"),
            _ => true,
        }));
    }

    #[test]
    fn mode_normal_sama_dengan_hasil_simulasi() {
        let (src, dst) = setup("real");
        let (tx, _rx) = mpsc::channel();
        let (c, d) = run_mirror(&src, &dst, &excludes(), false, &tx).unwrap();
        assert_eq!((c, d), (2, 2));
        assert!(!dst.join("old.txt").exists());
        assert!(!dst.join("old_dir").exists());
        assert!(dst.join("a.txt").exists());
        assert!(dst.join("sub").join("b.txt").exists());
        assert!(!dst.join("node_modules").exists());
    }
}
