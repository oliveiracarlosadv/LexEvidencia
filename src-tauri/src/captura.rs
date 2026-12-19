//! Captura nativa de telas, janelas e áreas selecionadas.
use crate::{
    armazenamento::opcao,
    erro::{Erro, Res},
    evidencias::{codificar_png, preparar_captura, registrar, ArquivoCapturado, Captura},
    ip,
    nucleo::{Args, Nucleo, Quadro},
    util::travar,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chrono::Utc;
use image::RgbaImage;
use serde_json::{json, Value};
use xcap::{Monitor, Window};

#[cfg(target_os = "macos")]
mod permissao_mac {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        pub fn CGPreflightScreenCaptureAccess() -> bool;
        pub fn CGRequestScreenCaptureAccess() -> bool;
    }
}

/// No macOS a gravação de tela depende de autorização do sistema. Nos demais, não há consulta prévia.
pub fn permissao(pedir: bool) -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        if pedir {
            permissao_mac::CGRequestScreenCaptureAccess()
        } else {
            permissao_mac::CGPreflightScreenCaptureAccess()
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = pedir;
        true
    }
}

fn exigir_permissao() -> Res<()> {
    if permissao(false) {
        Ok(())
    } else {
        Err(Erro::novo(
            "permissao_tela",
            "O macOS ainda não autorizou a gravação de tela para o Lex Evidencia. Autorize em Ajustes do Sistema > Privacidade e Segurança > Gravação de Tela e reabra o aplicativo.",
        ))
    }
}

fn falha(e: impl std::fmt::Display) -> Erro {
    Erro::novo("captura", format!("O sistema não permitiu a captura: {e}"))
}

fn descrever(m: &Monitor) -> Value {
    json!({"id": m.id().ok(), "nome": m.friendly_name().or_else(|_| m.name()).ok(), "x": m.x().ok(), "y": m.y().ok(),
        "largura": m.width().ok(), "altura": m.height().ok(), "escala": m.scale_factor().ok(), "principal": m.is_primary().ok()})
}

/// Telas e janelas disponíveis para captura.
pub fn fontes(n: &Nucleo) -> Res<Value> {
    n.exigir()?;
    let telas: Vec<Value> = Monitor::all().map_err(falha)?.iter().map(descrever).collect();
    let eu = std::process::id();
    let janelas: Vec<Value> = Window::all()
        .unwrap_or_default()
        .iter()
        .filter(|w| {
            w.pid().ok() != Some(eu)
                && !w.is_minimized().unwrap_or(false)
                && w.width().unwrap_or(0) > 120
                && w.height().unwrap_or(0) > 80
                && w.title().is_ok_and(|t| !t.trim().is_empty())
        })
        .map(|w| {
            json!({"id": w.id().ok(), "aplicativo": w.app_name().unwrap_or_default(), "titulo": w.title().unwrap_or_default(),
                "largura": w.width().ok(), "altura": w.height().ok()})
        })
        .collect();
    Ok(json!({"telas": telas, "janelas": janelas, "permissao": permissao(false)}))
}

fn opaca(mut i: RgbaImage, janela: bool) -> Res<RgbaImage> {
    if i.width() == 0 || i.height() == 0 || (!janela && i.pixels().all(|p| p.0[3] == 0)) {
        return Err(falha("a imagem veio vazia"));
    }
    if !janela {
        for p in i.pixels_mut() {
            p.0[3] = 255;
        }
    }
    Ok(i)
}

#[cfg(target_os = "macos")]
fn pelo_sistema(args: &[String]) -> Res<RgbaImage> {
    let p = std::env::temp_dir().join(format!("lex-{}.png", uuid::Uuid::new_v4()));
    let r = std::process::Command::new("/usr/sbin/screencapture")
        .args(["-x", "-o", "-t", "png"])
        .args(args)
        .arg(&p)
        .status();
    let img = r.map_err(falha).and_then(|_| image::open(&p).map_err(falha)).map(|i| i.into_rgba8());
    let _ = std::fs::remove_file(&p);
    img
}

fn tela(m: &Monitor) -> Res<RgbaImage> {
    let r = m.capture_image().map_err(falha).and_then(|i| opaca(i, false));
    #[cfg(target_os = "macos")]
    if r.is_err() {
        let todos = Monitor::all().map_err(falha)?;
        let pos = todos.iter().position(|x| x.id().ok() == m.id().ok()).unwrap_or(0) + 1;
        return pelo_sistema(&[format!("-D{pos}")]).and_then(|i| opaca(i, false));
    }
    r
}

fn janela(w: &Window) -> Res<RgbaImage> {
    let r = w.capture_image().map_err(falha).and_then(|i| opaca(i, true));
    #[cfg(target_os = "macos")]
    if r.is_err() {
        return pelo_sistema(&[format!("-l{}", w.id().map_err(falha)?)]).and_then(|i| opaca(i, true));
    }
    r
}

pub fn consultar_ip_se_permitido(n: &Nucleo) -> Res<std::thread::JoinHandle<Value>> {
    let sim = opcao(&n.bd(), "consultar_ip")? == "sim";
    Ok(std::thread::spawn(move || if sim { ip::consultar() } else { ip::desativado() }))
}
pub fn aguardar_ip(h: std::thread::JoinHandle<Value>) -> Value {
    h.join().unwrap_or_else(|_| json!({"situacao": "indisponivel", "motivo": "Falha interna na consulta."}))
}

fn informada(a: &Args, k: &str) -> Option<(String, &'static str)> {
    a.opt(k).map(|v| (v, "informada pelo usuário"))
}

fn url_informada(a: &Args) -> Res<Option<(String, &'static str)>> {
    let u = informada(a, "url");
    if let Some((v, _)) = &u {
        let ok = url::Url::parse(v).is_ok_and(|x| matches!(x.scheme(), "http" | "https"));
        if !ok {
            return Err(Erro::validacao("Informe a URL completa, começando com http:// ou https://."));
        }
    }
    Ok(u)
}

fn resolucao(telas: &[Value]) -> Option<String> {
    let l: Vec<String> = telas
        .iter()
        .filter_map(|m| {
            Some(format!(
                "{}×{} (escala {})",
                m["largura"].as_i64()?,
                m["altura"].as_i64()?,
                m["escala"].as_f64().unwrap_or(1.0)
            ))
        })
        .collect();
    (!l.is_empty()).then(|| l.join("; "))
}

/// Captura uma tela (por id) ou todas as telas conectadas.
pub fn capturar_tela(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = preparar_captura(n, v)?;
    exigir_permissao()?;
    let a = Args(v);
    let url = url_informada(&a)?;
    let alvo = a.int("monitor");
    let ms: Vec<Monitor> = Monitor::all()
        .map_err(falha)?
        .into_iter()
        .filter(|m| alvo.is_none() || m.id().ok().map(i64::from) == alvo)
        .collect();
    if ms.is_empty() {
        return Err(Erro::validacao("A tela escolhida não está mais disponível."));
    }
    let h = consultar_ip_se_permitido(n)?;
    let momento = Utc::now();
    let imgs = ms.iter().map(tela).collect::<Res<Vec<_>>>()?;
    let telas: Vec<Value> = ms.iter().map(descrever).collect();
    let varias = imgs.len() > 1;
    let arquivos = imgs
        .iter()
        .enumerate()
        .map(|(i, img)| {
            Ok(ArquivoCapturado {
                nome: if varias { format!("original-tela-{}.png", i + 1) } else { "original.png".into() },
                formato: "png",
                bytes: codificar_png(img)?,
                dimensao: Some(img.dimensions()),
            })
        })
        .collect::<Res<Vec<_>>>()?;
    registrar(
        n,
        &s,
        Captura {
            tipo: "tela",
            momento,
            arquivos,
            url,
            titulo: informada(&a, "titulo"),
            ip: aguardar_ip(h),
            navegador: None,
            resolucao: resolucao(&telas),
            detalhes: json!({"metodo": "Captura nativa da tela inteira pelo sistema operacional", "telas": telas}),
            nao_coletados: vec![],
        },
        v,
    )
}

pub fn capturar_janela(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = preparar_captura(n, v)?;
    exigir_permissao()?;
    let a = Args(v);
    let url = url_informada(&a)?;
    let alvo = a.int("janela");
    let w = Window::all()
        .map_err(falha)?
        .into_iter()
        .find(|w| w.id().ok().map(i64::from) == alvo)
        .ok_or_else(|| Erro::validacao("A janela escolhida não está mais aberta. Atualize a lista."))?;
    let h = consultar_ip_se_permitido(n)?;
    let momento = Utc::now();
    let img = janela(&w)?;
    let telas: Vec<Value> = w.current_monitor().ok().iter().map(descrever).collect();
    let titulo = w.title().ok().filter(|t| !t.trim().is_empty());
    registrar(
        n,
        &s,
        Captura {
            tipo: "janela",
            momento,
            arquivos: vec![ArquivoCapturado {
                nome: "original.png".into(),
                formato: "png",
                bytes: codificar_png(&img)?,
                dimensao: Some(img.dimensions()),
            }],
            url,
            titulo: titulo.clone().map(|t| (t, "título da janela")),
            ip: aguardar_ip(h),
            navegador: None,
            resolucao: resolucao(&telas),
            detalhes: json!({"metodo": "Captura nativa de uma janela pelo sistema operacional",
            "janela": {"aplicativo": w.app_name().ok(), "titulo": titulo, "largura": w.width().ok(), "altura": w.height().ok()}, "telas": telas}),
            nao_coletados: vec![],
        },
        v,
    )
}

/// Congela a tela em memória para a seleção de uma área. Nada é gravado nesta etapa.
pub fn congelar(n: &Nucleo, v: &Value) -> Res<Value> {
    preparar_captura(n, v)?;
    exigir_permissao()?;
    let alvo = Args(v).int("monitor");
    let ms = Monitor::all().map_err(falha)?;
    let m = match alvo {
        Some(_) => ms.iter().find(|m| m.id().ok().map(i64::from) == alvo),
        None => ms.iter().find(|m| m.is_primary().unwrap_or(false)).or(ms.first()),
    }
    .ok_or_else(|| Erro::validacao("A tela escolhida não está mais disponível."))?;
    let momento = Utc::now();
    let imagem = tela(m)?;
    guardar_quadro(n, imagem, momento, descrever(m))
}

pub fn guardar_quadro(n: &Nucleo, imagem: RgbaImage, momento: chrono::DateTime<Utc>, monitor: Value) -> Res<Value> {
    let png = codificar_png(&imagem)?;
    let r = json!({"largura": imagem.width(), "altura": imagem.height()});
    *travar(&n.quadro) = Some(Quadro { imagem, png, momento, monitor });
    Ok(r)
}

pub fn imagem_quadro(n: &Nucleo) -> Res<Vec<u8>> {
    n.exigir()?;
    travar(&n.quadro).as_ref().map(|q| q.png.clone()).ok_or_else(|| Erro::validacao("Não há tela congelada."))
}

pub fn descartar_quadro(n: &Nucleo) -> Res<Value> {
    *travar(&n.quadro) = None;
    Ok(Value::Null)
}

/// Recorta a área escolhida da tela congelada, sem recompressão com perda nem ajuste de cor.
pub fn capturar_area(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = preparar_captura(n, v)?;
    let a = Args(v);
    let url = url_informada(&a)?;
    let p = |k| a.int(k).and_then(|x| u32::try_from(x).ok());
    let (Some(x), Some(y), Some(l), Some(h)) = (p("x"), p("y"), p("largura"), p("altura")) else {
        return Err(Erro::validacao("Selecione uma área da tela."));
    };
    let th = consultar_ip_se_permitido(n)?;
    let (rec, momento, monitor, total) = {
        let g = travar(&n.quadro);
        let q = g.as_ref().ok_or_else(|| Erro::validacao("A tela congelada expirou. Comece de novo."))?;
        let (w, t) = q.imagem.dimensions();
        if l < 5 || h < 5 || x.checked_add(l).is_none_or(|r| r > w) || y.checked_add(h).is_none_or(|b| b > t) {
            return Err(Erro::validacao("A área selecionada é inválida ou pequena demais."));
        }
        (image::imageops::crop_imm(&q.imagem, x, y, l, h).to_image(), q.momento, q.monitor.clone(), (w, t))
    };
    let telas = vec![monitor];
    let r = registrar(
        n,
        &s,
        Captura {
            tipo: "area",
            momento,
            arquivos: vec![ArquivoCapturado {
                nome: "original.png".into(),
                formato: "png",
                bytes: codificar_png(&rec)?,
                dimensao: Some((l, h)),
            }],
            url,
            titulo: informada(&a, "titulo"),
            ip: aguardar_ip(th),
            navegador: None,
            resolucao: resolucao(&telas),
            detalhes: json!({"metodo": "Recorte sem perdas de uma área da tela, congelada no momento indicado",
            "area": {"x": x, "y": y, "largura": l, "altura": h}, "tela_em_pixels": {"largura": total.0, "altura": total.1}, "telas": telas}),
            nao_coletados: vec![],
        },
        v,
    )?;
    descartar_quadro(n)?;
    Ok(r)
}

/// Prévia de uma janela para ajudar na escolha.
pub fn previa_janela(n: &Nucleo, id: i64) -> Res<Value> {
    n.exigir()?;
    exigir_permissao()?;
    let w = Window::all()
        .map_err(falha)?
        .into_iter()
        .find(|w| w.id().ok().map(i64::from) == Some(id))
        .ok_or_else(|| Erro::validacao("Janela indisponível."))?;
    let i = janela(&w)?;
    let m = image::imageops::thumbnail(&i, 360, (360 * i.height() / i.width()).max(1));
    Ok(format!("data:image/png;base64,{}", B64.encode(codificar_png(&m)?)).into())
}
