//! Navegador de coleta: um Chromium já instalado, aberto em perfil próprio e controlado localmente
//! pelo Chrome DevTools Protocol. Permite capturar a página inteira com URL, título e dados técnicos reais.
use crate::{
    captura::{aguardar_ip, consultar_ip_se_permitido},
    erro::{Erro, Res},
    evidencias::{preparar_captura, registrar, ArquivoCapturado, Captura},
    nucleo::{Args, Nucleo},
    util::travar,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chrono::Utc;
use serde_json::{json, Value};
use std::{
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tungstenite::{protocol::WebSocketConfig, Message, WebSocket};

pub struct Navegador {
    /// Ausente quando o navegador ficou aberto de uma execução anterior e foi reconhecido.
    processo: Option<Child>,
    porta: u16,
    nome: String,
    /// Desde quando não há nenhuma janela aberta.
    sem_paginas: Option<Instant>,
}
impl Drop for Navegador {
    fn drop(&mut self) {
        if let Some(p) = self.processo.as_mut() {
            let _ = p.kill();
            let _ = p.wait();
        }
    }
}

fn falha(m: impl std::fmt::Display) -> Erro {
    Erro::novo("navegador", format!("Falha na comunicação com o navegador de coleta: {m}"))
}

/// Altura máxima, em pixels reais, de cada imagem. Acima disso o Chromium repete ou corta conteúdo.
const ALTURA_PARTE: f64 = 12_000.0;
const MAX_PARTES: usize = 40;
/// Feeds crescem sem fim ao rolar. A captura vai até a altura que a página tinha ao começar ou,
/// se for maior, até este limite, em pixels da página.
const LIMITE_ROLAGEM: u32 = 20_000;

pub fn instalados() -> Vec<(String, PathBuf)> {
    let mut l: Vec<(&str, PathBuf)> = vec![];
    #[cfg(target_os = "macos")]
    {
        let casa = std::env::var("HOME").unwrap_or_default();
        for base in ["/Applications".to_string(), format!("{casa}/Applications")] {
            for (n, p) in [
                ("Google Chrome", "Google Chrome.app/Contents/MacOS/Google Chrome"),
                ("Microsoft Edge", "Microsoft Edge.app/Contents/MacOS/Microsoft Edge"),
                ("Brave", "Brave Browser.app/Contents/MacOS/Brave Browser"),
                ("Chromium", "Chromium.app/Contents/MacOS/Chromium"),
                ("Vivaldi", "Vivaldi.app/Contents/MacOS/Vivaldi"),
            ] {
                l.push((n, Path::new(&base).join(p)));
            }
        }
    }
    #[cfg(target_os = "windows")]
    for v in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Ok(base) = std::env::var(v) {
            for (n, p) in [
                ("Google Chrome", r"Google\Chrome\Application\chrome.exe"),
                ("Microsoft Edge", r"Microsoft\Edge\Application\msedge.exe"),
                ("Brave", r"BraveSoftware\Brave-Browser\Application\brave.exe"),
                ("Chromium", r"Chromium\Application\chrome.exe"),
            ] {
                l.push((n, Path::new(&base).join(p)));
            }
        }
    }
    #[cfg(target_os = "linux")]
    for d in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) {
        for (n, p) in [
            ("Google Chrome", "google-chrome"),
            ("Google Chrome", "google-chrome-stable"),
            ("Chromium", "chromium"),
            ("Chromium", "chromium-browser"),
            ("Microsoft Edge", "microsoft-edge"),
            ("Brave", "brave-browser"),
        ] {
            l.push((n, d.join(p)));
        }
    }
    let mut vistos = std::collections::HashSet::new();
    l.into_iter()
        .filter(|(n, p)| p.is_file() && vistos.insert(n.to_string()))
        .map(|(n, p)| (n.to_string(), p))
        .collect()
}

fn url_web(u: &str) -> Res<String> {
    let t = if u.contains("://") { u.to_string() } else { format!("https://{u}") };
    let x = url::Url::parse(&t).map_err(|_| Erro::validacao("Endereço inválido."))?;
    if !matches!(x.scheme(), "http" | "https") || x.host_str().is_none() {
        return Err(Erro::validacao("Use um endereço que comece com http:// ou https://."));
    }
    Ok(x.into())
}

fn iniciar(caminho: &Path, nome: &str, perfil: &Path, url: &str, extras: &[&str]) -> Res<Navegador> {
    std::fs::create_dir_all(perfil)?;
    crate::util::privado(perfil);
    let marca = perfil.join("DevToolsActivePort");
    let _ = std::fs::remove_file(&marca);
    let mut processo = Command::new(caminho)
        .arg(format!("--user-data-dir={}", perfil.display()))
        // Porta aleatória, aberta somente em 127.0.0.1.
        .args([
            "--remote-debugging-port=0",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-background-networking",
            // A página continua carregando normalmente quando outra janela cobre o navegador durante a captura.
            "--disable-backgrounding-occluded-windows",
            "--disable-renderer-backgrounding",
            "--disable-background-timer-throttling",
        ])
        .args(extras)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| Erro::novo("navegador", format!("Não foi possível abrir o {nome}: {e}")))?;
    let inicio = Instant::now();
    // A primeira abertura cria o perfil e pode demorar em computadores lentos.
    while inicio.elapsed() < Duration::from_secs(60) {
        if let Some(porta) =
            std::fs::read_to_string(&marca).ok().and_then(|t| t.lines().next().and_then(|l| l.parse().ok()))
        {
            return Ok(Navegador { processo: Some(processo), porta, nome: nome.into(), sem_paginas: None });
        }
        if processo.try_wait()?.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    let _ = processo.kill();
    let _ = processo.wait();
    Err(Erro::novo(
        "navegador",
        format!("O {nome} não respondeu. Feche outras janelas do navegador de coleta e tente de novo."),
    ))
}

fn http(porta: u16, metodo: &str, rota: &str) -> Res<Value> {
    let ag: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(5))).build().into();
    let u = format!("http://127.0.0.1:{porta}{rota}");
    let r = if metodo == "PUT" { ag.put(&u).send_empty() } else { ag.get(&u).call() };
    let t = r.map_err(falha)?.body_mut().read_to_string().map_err(falha)?;
    Ok(serde_json::from_str(&t)?)
}

fn perfil_de(n: &Nucleo, nome: &str) -> PathBuf {
    n.local.join("navegador-coleta").join(nome.replace(' ', "-").to_lowercase())
}

/// Reconhece um navegador de coleta que continuou aberto depois de o aplicativo fechar de forma
/// inesperada. O endereço interno gravado no perfil precisa ser o mesmo informado na porta,
/// para não confundir com outro programa.
fn reconhecer(n: &Nucleo) -> Option<Navegador> {
    instalados().into_iter().find_map(|(nome, _)| {
        let t = std::fs::read_to_string(perfil_de(n, &nome).join("DevToolsActivePort")).ok()?;
        let mut l = t.lines();
        let porta: u16 = l.next()?.trim().parse().ok()?;
        let caminho = l.next()?.trim();
        let v = http(porta, "GET", "/json/version").ok()?;
        let confere = caminho.len() > 1 && v["webSocketDebuggerUrl"].as_str().is_some_and(|w| w.ends_with(caminho));
        confere.then_some(Navegador { processo: None, porta, nome, sem_paginas: None })
    })
}

fn porta_ativa(n: &Nucleo) -> Option<(u16, String)> {
    let mut g = travar(&n.navegador);
    let vivo = g.as_mut().is_some_and(|b| match b.processo.as_mut() {
        Some(p) => matches!(p.try_wait(), Ok(None)),
        None => TcpStream::connect(("127.0.0.1", b.porta)).is_ok(),
    });
    if !vivo {
        *g = reconhecer(n);
    }
    g.as_ref().map(|b| (b.porta, b.nome.clone()))
}

/// Apaga o cache de sessões anteriores, para a página ser carregada do servidor e não de uma cópia antiga.
/// Cookies e acessos salvos ficam em outras pastas e são mantidos.
fn limpar_cache(perfil: &Path) {
    for p in ["Default/Cache", "Default/Code Cache", "Default/Service Worker/CacheStorage"] {
        let _ = std::fs::remove_dir_all(perfil.join(p));
    }
}

/// A resposta é um texto simples, e não JSON.
fn ativar(porta: u16, id: &str) -> Res<()> {
    let u = format!("http://127.0.0.1:{porta}/json/activate/{id}");
    let ag: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(5))).build().into();
    ag.get(&u).call().map_err(falha)?;
    Ok(())
}

fn paginas(porta: u16) -> Res<Vec<Value>> {
    let l = http(porta, "GET", "/json/list")?;
    Ok(l.as_array().into_iter().flatten().filter(|t| t["type"] == "page").cloned().collect())
}

/// Abre a página no navegador de coleta. Se ele já estiver aberto, usa a mesma janela,
/// e uma página já aberta é só trazida para a frente.
pub fn abrir(n: &Nucleo, v: &Value) -> Res<Value> {
    n.exigir()?;
    let a = Args(v);
    let url = url_web(&a.texto("url", "endereço")?)?;
    let _vez = travar(&n.abrindo_navegador);
    if let Some((porta, _)) = porta_ativa(n) {
        if let Some(id) = paginas(porta)?.iter().find(|t| t["url"] == url.as_str()).and_then(|t| t["id"].as_str()) {
            ativar(porta, id)?;
            return estado(n);
        }
        // A URL vai inteira na consulta, codificada para preservar "&" e "#".
        let q: String = url::form_urlencoded::byte_serialize(url.as_bytes()).collect();
        http(porta, "PUT", &format!("/json/new?{}", q.replace('+', "%20")))?;
        return estado(n);
    }
    let l = instalados();
    let escolha = a.opt("navegador");
    let (nome, caminho) = l
        .iter()
        .find(|(x, _)| escolha.as_deref().is_none_or(|e| e == x))
        .ok_or_else(|| Erro::novo("sem_navegador", "Nenhum navegador compatível foi encontrado. Instale o Chrome, Edge, Brave ou Chromium para capturar páginas completas."))?;
    let perfil = perfil_de(n, nome);
    limpar_cache(&perfil);
    let b = iniciar(caminho, nome, &perfil, &url, &[])?;
    *travar(&n.navegador) = Some(b);
    estado(n)
}

pub fn fechar(n: &Nucleo) -> Res<Value> {
    if let Some((porta, _)) = porta_ativa(n) {
        // Pede o encerramento normal, para o navegador salvar cookies e sessões.
        if let Some(ws) =
            http(porta, "GET", "/json/version").ok().and_then(|v| v["webSocketDebuggerUrl"].as_str().map(String::from))
        {
            if let Ok(mut c) = Cdp::conectar(porta, &ws) {
                let _ = c.chamar("Browser.close", json!({}));
            }
        }
        if let Some(b) = travar(&n.navegador).as_mut() {
            let t = Instant::now();
            let mut vivo = || match b.processo.as_mut() {
                Some(p) => matches!(p.try_wait(), Ok(None)),
                None => TcpStream::connect(("127.0.0.1", porta)).is_ok(),
            };
            while t.elapsed() < Duration::from_secs(4) && vivo() {
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
    *travar(&n.navegador) = None;
    Ok(Value::Null)
}

/// Navegadores disponíveis e abas abertas no navegador de coleta.
pub fn estado(n: &Nucleo) -> Res<Value> {
    let l: Vec<String> = instalados().into_iter().map(|x| x.0).collect();
    let Some((porta, nome)) = porta_ativa(n) else {
        return Ok(json!({"aberto": false, "instalados": l, "abas": []}));
    };
    let todas = paginas(porta)?;
    // No macOS, fechar a janela não encerra o navegador, e o ícone fica no Dock. Sem página por
    // alguns segundos, ele é encerrado.
    let ocioso = travar(&n.navegador).as_mut().is_some_and(|b| {
        b.sem_paginas = todas.is_empty().then(|| b.sem_paginas.unwrap_or_else(Instant::now));
        b.sem_paginas.is_some_and(|t| t.elapsed() > Duration::from_secs(4))
    });
    if ocioso {
        fechar(n)?;
        return Ok(json!({"aberto": false, "instalados": l, "abas": []}));
    }
    let abas: Vec<Value> = todas
        .into_iter()
        .filter(|t| t["url"].as_str().is_some_and(|u| u.starts_with("http")))
        .map(|t| json!({"id": t["id"], "titulo": t["title"], "url": t["url"]}))
        .collect();
    Ok(json!({"aberto": true, "nome": nome, "instalados": l, "abas": abas}))
}

struct Cdp {
    ws: WebSocket<TcpStream>,
    seq: u64,
    /// Pedido de interrupção, conferido antes e durante cada comando.
    parar: Option<Arc<AtomicBool>>,
}

fn interrompida() -> Erro {
    Erro::novo("parada", "Captura interrompida. Nada foi salvo.")
}
impl Cdp {
    fn conectar(porta: u16, url: &str) -> Res<Self> {
        let s = TcpStream::connect(("127.0.0.1", porta)).map_err(falha)?;
        s.set_read_timeout(Some(Duration::from_secs(60))).map_err(falha)?;
        s.set_write_timeout(Some(Duration::from_secs(15))).map_err(falha)?;
        let cfg = WebSocketConfig::default().max_message_size(None).max_frame_size(None);
        let (ws, _) = tungstenite::client::client_with_config(url, s, Some(cfg)).map_err(falha)?;
        // Leituras curtas, para atender logo a um pedido de interrupção. O limite total fica em `chamar`.
        ws.get_ref().set_read_timeout(Some(Duration::from_millis(200))).map_err(falha)?;
        Ok(Self { ws, seq: 0, parar: None })
    }
    fn conferir_parada(&self) -> Res<()> {
        match &self.parar {
            Some(p) if p.load(Ordering::SeqCst) => Err(interrompida()),
            _ => Ok(()),
        }
    }
    fn chamar(&mut self, metodo: &str, params: Value) -> Res<Value> {
        self.conferir_parada()?;
        self.seq += 1;
        let id = self.seq;
        let m = json!({"id": id, "method": metodo, "params": params}).to_string();
        self.ws.send(Message::text(m)).map_err(falha)?;
        let inicio = Instant::now();
        loop {
            if inicio.elapsed() > Duration::from_secs(90) {
                return Err(falha(format!("{metodo} demorou demais")));
            }
            let recebida = match self.ws.read() {
                Err(tungstenite::Error::Io(e))
                    if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) =>
                {
                    self.conferir_parada()?;
                    continue;
                }
                r => r.map_err(falha)?,
            };
            if let Message::Text(t) = recebida {
                let mut v: Value = serde_json::from_str(t.as_str())?;
                if v["id"] == id {
                    if let Some(e) = v.get("error") {
                        return Err(falha(format!("{metodo}: {}", e["message"].as_str().unwrap_or("erro"))));
                    }
                    return Ok(v["result"].take());
                }
            }
        }
    }
    fn avaliar(&mut self, js: &str) -> Res<Value> {
        let mut r =
            self.chamar("Runtime.evaluate", json!({"expression": js, "returnByValue": true, "awaitPromise": true}))?;
        if let Some(e) = r.get("exceptionDetails") {
            return Err(falha(e["text"].as_str().unwrap_or("erro de script")));
        }
        Ok(r["result"]["value"].take())
    }
    /// Espera a página terminar de carregar: o mesmo documento, pronto, em duas leituras seguidas.
    /// A aba recém-aberta passa por um documento vazio, que não conta. Páginas que nunca terminam
    /// seguem após o limite, e o estado de carregamento fica nos metadados.
    fn esperar_carregar(&mut self) {
        let inicio = Instant::now();
        let mut anterior = String::new();
        while inicio.elapsed() < Duration::from_secs(15) && self.conferir_parada().is_ok() {
            // Durante a navegação a consulta pode falhar: tenta de novo.
            let atual = self.avaliar(JS_PRONTA).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
            if !atual.is_empty() && atual == anterior {
                return;
            }
            anterior = atual;
            std::thread::sleep(Duration::from_millis(300));
        }
    }
}

/// Identifica o documento quando ele está pronto; vazio enquanto não estiver.
const JS_PRONTA: &str = "document.readyState==='complete'&&document.documentElement&&location.href!=='about:blank'?performance.timeOrigin+' '+location.href:''";

/// Troca o erro técnico de página recarregada no meio da coleta por uma orientação.
fn se_navegou(e: Erro) -> Erro {
    if e.mensagem.contains("context was destroyed") || e.mensagem.contains("Cannot find context") {
        Erro::validacao("A página mudou durante a captura. Espere terminar de carregar e tente de novo.")
    } else {
        e
    }
}

const JS_DADOS: &str = r#"(()=>{
 const nav=performance.getEntriesByType('navigation')[0]||{}, d=document, e=d.scrollingElement||d.documentElement;
 let interna=false;
 for(const x of d.querySelectorAll('*')){
  if(x===e||x===d.body||x===d.documentElement)continue;
  if(x.scrollHeight>x.clientHeight+200&&x.clientHeight>innerHeight*0.5&&x.clientWidth>innerWidth*0.3){
   const o=getComputedStyle(x).overflowY; if(o==='auto'||o==='scroll'){interna=true;break}}}
 return {url:location.href,titulo:d.title,user_agent:navigator.userAgent,idioma:navigator.language,
  fuso:Intl.DateTimeFormat().resolvedOptions().timeZone,tela:{largura:screen.width,altura:screen.height},
  janela:{largura:innerWidth,altura:innerHeight},escala:devicePixelRatio,codificacao:d.characterSet,
  status_http:nav.responseStatus||null,protocolo:nav.nextHopProtocol||null,
  carregada_em:new Date(performance.timeOrigin).toISOString(),estado:d.readyState,rolagem_interna:interna}})()"#;

/// Percorre a página para acionar imagens de carregamento tardio e volta à posição anterior.
/// Guarda amostras do que viu em cada trecho. Se depois elas sumiram, a página descarrega o que sai
/// da tela, como fazem as redes sociais, e precisa ser capturada trecho a trecho.
const JS_ROLAR: &str = r#"(async()=>{window.__lexParar=false;const e=document.scrollingElement||document.documentElement,y0=e.scrollTop,t0=Date.now(),
  limite=Math.max(e.scrollHeight,LIMITE),vistos=new Map(),espera=t=>new Promise(r=>setTimeout(r,t));
 for(let y=0;y<Math.min(e.scrollHeight,limite)&&Date.now()-t0<30000&&!window.__lexParar;y+=innerHeight*0.8){
  window.scrollTo({top:y,behavior:'instant'});await espera(150);
  for(const fx of [.2,.4,.6,.8])for(const fy of [.2,.4,.6,.8]){
   const x=document.elementFromPoint(innerWidth*fx,innerHeight*fy);
   if(x&&x!==document.body&&x!==document.documentElement)vistos.set(x,(x.textContent||'').trim().length)}}
 window.scrollTo({top:y0,behavior:'instant'});await espera(700);
 let sumiram=0;
 for(const [x,n] of vistos)if(!x.isConnected||(x.checkVisibility&&!x.checkVisibility())||(n>0&&!(x.textContent||'').trim()))sumiram++;
 return {limite,descarrega:sumiram>=3}})()"#;

/// Leva a linha `ALVO` da página para logo abaixo das barras fixas do topo, espera o conteúdo do trecho
/// carregar e informa quanto da tela as barras fixas, com a sombra, cobrem em cima e embaixo.
const JS_TRECHO: &str = r#"(async()=>{const e=document.scrollingElement||document.documentElement,alvo=ALVO,H=innerHeight,
  espera=t=>new Promise(r=>setTimeout(r,t)),
  presa=x=>{for(;x&&x!==document.documentElement;x=x.parentElement){const p=getComputedStyle(x).position;
   if(p==='fixed')return true;
   if(p==='sticky'){const r=x.getBoundingClientRect();if(r.top<=1||r.bottom>=H-1)return true}}return false},
  cobre=ponto=>{let n=0;for(;n<H*.4;n++){let k=0;
    for(const f of [.15,.3,.5,.7,.85])if(presa(document.elementFromPoint(innerWidth*f,ponto(n))))k++;
    if(k<4)return n?n+6:0}return 0},
  carregando=()=>{for(const x of document.querySelectorAll('img,[aria-busy=true],[role=progressbar]')){
    const r=x.getBoundingClientRect();if(r.bottom<=0||r.top>=H||r.width<8||r.height<8)continue;
    if(x.tagName!=='IMG'||!x.complete)return true}return false},
  estavel=async()=>{const t0=Date.now();let a='',iguais=0;await espera(250);
   while(Date.now()-t0<6000&&!window.__lexParar){const b=document.getElementsByTagName('*').length+' '+e.scrollHeight;
    iguais=b===a&&!carregando()?iguais+1:0;a=b;if(iguais>=2)return;await espera(150)}};
 let topo=0;
 for(let i=0;i<4&&!window.__lexParar;i++){window.scrollTo({top:Math.max(0,alvo-topo),behavior:'instant'});await estavel();
  const c=e.scrollTop>0?cobre(n=>n+.5):0;if(e.scrollTop+c<=alvo+1||c===topo){topo=c;break}topo=c}
 return {y:e.scrollTop,janela:H,altura:e.scrollHeight,base:cobre(n=>H-n-.5)}})()"#;

struct Pagina {
    dados: Value,
    versao: Value,
    arquivos: Vec<ArquivoCapturado>,
    altura_total: f64,
    altura_capturada: f64,
    mhtml: bool,
    trechos: usize,
}

/// PNG e suas dimensões.
type Imagem = (Vec<u8>, (u32, u32));

/// Junta os trechos, um abaixo do outro, em arquivos de até `ALTURA_PARTE`.
struct Montagem {
    atual: Option<image::RgbaImage>,
    usada: u32,
    prontas: Vec<Imagem>,
}
impl Montagem {
    fn juntar(&mut self, tela: &image::RgbaImage, mut ini: u32, fim: u32) -> Res<()> {
        while ini < fim && self.prontas.len() < MAX_PARTES {
            let folha = self.atual.get_or_insert_with(|| image::RgbaImage::new(tela.width(), ALTURA_PARTE as u32));
            let n = (fim - ini).min(ALTURA_PARTE as u32 - self.usada);
            let faixa = image::imageops::crop_imm(tela, 0, ini, tela.width(), n).to_image();
            image::imageops::replace(folha, &faixa, 0, self.usada as i64);
            self.usada += n;
            ini += n;
            if self.usada == ALTURA_PARTE as u32 {
                self.fechar()?;
            }
        }
        Ok(())
    }
    fn fechar(&mut self) -> Res<()> {
        if let Some(f) = self.atual.take() {
            let f = image::imageops::crop_imm(&f, 0, 0, f.width(), self.usada).to_image();
            self.prontas.push((crate::evidencias::codificar_png(&f)?, f.dimensions()));
            self.usada = 0;
        }
        Ok(())
    }
}

/// Captura a página trecho a trecho, cada um com o conteúdo carregado na tela. As barras fixas
/// aparecem uma vez só. Devolve as imagens, a altura da página, a altura capturada e os trechos.
fn em_trechos(c: &mut Cdp, limite: f64) -> Res<(Vec<Imagem>, f64, f64, usize)> {
    let mut m = Montagem { atual: None, usada: 0, prontas: vec![] };
    let (mut alvo, mut altura, mut trechos) = (0.0f64, f64::MAX, 0);
    while alvo < altura.min(limite) - 1.0 && m.prontas.len() < MAX_PARTES && trechos < 400 {
        let r = c.avaliar(&JS_TRECHO.replace("ALVO", &alvo.to_string())).map_err(se_navegou)?;
        let num = |k: &str| r[k].as_f64().unwrap_or(0.0);
        let (y, janela) = (num("y"), num("janela").max(1.0));
        altura = num("altura");
        let foto = c.chamar("Page.captureScreenshot", json!({"format": "png", "fromSurface": true}))?;
        let bytes = B64.decode(foto["data"].as_str().unwrap_or("")).map_err(falha)?;
        let tela = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)?.into_rgba8();
        let escala = tela.height() as f64 / janela;
        let ultimo = y + janela >= altura - 1.0;
        let visivel = if ultimo { janela } else { janela - num("base") };
        let fim_css = visivel.min(altura.min(limite) - y);
        let px = |v: f64| ((v * escala).round().max(0.0) as u32).min(tela.height());
        let (ini, fim) = (px(alvo - y), px(fim_css));
        if fim <= ini {
            break;
        }
        m.juntar(&tela, ini, fim)?;
        alvo = y + fim as f64 / escala;
        trechos += 1;
    }
    m.fechar()?;
    if m.prontas.is_empty() {
        return Err(falha("a página não informou suas dimensões"));
    }
    Ok((m.prontas, altura, alvo.min(altura), trechos))
}

fn nome_original(i: usize, total: usize) -> String {
    if total > 1 {
        format!("original-parte-{:02}.png", i + 1)
    } else {
        "original.png".into()
    }
}

fn coletar(porta: u16, aba: &str, completa: bool, rolar: bool, parar: &Arc<AtomicBool>) -> Res<Pagina> {
    let lista = http(porta, "GET", "/json/list")?;
    let ws = lista
        .as_array()
        .and_then(|l| l.iter().find(|t| t["id"] == aba))
        .and_then(|t| t["webSocketDebuggerUrl"].as_str())
        .ok_or_else(|| Erro::validacao("A aba escolhida foi fechada. Atualize a lista."))?
        .to_string();
    let mut c = Cdp::conectar(porta, &ws)?;
    c.parar = Some(parar.clone());
    let r = coletar_da_aba(&mut c, completa, rolar).and_then(|p| c.conferir_parada().map(|_| p));
    if r.is_err() {
        // Deixa a página como estava: a rolagem para e a barra volta.
        c.parar = None;
        let _ = c.avaliar("window.__lexParar=true");
        let _ = c.chamar("Emulation.setScrollbarsHidden", json!({"hidden": false}));
    }
    r
}

fn coletar_da_aba(c: &mut Cdp, completa: bool, rolar: bool) -> Res<Pagina> {
    c.chamar("Page.enable", json!({}))?;
    c.chamar("Page.bringToFront", json!({}))?;
    c.esperar_carregar();
    let (mut limite, mut descarrega) = (f64::MAX, false);
    if completa && rolar {
        // A barra de rolagem apareceria em cada trecho. Ela some antes de rolar, porque a largura da página
        // muda junto e os trechos precisam ficar alinhados.
        let _ = c.chamar("Emulation.setScrollbarsHidden", json!({"hidden": true}));
        let r = c.avaliar(&JS_ROLAR.replace("LIMITE", &LIMITE_ROLAGEM.to_string())).map_err(se_navegou)?;
        limite = r["limite"].as_f64().unwrap_or(f64::MAX);
        descarrega = r["descarrega"] == true;
    }
    let dados = c.avaliar(JS_DADOS).map_err(se_navegou)?;
    let versao = c.chamar("Browser.getVersion", json!({}))?;
    let m = c.chamar("Page.getLayoutMetrics", json!({}))?;
    let (caixa, vista) = (&m["cssContentSize"], &m["cssVisualViewport"]);
    let escala = dados["escala"].as_f64().unwrap_or(1.0).max(0.1);
    let (x, y0, larg, alt) = if completa {
        (0.0, 0.0, caixa["width"].as_f64().unwrap_or(0.0), caixa["height"].as_f64().unwrap_or(0.0))
    } else {
        (
            vista["pageX"].as_f64().unwrap_or(0.0),
            vista["pageY"].as_f64().unwrap_or(0.0),
            vista["clientWidth"].as_f64().unwrap_or(0.0),
            vista["clientHeight"].as_f64().unwrap_or(0.0),
        )
    };
    if larg < 1.0 || alt < 1.0 {
        return Err(falha("a página não informou suas dimensões"));
    }
    let mut arquivos = vec![];
    let (mut total, mut capturada, mut trechos) = (alt, 0.0, 0);
    if descarrega {
        let (imagens, t, f, k) = em_trechos(c, limite)?;
        (total, capturada, trechos) = (t, f, k);
        let n = imagens.len();
        for (i, (bytes, dim)) in imagens.into_iter().enumerate() {
            arquivos.push(ArquivoCapturado { nome: nome_original(i, n), formato: "png", bytes, dimensao: Some(dim) });
        }
    } else {
        let alt = alt.min(limite);
        let passo = (ALTURA_PARTE / escala).floor();
        let partes = ((alt / passo).ceil() as usize).clamp(1, MAX_PARTES);
        for i in 0..partes {
            let y = i as f64 * passo;
            let h = passo.min(alt - y);
            let r = c.chamar(
                "Page.captureScreenshot",
                json!({"format": "png", "captureBeyondViewport": true, "fromSurface": true,
                "clip": {"x": x, "y": y0 + y, "width": larg, "height": h, "scale": 1}}),
            )?;
            let bytes = B64.decode(r["data"].as_str().unwrap_or("")).map_err(falha)?;
            let dim = image::ImageReader::with_format(std::io::Cursor::new(&bytes), image::ImageFormat::Png)
                .into_dimensions()?;
            arquivos.push(ArquivoCapturado {
                nome: nome_original(i, partes),
                formato: "png",
                bytes,
                dimensao: Some(dim),
            });
            capturada += h;
        }
    }
    let _ = c.chamar("Emulation.setScrollbarsHidden", json!({"hidden": false}));
    let mhtml = c
        .chamar("Page.captureSnapshot", json!({"format": "mhtml"}))
        .ok()
        .and_then(|r| r["data"].as_str().map(|s| s.as_bytes().to_vec()));
    let tem = mhtml.is_some();
    if let Some(bytes) = mhtml {
        arquivos.push(ArquivoCapturado { nome: "pagina.mhtml".into(), formato: "mhtml", bytes, dimensao: None });
    }
    Ok(Pagina { dados, versao, arquivos, altura_total: total, altura_capturada: capturada, mhtml: tem, trechos })
}

/// Interrompe a captura de página em andamento. Nada é gravado antes de a coleta terminar.
pub fn parar(n: &Nucleo) -> Res<Value> {
    n.exigir()?;
    n.parar_captura.store(true, Ordering::SeqCst);
    Ok(Value::Null)
}

pub fn capturar(n: &Nucleo, v: &Value) -> Res<Value> {
    n.parar_captura.store(false, Ordering::SeqCst);
    let s = preparar_captura(n, v)?;
    let a = Args(v);
    let (porta, nome) =
        porta_ativa(n).ok_or_else(|| Erro::validacao("Abra a página no navegador de coleta antes de capturar."))?;
    let completa = !a.logico("somente_visivel");
    let h = consultar_ip_se_permitido(n)?;
    let momento = Utc::now();
    let p = coletar(porta, &a.texto("aba", "aba")?, completa, !a.logico("sem_rolagem"), &n.parar_captura)?;
    let fim = Utc::now();
    let d = p.dados;
    let mut nao: Vec<(&'static str, String)> = vec![];
    if d["status_http"].is_null() {
        nao.push(("Código de resposta HTTP", "O navegador não informou o código de resposta da página.".into()));
    }
    if !p.mhtml {
        nao.push(("Cópia do código da página (MHTML)", "O navegador não conseguiu gerar a cópia.".into()));
    }
    if p.altura_capturada < p.altura_total - 1.0 {
        nao.push((
            "Trecho final da página",
            format!(
                "A página chegou a {:.0} px de altura, e foram capturados os primeiros {:.0} px. Páginas que carregam mais conteúdo ao rolar não têm fim definido. Para registrar o restante, abra cada publicação e capture-a em separado.",
                p.altura_total, p.altura_capturada
            ),
        ));
    }
    if d["rolagem_interna"] == true {
        nao.push((
            "Conteúdo de painéis com rolagem própria",
            "A página tem painel interno com rolagem. Só o trecho visível do painel aparece na imagem.".into(),
        ));
    }
    if d["estado"] != "complete" {
        nao.push(("Carregamento completo", "A página ainda estava carregando no momento da captura.".into()));
    }
    let url = d["url"].as_str().unwrap_or_default().to_string();
    let titulo = d["titulo"].as_str().filter(|t| !t.trim().is_empty()).map(|t| (t.to_string(), "navegador"));
    let tela = &d["tela"];
    let ip = aguardar_ip(h);
    if n.parar_captura.load(Ordering::SeqCst) {
        return Err(interrompida());
    }
    let produto = p.versao["product"].as_str().unwrap_or("").to_string();
    registrar(
        n,
        &s,
        Captura {
            tipo: if completa { "pagina" } else { "pagina_visivel" },
            momento,
            arquivos: p.arquivos,
            url: Some((url, "navegador")),
            titulo,
            ip,
            resolucao: Some(format!("{}×{} (escala {})", tela["largura"], tela["altura"], d["escala"])),
            navegador: Some(json!({"nome": nome, "versao": produto.split('/').nth(1), "produto": produto,
            "user_agent": d["user_agent"], "idioma": d["idioma"], "perfil": "perfil exclusivo do navegador de coleta"})),
            detalhes: json!({"trechos": p.trechos, "metodo": if p.trechos > 0 {"Página rolada e fotografada trecho a trecho no navegador de coleta, porque ela descarrega o conteúdo que sai da tela. O aplicativo juntou os trechos na ordem, sem repetir barras fixas (Chrome DevTools Protocol)"} else if completa {"Página inteira, renderizada pelo navegador de coleta (Chrome DevTools Protocol)"} else {"Parte visível da página no navegador de coleta (Chrome DevTools Protocol)"},
            "inicio": crate::util::iso(momento), "fim": crate::util::iso(fim), "pagina": d,
            "altura_total_css": p.altura_total, "altura_capturada_css": p.altura_capturada}),
            nao_coletados: nao,
        },
        v,
    )
}

/// Uso em testes: navegador sem janela.
#[doc(hidden)]
pub fn abrir_para_teste(n: &Nucleo, url: &str) -> Res<bool> {
    let Some((nome, p)) = instalados().into_iter().next() else { return Ok(false) };
    let b =
        iniciar(&p, &nome, &perfil_de(n, &nome), url, &["--headless=new", "--window-size=1200,800", "--no-sandbox"])?;
    *travar(&n.navegador) = Some(b);
    Ok(true)
}

#[cfg(test)]
mod testes {
    #[test]
    fn limpa_cache_e_preserva_acessos() {
        let d = tempfile::tempdir().unwrap();
        let padrao = d.path().join("Default");
        std::fs::create_dir_all(padrao.join("Cache/Cache_Data")).unwrap();
        std::fs::write(padrao.join("Cache/Cache_Data/x"), b"antigo").unwrap();
        std::fs::write(padrao.join("Cookies"), b"acesso").unwrap();
        super::limpar_cache(d.path());
        assert!(!padrao.join("Cache").exists() && padrao.join("Cookies").exists());
    }
}
