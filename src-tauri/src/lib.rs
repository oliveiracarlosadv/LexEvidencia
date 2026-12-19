//! Lex Evidencia: núcleo da aplicação desktop.
pub mod api;
pub mod armazenamento;
pub mod backup;
pub mod banco;
pub mod captura;
pub mod clientes;
pub mod erro;
pub mod escritorio;
pub mod evidencias;
pub mod ip;
pub mod navegador;
pub mod nucleo;
pub mod relatorio;
pub mod seguranca;
pub mod usuarios;
pub mod util;

use erro::{Erro, Res};
use nucleo::Nucleo;
use serde_json::{json, Value};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent};

type Estado = Arc<Nucleo>;

/// Comandos que fotografam a tela: a janela do aplicativo sai da frente durante a captura.
const OCULTAM: [&str; 3] = ["capturar_tela", "capturar_janela", "congelar_tela"];

#[tauri::command]
async fn api(app: AppHandle, estado: State<'_, Estado>, cmd: String, args: Value) -> Res<Value> {
    let n = estado.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let oculta = OCULTAM.contains(&cmd.as_str())
            && armazenamento::opcao(&n.bd(), "ocultar_janela").is_ok_and(|v| v == "sim")
            && n.sessao_atual().is_some();
        let janela = app.get_webview_window("main").filter(|_| oculta);
        if let Some(j) = &janela {
            let _ = j.hide();
            std::thread::sleep(Duration::from_millis(450));
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| api::executar(&n, &cmd, &args)));
        if let Some(j) = &janela {
            let _ = j.show();
            let _ = j.set_focus();
        }
        r.unwrap_or_else(|_| Err(Erro::interno("Falha inesperada na operação.")))
    })
    .await
    .map_err(|e| Erro::interno(e.to_string()))?
}

#[tauri::command]
async fn binario(estado: State<'_, Estado>, tipo: String, id: String) -> Res<tauri::ipc::Response> {
    let n = estado.inner().clone();
    tauri::async_runtime::spawn_blocking(move || api::binario(&n, &tipo, &id))
        .await
        .map_err(|e| Erro::interno(e.to_string()))?
        .map(tauri::ipc::Response::new)
}

/// Encerra sem novo backup, quando o usuário decide sair depois de uma falha.
#[tauri::command]
fn encerrar_agora(app: AppHandle, estado: State<'_, Estado>) {
    ENCERRAR.store(true, Ordering::SeqCst);
    api::encerrar(estado.inner());
    app.exit(0);
}

static ENCERRAR: AtomicBool = AtomicBool::new(false);
static ENCERRANDO: AtomicBool = AtomicBool::new(false);

/// Devolve `true` se a saída precisa esperar o backup.
fn adiar_saida(app: &AppHandle) -> bool {
    if ENCERRAR.load(Ordering::SeqCst) {
        return false;
    }
    let n = app.state::<Estado>().inner().clone();
    if !api::backup_ao_encerrar_pendente(&n) {
        return false;
    }
    if !ENCERRANDO.swap(true, Ordering::SeqCst) {
        let app = app.clone();
        let _ = app.emit("encerramento", json!({"fase": "backup"}));
        std::thread::spawn(move || match backup::executar(&n, "ao encerrar") {
            Ok(_) => {
                ENCERRAR.store(true, Ordering::SeqCst);
                api::encerrar(&n);
                app.exit(0);
            }
            Err(e) => {
                ENCERRANDO.store(false, Ordering::SeqCst);
                let _ = app.emit("encerramento", json!({"fase": "falha", "mensagem": e.mensagem}));
            }
        });
    }
    true
}

pub fn iniciar() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(j) = app.get_webview_window("main") {
                let _ = j.show();
                let _ = j.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![api, binario, encerrar_agora])
        .setup(|app| {
            let dados = app.path().app_local_data_dir()?;
            let n: Estado = Arc::new(Nucleo::abrir(&dados)?);
            app.manage(n.clone());
            let h = app.handle().clone();
            // Agendador do backup automático: confere ao abrir e depois a cada cinco minutos.
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(20));
                loop {
                    if backup::vencido(&n, chrono::Utc::now()).unwrap_or(false) {
                        let r = backup::executar(&n, "automático");
                        let _ = h.emit(
                            "backup",
                            match r {
                                Ok(v) => v,
                                Err(e) => json!({"resultado": "falha", "detalhe": e.mensagem}),
                            },
                        );
                    }
                    std::thread::sleep(Duration::from_secs(300));
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("não foi possível iniciar o Lex Evidencia")
        .run(|app, ev| match ev {
            RunEvent::WindowEvent { event: WindowEvent::CloseRequested { api, .. }, .. } => {
                if adiar_saida(app) {
                    api.prevent_close();
                }
            }
            RunEvent::ExitRequested { api, .. } => {
                if adiar_saida(app) {
                    api.prevent_exit();
                }
            }
            RunEvent::Exit => api::encerrar(app.state::<Estado>().inner()),
            _ => {}
        });
}
