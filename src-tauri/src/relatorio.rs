//! Relatórios em PDF/A-2b, compostos localmente com Typst.
use crate::{
    banco::atividade,
    erro::{Erro, Res},
    escritorio::{COR_PRIMARIA, COR_SECUNDARIA},
    evidencias::{self, anexar, arquivos_de, codificar_png, NovoArquivo},
    nucleo::{Args, Nucleo},
    util::*,
};
use chrono::{DateTime, Local};
use rusqlite::OptionalExtension;
use serde_json::{json, Value};
use std::{collections::HashMap, path::Path, sync::OnceLock};
use typst::{
    diag::{FileError, FileResult},
    foundations::{Bytes, Datetime, Duration, Smart},
    syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot},
    text::{Font, FontBook},
    utils::LazyHash,
    Library, LibraryExt, World,
};
use typst_layout::PagedDocument;

const MODELO: &str = include_str!("../recursos/relatorio.typ");
const FONTES: [&[u8]; 4] = [
    include_bytes!("../recursos/fontes/IBMPlexSans-Regular.ttf"),
    include_bytes!("../recursos/fontes/IBMPlexSans-SemiBold.ttf"),
    include_bytes!("../recursos/fontes/IBMPlexSerif-SemiBold.ttf"),
    include_bytes!("../recursos/fontes/IBMPlexMono-Regular.ttf"),
];
/// Altura máxima da imagem em relação à largura, para caber legível em uma página A4.
const PROPORCAO: f64 = 1.3;

/// Mundo fechado: o modelo só enxerga os arquivos colocados aqui. Sem disco e sem rede.
struct Mundo {
    biblioteca: LazyHash<Library>,
    livro: LazyHash<FontBook>,
    fontes: Vec<Font>,
    principal: Source,
    arquivos: HashMap<String, Bytes>,
}

impl World for Mundo {
    fn library(&self) -> &LazyHash<Library> {
        &self.biblioteca
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.livro
    }
    fn main(&self) -> FileId {
        self.principal.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.principal.id() {
            Ok(self.principal.clone())
        } else {
            Err(FileError::AccessDenied)
        }
    }
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.arquivos.get(id.get().vpath().get_without_slash()).cloned().ok_or(FileError::AccessDenied)
    }
    fn font(&self, i: usize) -> Option<Font> {
        self.fontes.get(i).cloned()
    }
    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

fn compor(dados: &Value, mut arquivos: HashMap<String, Bytes>) -> Res<Vec<u8>> {
    static F: OnceLock<Vec<Font>> = OnceLock::new();
    let fontes = F.get_or_init(|| FONTES.iter().flat_map(|f| Font::iter(Bytes::new(*f))).collect()).clone();
    arquivos.insert("dados.json".into(), Bytes::new(serde_json::to_vec(dados)?));
    let vp = VirtualPath::new("relatorio.typ").map_err(|_| Erro::interno("Caminho do modelo."))?;
    let mundo = Mundo {
        biblioteca: LazyHash::new(Library::default()),
        livro: LazyHash::new(FontBook::from_fonts(&fontes)),
        fontes,
        principal: Source::new(FileId::new(RootedPath::new(VirtualRoot::Project, vp)), MODELO.into()),
        arquivos,
    };
    let erro = |l: &[typst::diag::SourceDiagnostic]| {
        Erro::novo(
            "relatorio",
            format!(
                "Falha ao compor o PDF: {}",
                l.iter().map(|d| d.message.to_string()).collect::<Vec<_>>().join("; ")
            ),
        )
    };
    let doc: PagedDocument = typst::compile(&mundo).output.map_err(|e| erro(&e))?;
    let agora = chrono::Utc::now();
    use chrono::{Datelike, Timelike};
    let op = typst_pdf::PdfOptions {
        ident: Smart::Auto,
        creator: Smart::Custom(Some(format!("Lex Evidencia {}", env!("CARGO_PKG_VERSION")))),
        timestamp: Datetime::from_ymd_hms(
            agora.year(),
            agora.month() as u8,
            agora.day() as u8,
            agora.hour() as u8,
            agora.minute() as u8,
            agora.second() as u8,
        )
        .map(typst_pdf::Timestamp::new_utc),
        standards: typst_pdf::PdfStandards::new(&[typst_pdf::PdfStandard::A_2b])
            .map_err(|_| Erro::interno("Padrão PDF/A."))?,
        ..Default::default()
    };
    let r = typst_pdf::pdf(&doc, &op).map_err(|e| erro(&e));
    typst::comemo::evict(2);
    r
}

pub fn tipo_legivel(t: &str) -> &'static str {
    match t {
        "pagina" => "Página completa",
        "pagina_visivel" => "Parte visível da página",
        "tela" => "Tela inteira",
        "janela" => "Janela",
        "area" => "Área selecionada",
        _ => "Captura",
    }
}

fn data(s: &str) -> String {
    DateTime::parse_from_rfc3339(s).map(|d| d.format("%d/%m/%Y às %H:%M:%S").to_string()).unwrap_or_else(|_| s.into())
}
fn data_local(s: &str) -> String {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Local).format("%d/%m/%Y às %H:%M:%S (UTC%:z)").to_string())
        .unwrap_or_else(|_| s.into())
}
fn bytes_legivel(b: i64) -> String {
    if b < 1 << 20 {
        format!("{:.1} KB", b as f64 / 1024.0).replace('.', ",")
    } else {
        format!("{:.1} MB", b as f64 / 1048576.0).replace('.', ",")
    }
}

fn procedimento(m: &Value) -> Vec<String> {
    let t = m["tipo"].as_str().unwrap_or("");
    let mut v =
        vec!["O profissional identificado neste relatório entrou no aplicativo com sua conta e autorizou a captura."
            .to_string()];
    v.push(match t {
        "pagina" => "A página foi aberta em um navegador com perfil exclusivo de coleta. O aplicativo leu o endereço e o título diretamente do navegador e registrou a página inteira, inclusive a parte fora da área visível.".into(),
        "pagina_visivel" => "A página foi aberta em um navegador com perfil exclusivo de coleta. O aplicativo leu o endereço e o título diretamente do navegador e registrou a parte visível.".into(),
        "janela" => "O sistema operacional forneceu a imagem da janela escolhida pelo profissional.".into(),
        "area" => "O sistema operacional forneceu a imagem da tela no momento indicado. O profissional selecionou uma área, recortada sem perda de qualidade.".into(),
        _ => "O sistema operacional forneceu a imagem da tela inteira.".into(),
    });
    if m["origem"]["url"]["origem"] == "informada pelo usuário" {
        v.push(
            "A URL foi digitada pelo profissional, porque este modo de captura não tem acesso ao endereço da página."
                .into(),
        );
    }
    if m["conexao"]["ip_publico"]["situacao"] == "obtido" {
        v.push("O IP público da conexão foi consultado em serviço externo durante a captura.".into());
    }
    v.push("Cada arquivo foi gravado sem alteração, relido do disco e conferido com o seu hash SHA-256.".into());
    v.push("Os dados técnicos foram gravados em metadados.json, também protegido por hash. Observações posteriores ficam separadas e não modificam os originais.".into());
    v
}

const LIMITACOES: [&str; 5] = [
    "A data e o horário vêm do relógio do computador usado na captura. Não há carimbo do tempo emitido por autoridade certificadora.",
    "O hash SHA-256 permite verificar se o arquivo mudou depois da captura. Ele não comprova, sozinho, a autoria nem a veracidade do conteúdo exibido.",
    "O conteúdo de páginas da internet pode variar conforme o usuário conectado, a localização, o dispositivo e o momento do acesso.",
    "A imagem reproduzida neste documento serve para leitura. Para exame técnico, use os arquivos originais identificados pelos hashes.",
    "Este relatório documenta a coleta e não substitui ata notarial nem perícia, quando exigidas.",
];

struct Item {
    dados: Value,
    imagens: Vec<(String, Vec<u8>)>,
}

fn preparar(n: &Nucleo, id: &str, seq: usize) -> Res<Item> {
    let ver = evidencias::verificar(n, id)?;
    let e = evidencias::detalhe(n, id)?;
    let m = &e["metadados"];
    let t = |v: &Value| v.as_str().unwrap_or("").to_string();
    let com_origem = |v: &Value| if v.is_null() { String::new() } else { t(&v["valor"]) };
    let resp = &m["responsavel"];
    let ip = &m["conexao"]["ip_publico"];
    let serv = &m["conexao"]["servidor_do_dominio"];
    let nav = &m["navegador"];
    let so = &m["dispositivo"]["sistema"];
    let mut imagens = vec![];
    let mut lista = vec![];
    for r in arquivos_de(n, id)?.iter().filter(|r| r.categoria == "original" && r.formato == "png") {
        let Ok(bytes) = std::fs::read(&r.caminho) else { continue };
        let Ok(img) = image::load_from_memory(&bytes) else { continue };
        let (w, h) = (img.width(), img.height());
        let parte = ((w as f64 * PROPORCAO) as u32).max(1);
        if h <= parte {
            let nome = format!("img-{seq}-{}.png", imagens.len());
            lista.push(json!({"arquivo": format!("/{nome}"), "largura": w, "legenda": format!("{} ({w} × {h} pixels)", r.nome)}));
            imagens.push((nome, bytes));
        } else {
            let total = h.div_ceil(parte);
            let img = img.into_rgba8();
            for i in 0..total {
                let y = i * parte;
                let c = image::imageops::crop_imm(&img, 0, y, w, parte.min(h - y)).to_image();
                let nome = format!("img-{seq}-{}.png", imagens.len());
                lista.push(json!({"arquivo": format!("/{nome}"), "largura": w,
                    "legenda": format!("{} ({w} × {h} pixels), dividida para impressão: parte {} de {total}", r.nome, i + 1)}));
                imagens.push((nome, codificar_png(&c)?));
            }
        }
    }
    let arqs = |originais: bool| -> Vec<Value> {
        e["arquivos"].as_array().into_iter().flatten()
            .filter(|a| if originais { a["categoria"] == "original" } else { a["categoria"] == "derivado" || a["categoria"] == "documento" })
            .map(|a| {
                let dim = match (a["largura"].as_i64(), a["altura"].as_i64()) { (Some(l), Some(h)) => format!(" · {l} × {h} pixels"), _ => String::new() };
                let cat = if originais { String::new() } else if a["categoria"] == "derivado" { " · versão anotada".into() } else { " · documento anexo".into() };
                json!({"nome": a["nome"], "sha256": a["sha256"],
                    "info": format!("{} · {}{dim}{cat}", t(&a["formato"]).to_uppercase(), bytes_legivel(a["tamanho"].as_i64().unwrap_or(0)))})
            }).collect()
    };
    let url_rotulo = if m["origem"]["url"]["origem"] == "informada pelo usuário" { "URL (informada)" } else { "URL" };
    let registro = format!("{} {}/{}", t(&resp["orgao"]), t(&resp["registro"]), t(&resp["uf"]));
    let dados = json!({
        "id": id, "tipo": tipo_legivel(&t(&m["tipo"])), "descricao": e["descricao"], "observacoes": e["observacoes"],
        "integridade": {"integra": ver["integra"], "quando": data_local(&t(&ver["quando"])), "detalhe": ver["detalhe"]},
        "conteudo": [
            ["Título", com_origem(&m["origem"]["titulo"])],
            [url_rotulo, com_origem(&m["origem"]["url"]), "longo"],
            ["Domínio", t(&m["origem"]["dominio"])],
            ["Data e horário", data(&t(&m["momento"]["local"]))],
            ["Fuso horário", format!("{} (UTC{})", m["momento"]["fuso"].as_str().unwrap_or("nome não informado"), t(&m["momento"]["deslocamento_utc"]))],
            ["Horário em UTC", data(&t(&m["momento"]["utc"]))],
            ["Cliente", e["cliente"].as_str().filter(|x| !x.is_empty()).unwrap_or("Não informado")],
            ["Processo judicial", e["processo"].as_str().filter(|x| !x.is_empty()).unwrap_or("Não informado")],
        ],
        "responsavel": [
            ["Nome", t(&resp["nome"])], ["Profissão", t(&resp["profissao"])], ["Registro profissional", registro],
            ["CPF (parcial)", t(&resp["cpf_mascarado"])],
        ],
        "conexao": [
            ["IP público da conexão", t(&ip["endereco"]), "mono"],
            ["Consulta do IP", if ip["situacao"] == "obtido" { format!("{}, em {}", t(&ip["servico"]), data_local(&t(&ip["consultado_em"]))) } else { t(&ip["motivo"]) }],
            ["Servidor do domínio", serv["enderecos"].as_array().map(|l| l.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default(), "longo"],
        ],
        "equipamento": [
            ["Sistema operacional", format!("{} {} ({})", t(&so["nome"]), t(&so["versao"]), t(&so["arquitetura"]))],
            ["Resolução da tela", t(&m["dispositivo"]["resolucao_tela"])],
            ["Navegador", if nav.is_null() { String::new() } else { format!("{} {}", t(&nav["nome"]), t(&nav["versao"])) }],
            ["Identificação do navegador", t(&nav["user_agent"]), "longo"],
            ["Aplicativo", format!("Lex Evidencia {}", t(&m["aplicativo"]["versao"]))],
        ],
        "originais": arqs(true), "derivados": arqs(false), "metadados_sha256": e["metadados_sha256"],
        "procedimento": procedimento(m), "nao_coletados": m["nao_coletados"], "imagens": lista,
        "assinatura": {"nome": resp["nome"], "registro": format!("{} · {registro}", t(&resp["profissao"]))},
    });
    Ok(Item { dados, imagens })
}

fn montar(n: &Nucleo, ids: &[String]) -> Res<Vec<u8>> {
    let s = n.exigir()?;
    let esc = n.bd().query_row(
        "SELECT nome,cnpj,endereco,telefone,email,site,cor_primaria,cor_secundaria,logo,logo_formato FROM escritorio", [],
        |r| Ok((json!({"nome": r.get::<_,String>(0)?, "cnpj": cnpj_formatado(&r.get::<_,String>(1)?), "endereco": r.get::<_,String>(2)?,
            "telefone": r.get::<_,String>(3)?, "email": r.get::<_,String>(4)?, "site": r.get::<_,String>(5)?,
            "cor_primaria": r.get::<_,String>(6)?, "cor_secundaria": r.get::<_,String>(7)?}),
            r.get::<_, Option<Vec<u8>>>(8)?, r.get::<_, Option<String>>(9)?)),
    ).optional()?;
    let (esc, logo, fmt) = esc.unwrap_or_else(|| (
        json!({"nome": "Escritório não cadastrado", "cnpj": "", "endereco": "", "telefone": "", "email": "", "site": "",
            "cor_primaria": COR_PRIMARIA, "cor_secundaria": COR_SECUNDARIA}), None, None));
    let mut arquivos = HashMap::new();
    let mut caminho_logo = Value::Null;
    if let (Some(l), Some(f)) = (logo, fmt) {
        let nome = format!("logo.{}", if f == "jpeg" { "jpg" } else { &f });
        caminho_logo = format!("/{nome}").into();
        arquivos.insert(nome, Bytes::new(l));
    }
    let mut itens = vec![];
    for (i, id) in ids.iter().enumerate() {
        let it = preparar(n, id, i)?;
        itens.push(it.dados);
        arquivos.extend(it.imagens.into_iter().map(|(k, b)| (k, Bytes::new(b))));
    }
    let titulo = if ids.len() == 1 {
        format!("Relatório de evidência digital {}", ids[0])
    } else {
        format!("Relatório de {} evidências digitais", ids.len())
    };
    compor(
        &json!({"titulo": titulo, "emitido_por": s.nome, "emitido_em": Local::now().format("%d/%m/%Y às %H:%M").to_string(),
        "versao": env!("CARGO_PKG_VERSION"), "escritorio": esc, "logo": caminho_logo, "evidencias": itens, "limitacoes": LIMITACOES}),
        arquivos,
    )
}

/// Gera um relatório por evidência ou um PDF consolidado. `pasta` recebe uma cópia, se informada.
pub fn gerar(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let ids = a.lista("ids");
    if ids.is_empty() {
        return Err(Erro::validacao("Selecione ao menos uma evidência."));
    }
    for id in &ids {
        evidencias::acesso(n, &s, id)?;
    }
    let pasta = a.opt("pasta");
    let carimbo = Local::now().format("%Y%m%d-%H%M%S%3f").to_string();
    let copiar = |nome: &str, b: &[u8]| -> Res<()> {
        if let Some(p) = &pasta {
            gravar_novo(&Path::new(p).join(nome), b)?;
        }
        Ok(())
    };
    let mut saida = vec![];
    if a.logico("consolidado") && ids.len() > 1 {
        if ids.len() > 60 {
            return Err(Erro::validacao(
                "O PDF único aceita até 60 evidências. Gere um PDF por evidência ou reduza a seleção.",
            ));
        }
        let pdf = montar(n, &ids)?;
        let nome = format!("relatorio-consolidado-{carimbo}.pdf");
        let raiz = crate::armazenamento::raiz_ativa(&n.bd())?;
        let d = raiz.exigir()?.join("RELATORIOS/CONSOLIDADOS");
        std::fs::create_dir_all(&d)?;
        let h = gravar_novo(&d.join(&nome), &pdf)?;
        copiar(&nome, &pdf)?;
        atividade(
            &n.bd(),
            s.autor(),
            "relatorio.consolidado",
            &nome,
            &format!("{} evidências. SHA-256 {h}", ids.len()),
        )?;
        saida.push(json!({"nome": nome, "caminho": d.join(&nome), "sha256": h}));
    } else {
        for id in &ids {
            let pdf = montar(n, std::slice::from_ref(id))?;
            let nome = format!("relatorio-{id}-{carimbo}.pdf");
            let r = anexar(
                n,
                &s,
                id,
                NovoArquivo {
                    categoria: "relatorio",
                    pasta: "RELATORIOS",
                    nome: nome.clone(),
                    formato: "pdf".into(),
                    bytes: &pdf,
                    dimensao: None,
                    origem: None,
                    descricao: "Relatório em PDF".into(),
                },
            )?;
            copiar(&nome, &pdf)?;
            saida.push(r);
        }
    }
    Ok(json!({"arquivos": saida, "pasta": pasta}))
}

/// Relatórios individuais já emitidos.
pub fn listar(n: &Nucleo) -> Res<Value> {
    let s = n.exigir()?;
    let c = n.bd();
    let mut st = c.prepare(
        "SELECT a.id,a.nome,a.tamanho,a.sha256,a.criado_em,e.id,e.titulo FROM arquivos a JOIN evidencias e ON e.id=a.evidencia_id
         WHERE a.categoria='relatorio' AND e.excluida_em IS NULL AND (?1 OR e.usuario_id=?2) ORDER BY a.criado_em DESC LIMIT 300")?;
    let l = st.query_map(rusqlite::params![s.admin, s.id], |r| {
        Ok(json!({"id": r.get::<_,String>(0)?, "nome": r.get::<_,String>(1)?, "tamanho": r.get::<_,i64>(2)?, "sha256": r.get::<_,String>(3)?,
            "criado_em": r.get::<_,String>(4)?, "evidencia": r.get::<_,String>(5)?, "titulo": r.get::<_,Option<String>>(6)?}))
    })?.collect::<Result<Vec<_>, _>>()?;
    Ok(l.into())
}
