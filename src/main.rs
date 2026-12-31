// Esconde a janela do console em builds release (mas mantém em debug).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;
use winreg::enums::*;
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x08000000;

const WINDOWS_PRODUCT_KEYS: &[(&str, &str)] = &[
    ("Home", "TX9XD-98N7V-6WMQ6-BX7FG-H8Q99"),
    ("Home N", "3KHY7-WNT83-DGQKR-F7HPR-844BM"),
    ("Pro", "W269N-WFGWX-YVC9B-4J6C9-T83GX"),
    ("Professional", "W269N-WFGWX-YVC9B-4J6C9-T83GX"),
    ("Professional N", "MH37W-N47XK-V7XM9-C7227-GCQG9"),
    ("Education", "NW6C2-QMPVW-D7KKK-3GKT6-VCFB2"),
    ("Education N", "2WH4N-8QGBV-H22JP-CT43Q-MDWWJ"),
    ("Enterprise", "NPPR9-FWDCX-D2C8J-H872K-2YT43"),
    ("Enterprise N", "DPH2V-TTNVB-4X9Q3-TJR4H-KHJW4"),
];

// ---------------------------------------------------------------------------
// Comunicação thread -> GUI
// ---------------------------------------------------------------------------

enum Msg {
    Progress(String),
    Done(Result<String, String>),
}

// ---------------------------------------------------------------------------
// Utilitários
// ---------------------------------------------------------------------------

fn slmgr_vbs_path() -> String {
    let system_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    format!("{}\\System32\\slmgr.vbs", system_root)
}

/// Decodifica bytes que podem vir em UTF-16LE (cscript //U) ou UTF-8/ASCII.
fn decode_output(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        return decode_utf16le(&bytes[2..]);
    }
    if bytes.len() >= 2 {
        let sample = &bytes[..bytes.len().min(200)];
        let null_count = sample.iter().filter(|&&b| b == 0).count();
        if null_count > sample.len() / 4 {
            return decode_utf16le(bytes);
        }
    }
    String::from_utf8_lossy(bytes).to_string()
}

fn decode_utf16le(bytes: &[u8]) -> String {
    let even = &bytes[..bytes.len() - (bytes.len() % 2)];
    let u16s: Vec<u16> = even
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16_lossy(&u16s)
}

// ---------------------------------------------------------------------------
// Registro / slmgr
// ---------------------------------------------------------------------------

fn get_windows_edition() -> Result<String, String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let cur_ver = hklm
        .open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion")
        .map_err(|e| format!("Falha ao abrir a chave do Registro: {}", e))?;

    let product_name: String = cur_ver
        .get_value("ProductName")
        .map_err(|e| format!("Falha ao ler ProductName: {}", e))?;

    let edition = product_name
        .trim()
        .trim_start_matches("Microsoft Windows 10 ")
        .trim_start_matches("Microsoft Windows 11 ")
        .trim_start_matches("Windows 10 ")
        .trim_start_matches("Windows 11 ")
        .trim()
        .to_string();

    if edition.is_empty() {
        return Err(format!(
            "Não foi possível extrair a edição de '{}'",
            product_name
        ));
    }
    Ok(edition)
}

fn run_slmgr(args: &[&str]) -> Result<String, String> {
    let slmgr_path = slmgr_vbs_path();

    let output = Command::new("cscript")
        .arg("//nologo")
        .arg("//b") // batch: sem popups
        .arg("//U") // saída Unicode (UTF-16LE)
        .arg(&slmgr_path)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Falha ao executar cscript: {}", e))?;

    let stdout = decode_output(&output.stdout);
    let stderr = decode_output(&output.stderr);

    if !output.status.success() {
        return Err(format!(
            "slmgr {} falhou (código {}):\n{}\n{}",
            args.join(" "),
            output.status.code().unwrap_or(-1),
            stdout.trim(),
            stderr.trim()
        ));
    }
    Ok(stdout)
}

// ---------------------------------------------------------------------------
// Operações (executadas nas threads)
// ---------------------------------------------------------------------------

fn activate_windows(tx: &Sender<Msg>) -> Result<String, String> {
    let progress = |s: &str| {
        let _ = tx.send(Msg::Progress(s.to_string()));
    };

    progress("Detectando edição do Windows...");
    let edition = get_windows_edition()?;

    let serial_key = WINDOWS_PRODUCT_KEYS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(&edition))
        .map(|(_, key)| *key)
        .ok_or_else(|| {
            format!(
                "Edição não reconhecida: '{}'.\nEdições suportadas: {}",
                edition,
                WINDOWS_PRODUCT_KEYS
                    .iter()
                    .map(|(n, _)| *n)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;

    progress(&format!("Instalando chave {}...", serial_key));
    run_slmgr(&["/ipk", serial_key])?;

    progress("Configurando servidor KMS...");
    run_slmgr(&["/skms", "kms8.msguides.com"])?;

    progress("Forçando ativação...");
    run_slmgr(&["/ato"])?;

    Ok(format!(
        "✅ Windows '{}' ativado!\nChave: {}\n\nReinicie o computador.",
        edition, serial_key
    ))
}

fn deactivate_windows(tx: &Sender<Msg>) -> Result<String, String> {
    let progress = |s: &str| {
        let _ = tx.send(Msg::Progress(s.to_string()));
    };

    progress("Removendo chave de produto (/upk)...");
    run_slmgr(&["/upk"])?;

    progress("Limpando chave do Registro (/cpky)...");
    run_slmgr(&["/cpky"])?;

    Ok("Chave de produto removida.\nO Windows ficará não licenciado após reiniciar.".to_string())
}

// ---------------------------------------------------------------------------
// Spawn de thread
// ---------------------------------------------------------------------------

fn spawn_operation<F>(f: F) -> Receiver<Msg>
where
    F: FnOnce(&Sender<Msg>) -> Result<String, String> + Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = f(&tx);
        let _ = tx.send(Msg::Done(result));
    });
    rx
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

enum State {
    Idle,
    Running {
        rx: Receiver<Msg>,
        progress: String,
    },
}

struct ActivatorApp {
    state: State,
    status: String,
}

impl Default for ActivatorApp {
    fn default() -> Self {
        Self {
            state: State::Idle,
            status: "Pronto.".to_string(),
        }
    }
}

impl ActivatorApp {
    fn is_running(&self) -> bool {
        matches!(self.state, State::Running { .. })
    }

    fn start<F>(&mut self, f: F)
    where
        F: FnOnce(&Sender<Msg>) -> Result<String, String> + Send + 'static,
    {
        self.status = "Iniciando...".to_string();
        self.state = State::Running {
            rx: spawn_operation(f),
            progress: String::new(),
        };
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let mut finished: Option<Result<String, String>> = None;
        let mut new_progress: Option<String> = None;

        if let State::Running { rx, .. } = &self.state {
            loop {
                match rx.try_recv() {
                    Ok(Msg::Progress(p)) => new_progress = Some(p),
                    Ok(Msg::Done(r)) => {
                        finished = Some(r);
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        finished = Some(Err(
                            "Thread morreu inesperadamente (panic?).".to_string()
                        ));
                        break;
                    }
                }
            }
        }

        if let Some(p) = new_progress {
            if let State::Running { progress, .. } = &mut self.state {
                *progress = p;
            }
        }

        if let Some(result) = finished {
            self.state = State::Idle;
            match result {
                Ok(msg) => self.status = msg,
                Err(e) => self.status = format!("❌ {}", e),
            }
        } else if self.is_running() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

impl eframe::App for ActivatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll(ctx);

        let running = self.is_running();
        let mut do_activate = false;
        let mut do_deactivate = false;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Ativador do Windows");
            ui.separator();

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!running, egui::Button::new("✅ Ativar Windows"))
                    .clicked()
                {
                    do_activate = true;
                }
                if ui
                    .add_enabled(!running, egui::Button::new("🗑 Desativar Windows"))
                    .clicked()
                {
                    do_deactivate = true;
                }
                if running {
                    ui.spinner();
                }
            });

            ui.separator();

            if let State::Running { progress, .. } = &self.state {
                if !progress.is_empty() {
                    ui.label(format!("⏳ {}", progress));
                }
            }

            ui.add_space(6.0);
            ui.label(&self.status);
        });

        if do_activate {
            self.start(activate_windows);
        }
        if do_deactivate {
            self.start(deactivate_windows);
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 300.0])
            .with_min_inner_size([420.0, 220.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Ativador do Windows",
        options,
        Box::new(|_cc| Ok(Box::new(ActivatorApp::default()))),
    )
}