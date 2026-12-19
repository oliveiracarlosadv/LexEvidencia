//! Relatórios em PDF/A-2b, compostos localmente com Typst.
use crate::{
    banco::{atividade, config},
    erro::{Erro, Res},
    escritorio::{CHAVE_OAB, COR_PRIMARIA, COR_SECUNDARIA},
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
/// Altura máxima de uma ampliação em relação à largura, para ocupar no máximo uma página.
const PROPORCAO: f64 = 1.25;
/// Acima desta proporção, a captura inteira em uma página fica pequena demais para ler.
const PROPORCAO_LEGIVEL: f64 = 2.5;

/// Divide em faixas `(início, altura)`, sem perder nem repetir linhas, e informa se cada uma tem conteúdo.
/// O corte prefere o espaço de cor única que atravessa a página, como o que separa duas publicações.
/// Na falta dele, usa o maior espaço vazio, para não atravessar texto nem foto.
fn faixas(img: &image::RgbaImage) -> Vec<(u32, u32, bool)> {
    let (w, h) = img.dimensions();
    // Linha igual à de cima, coluna a coluna: espaço entre blocos, mesmo com margens coloridas.
    let vazia: Vec<bool> = (0..h)
        .map(|y| {
            y == 0
                || (0..w).all(|x| {
                    let (a, b) = (img.get_pixel(x, y).0, img.get_pixel(x, y - 1).0);
                    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 6)
                })
        })
        .collect();
    let proximas = |a: [u8; 4], b: [u8; 4]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 6);
    // Quanto da largura, em décimos, é ocupado pela maior sequência de uma cor só.
    let lisura: Vec<u32> = (0..h)
        .map(|y| {
            let (mut maior, mut ini) = (0, 0);
            for x in 1..=w {
                if x == w || !proximas(img.get_pixel(x, y).0, img.get_pixel(ini, y).0) {
                    maior = maior.max(x - ini);
                    ini = x;
                }
            }
            maior * 10 / w
        })
        .collect();
    let max = ((w as f64 * PROPORCAO) as u32).max(1);
    let mut v = vec![];
    let mut y = 0;
    while y < h {
        let mut alt = max.min(h - y);
        if y + alt < h {
            let (mut melhor, mut seguidas) = ((0, 0, 0), 0);
            for c in max / 2..max {
                let l = (y + c) as usize;
                let continua = vazia[l] && lisura[l] == lisura[l - 1];
                seguidas = if continua { seguidas + 1 } else { 0 };
                // Espaços de poucas linhas podem ser bordas e só servem se não houver outro.
                let nota = if seguidas >= 6 { lisura[l] + 1 } else { 0 };
                if seguidas > 1 && (nota, seguidas) >= (melhor.0, melhor.1) {
                    melhor = (nota, seguidas, c);
                }
            }
            if melhor.1 > 1 {
                alt = (melhor.2 - melhor.1 / 2).max(1);
            }
        }
        // Poucas linhas diferentes são só contornos de espaços ainda não carregados. A comparação com a
        // primeira linha pega fotos de transição suave, em que cada linha quase repete a anterior.
        let difere = |l: u32| {
            let n = (0..w).filter(|x| !proximas(img.get_pixel(*x, l).0, img.get_pixel(*x, y).0)).count();
            n > w as usize / 50
        };
        let conteudo = vazia[y as usize..(y + alt) as usize].iter().filter(|x| !**x).count() > 8
            || (y..y + alt).filter(|l| difere(*l)).count() > 8;
        v.push((y, alt, conteudo));
        y += alt;
    }
    v
}

/// PNG, largura e altura.
type Ampliacao = (Vec<u8>, u32, u32);

/// Ampliações legíveis de uma captura comprida, na ordem. A sobra de um arquivo continua no seguinte.
fn ampliar(partes: &[(std::path::PathBuf, u32, u32)]) -> Res<(Vec<Ampliacao>, usize)> {
    let (mut v, mut omitidas) = (vec![], 0);
    let mut sobra: Option<image::RgbaImage> = None;
    for (i, (caminho, ..)) in partes.iter().enumerate() {
        let mut img = image::open(caminho)?.into_rgba8();
        if let Some(s) = sobra.take() {
            let mut j = image::RgbaImage::new(img.width().max(s.width()), s.height() + img.height());
            image::imageops::replace(&mut j, &s, 0, 0);
            image::imageops::replace(&mut j, &img, 0, s.height() as i64);
            img = j;
        }
        let f = faixas(&img);
        let total = f.len();
        for (k, (y, alt, conteudo)) in f.into_iter().enumerate() {
            let recorte = || image::imageops::crop_imm(&img, 0, y, img.width(), alt).to_image();
            if k + 1 == total && i + 1 < partes.len() {
                sobra = Some(recorte());
            } else if conteudo {
                v.push((codificar_png(&recorte())?, img.width(), alt));
            } else {
                omitidas += 1;
            }
        }
    }
    Ok((v, omitidas))
}

/// Altura da imagem única de uma página gravada em partes. Dá mais de 500 pontos por polegada no A4.
const ALTURA_REUNIDA: u32 = 5_000;

/// Reúne as partes de uma página muito longa em uma só imagem, reduzida para caber inteira no relatório.
/// Abre uma parte por vez, para não ocupar memória demais. Os originais não são tocados.
fn reunir(partes: &[(std::path::PathBuf, u32, u32)]) -> Res<Vec<u8>> {
    let largura = partes.iter().map(|p| p.1).max().unwrap_or(1);
    let total: u64 = partes.iter().map(|p| p.2 as u64).sum();
    let escala = (ALTURA_REUNIDA as f64 / total as f64).min(1.0);
    let px = |v: f64| (v * escala).round() as u32;
    let mut tudo =
        image::RgbaImage::from_pixel(px(largura as f64).max(1), px(total as f64).max(1), image::Rgba([255; 4]));
    let mut y = 0u64;
    for (caminho, w, h) in partes {
        let (ini, fim) = (px(y as f64), px((y + *h as u64) as f64));
        let img = image::open(caminho)?.into_rgba8();
        let r = image::imageops::resize(
            &img,
            px(*w as f64).max(1),
            (fim - ini).max(1),
            image::imageops::FilterType::Triangle,
        );
        image::imageops::replace(&mut tudo, &r, 0, ini as i64);
        y += *h as u64;
    }
    codificar_png(&tudo)
}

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
    let mut v = vec!["O profissional identificado neste relatório autorizou a captura no aplicativo.".to_string()];
    v.push(match t {
        "pagina" => "A página foi aberta em um navegador com perfil exclusivo de coleta. O aplicativo leu o endereço e o título diretamente do navegador e registrou a página inteira, inclusive a parte fora da área visível.".into(),
        "pagina_visivel" => "A página foi aberta em um navegador com perfil exclusivo de coleta. O aplicativo leu o endereço e o título diretamente do navegador e registrou a parte visível.".into(),
        "janela" => "O sistema operacional forneceu a imagem da janela escolhida pelo profissional.".into(),
        "area" => "O sistema operacional forneceu a imagem da tela no momento indicado. O profissional selecionou uma área, recortada sem perda de qualidade.".into(),
        _ => "O sistema operacional forneceu a imagem da tela inteira.".into(),
    });
    if let Some(k) = m["captura"]["trechos"].as_u64().filter(|k| *k > 0) {
        v.push(format!("A página descarrega o conteúdo que sai da tela. Por isso, o aplicativo a fotografou em {k} trechos consecutivos, cada um depois de carregado, e os juntou na ordem. As barras fixas da página aparecem uma só vez."));
    }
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

const LIMITACOES: [&str; 6] = [
    "A data e o horário vêm do relógio do computador usado na captura. Este relatório não contém carimbo do tempo nem assinatura digital ICP-Brasil.",
    "O hash SHA-256 permite verificar se o arquivo mudou depois da captura. Ele não comprova, sozinho, a autoria nem a veracidade do conteúdo exibido.",
    "O conteúdo de páginas da internet pode variar conforme o usuário conectado, a localização, o dispositivo e o momento do acesso.",
    "A imagem reproduzida neste documento serve para leitura. Para exame técnico, use os arquivos originais identificados pelos hashes.",
    "O histórico abrange as operações feitas no aplicativo. Ele não registra acessos aos arquivos feitos por fora dele.",
    "Este relatório documenta a coleta e não substitui ata notarial nem perícia, quando exigidas.",
];

/// Referências mostradas no relatório: só normas em vigor e só o que cada uma diz.
const REFERENCIAS: [&str; 4] = [
    "Código de Processo Civil, art. 422, § 1º: as fotografias digitais e as extraídas da internet fazem prova das imagens que reproduzem. Se impugnadas, deve ser apresentada a autenticação eletrônica ou, não sendo possível, realizada perícia.",
    "Código de Processo Penal, arts. 158-A a 158-F: definem a cadeia de custódia como o conjunto dos procedimentos que documentam a história cronológica do vestígio.",
    "Resolução CNJ nº 408/2021: trata da juntada e da guarda de documentos digitais. Os arquivos que não puderem ser anexados ao sistema são relacionados em certidão do tribunal (art. 3º), e os que contenham dados sensíveis devem ser identificados na juntada (art. 5º).",
    "Portaria Presidência CNJ nº 391/2025, art. 2º, I: ao criar grupo de trabalho sobre o tema, relaciona os princípios da cadeia de custódia da prova digital, entre eles mesmidade, autenticidade, integridade e auditabilidade. Não fixa requisitos para relatórios.",
];

/// Operações registradas no histórico do aplicativo para esta evidência, em ordem cronológica.
fn custodia(n: &Nucleo, id: &str) -> Res<Vec<Value>> {
    let c = n.bd();
    let mut st = c.prepare("SELECT quando,usuario_nome,acao,detalhe FROM atividades WHERE alvo=?1 ORDER BY seq")?;
    let todas = st
        .query_map([id], |r| {
            let (quando, quem, acao, det): (String, String, String, String) =
                (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?);
            let nome = det.split(" SHA-256 ").next().unwrap_or("").to_string();
            let texto = match acao.as_str() {
                "evidencia.registrada" => "Captura, gravação dos originais e cálculo dos hashes".to_string(),
                "evidencia.complementada" => "Informações complementares alteradas".into(),
                "evidencia.lixeira" => "Registro movido para a lixeira".into(),
                "evidencia.recuperar" => "Registro recuperado da lixeira".into(),
                "evidencia.exportada" => "Pacote exportado em ZIP".into(),
                "integridade.confirmada" => "Integridade conferida: hashes iguais aos da captura".into(),
                "integridade.falha" => "Conferência de integridade com falha".into(),
                "arquivo.derivado" => format!("Versão anotada criada: {nome}"),
                "arquivo.documento" => format!("Documento anexado: {nome}"),
                "arquivo.relatorio" => format!("Relatório emitido: {nome}"),
                outra => outra.to_string(),
            };
            let hora = DateTime::parse_from_rfc3339(&quando)
                .map(|d| d.with_timezone(&Local).format("%d/%m/%Y %H:%M:%S %:z").to_string())
                .unwrap_or(quando);
            Ok(json!([hora, quem, texto]))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    // Mantém a captura e as operações mais recentes, informando quantas foram omitidas.
    if todas.len() <= 30 {
        return Ok(todas);
    }
    let omitidas = todas.len() - 30;
    let mut v = vec![
        todas[0].clone(),
        json!([
            "",
            "",
            format!("{omitidas} operações intermediárias omitidas. A lista completa está no histórico do aplicativo.")
        ]),
    ];
    v.extend_from_slice(&todas[todas.len() - 29..]);
    Ok(v)
}

struct Item {
    dados: Value,
    imagens: Vec<(String, Vec<u8>)>,
}

fn preparar(n: &Nucleo, id: &str, seq: usize, ampliacoes: bool) -> Res<Item> {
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
    // Cada captura aparece inteira, em uma só figura.
    let mut originais = vec![];
    for r in arquivos_de(n, id)?.into_iter().filter(|r| r.categoria == "original" && r.formato == "png") {
        if let Ok((w, h)) = image::image_dimensions(&r.caminho) {
            originais.push((r.nome, r.caminho, w, h));
        }
    }
    let mut incluir = |bytes: Vec<u8>, w: u32, h: u64, rotulo: String, legenda: String| {
        let nome = format!("img-{seq}-{}.png", imagens.len());
        lista.push(
            json!({"arquivo": format!("/{nome}"), "largura": w, "altura": h, "rotulo": rotulo, "legenda": legenda}),
        );
        imagens.push((nome, bytes));
    };
    // As partes de uma página longa formam uma figura só. As telas de vários monitores são capturas distintas.
    let grupos: Vec<Vec<_>> = if m["tipo"] == "pagina" && originais.len() > 1 {
        vec![originais]
    } else {
        originais.into_iter().map(|o| vec![o]).collect()
    };
    let mut omitidas = 0;
    for (i, g) in grupos.into_iter().enumerate() {
        let figura = format!("Figura {}", i + 1);
        let partes: Vec<_> = g.iter().map(|o| (o.1.clone(), o.2, o.3)).collect();
        let w = partes.iter().map(|p| p.1).max().unwrap_or(1);
        let h: u64 = partes.iter().map(|p| p.2 as u64).sum();
        let (bytes, legenda) = if partes.len() > 1 {
            (reunir(&partes), format!("captura completa, reunida de {} arquivos ({w} × {h} pixels)", partes.len()))
        } else {
            (std::fs::read(&partes[0].0).map_err(Erro::from), format!("{} ({w} × {h} pixels)", g[0].0))
        };
        let Some(bytes) = bytes.ok().filter(|b| image::load_from_memory(b).is_ok()) else { continue };
        incluir(bytes, w, h, figura.clone(), legenda);
        if ampliacoes && h as f64 > w as f64 * PROPORCAO_LEGIVEL {
            let (l, o) = ampliar(&partes)?;
            omitidas += o;
            let total = l.len();
            for (k, (b, w, h)) in l.into_iter().enumerate() {
                incluir(b, w, h as u64, figura.clone(), format!("ampliação {} de {total}", k + 1));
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
    let informado = |v: &Value| v.as_str().filter(|x| !x.trim().is_empty()).unwrap_or("Não informado").to_string();
    // Motivos longos aparecem abreviados na identificação e completos em seção própria.
    let descricao = t(&e["descricao"]);
    let resumido = descricao.chars().count() > 160 || descricao.trim().contains('\n');
    let motivo = if resumido {
        let linha = descricao.split_whitespace().collect::<Vec<_>>().join(" ");
        let curto: String = linha.chars().take(150).collect();
        format!("{}… (texto completo adiante)", curto.rsplit_once(' ').map_or(curto.as_str(), |x| x.0))
    } else {
        informado(&e["descricao"])
    };
    let dados = json!({
        "id": id, "tipo": tipo_legivel(&t(&m["tipo"])), "coleta": data_local(&t(&m["momento"]["local"])),
        "processo": informado(&e["processo"]), "cliente": informado(&e["cliente"]),
        "motivo": motivo, "motivo_completo": if resumido { descricao.as_str() } else { "" }, "observacoes": e["observacoes"],
        "integridade": {"integra": ver["integra"], "quando": data_local(&t(&ver["quando"])), "detalhe": ver["detalhe"]},
        "conteudo": [
            ["Título", com_origem(&m["origem"]["titulo"])],
            [url_rotulo, com_origem(&m["origem"]["url"]), "longo"],
            ["Domínio", t(&m["origem"]["dominio"])],
            ["Data e horário", data(&t(&m["momento"]["local"]))],
            ["Fuso horário", format!("{} (UTC{})", m["momento"]["fuso"].as_str().unwrap_or("nome não informado"), t(&m["momento"]["deslocamento_utc"]))],
            ["Horário em UTC", data(&t(&m["momento"]["utc"]))],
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
        "custodia": custodia(n, id)?, "procedimento": procedimento(m), "nao_coletados": m["nao_coletados"], "imagens": lista, "omitidas": omitidas,
        "assinatura": {"nome": resp["nome"], "registro": format!("{} · {registro}", t(&resp["profissao"]))},
    });
    Ok(Item { dados, imagens })
}

/// CNPJ ou CPF do escritório, com o nome do documento.
fn documento(c: &str) -> String {
    match c.len() {
        0 => String::new(),
        11 => format!("CPF {}", documento_formatado(c)),
        _ => format!("CNPJ {}", documento_formatado(c)),
    }
}

fn montar(n: &Nucleo, ids: &[String], ampliacoes: bool) -> Res<Vec<u8>> {
    let s = n.exigir()?;
    let esc = n.bd().query_row(
        "SELECT nome,cnpj,endereco,telefone,email,site,cor_primaria,cor_secundaria,logo,logo_formato FROM escritorio", [],
        |r| Ok((json!({"nome": r.get::<_,String>(0)?, "documento": documento(&r.get::<_,String>(1)?), "endereco": r.get::<_,String>(2)?,
            "telefone": r.get::<_,String>(3)?, "email": r.get::<_,String>(4)?, "site": r.get::<_,String>(5)?,
            "cor_primaria": r.get::<_,String>(6)?, "cor_secundaria": r.get::<_,String>(7)?}),
            r.get::<_, Option<Vec<u8>>>(8)?, r.get::<_, Option<String>>(9)?)),
    ).optional()?;
    let (mut esc, logo, fmt) = esc.unwrap_or_else(|| {
        (
            json!({"nome": "", "documento": "", "endereco": "", "telefone": "", "email": "", "site": "",
            "cor_primaria": COR_PRIMARIA, "cor_secundaria": COR_SECUNDARIA}),
            None,
            None,
        )
    });
    esc["oab"] = config(&n.bd(), CHAVE_OAB)?.unwrap_or_default().into();
    let mut arquivos = HashMap::new();
    let mut caminho_logo = Value::Null;
    if let (Some(l), Some(f)) = (logo, fmt) {
        let nome = format!("logo.{}", if f == "jpeg" { "jpg" } else { &f });
        caminho_logo = format!("/{nome}").into();
        arquivos.insert(nome, Bytes::new(l));
    }
    let mut itens = vec![];
    for (i, id) in ids.iter().enumerate() {
        let it = preparar(n, id, i, ampliacoes)?;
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
        "versao": env!("CARGO_PKG_VERSION"), "escritorio": esc, "logo": caminho_logo, "evidencias": itens, "limitacoes": LIMITACOES, "referencias": REFERENCIAS}),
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
    let ampliacoes = !a.logico("sem_ampliacoes");
    // Conferida antes: sem ela, nada é gerado nem registrado pela metade.
    if let Some(p) = &pasta {
        if !Path::new(p).is_dir() {
            return Err(Erro::novo("ausente", "A pasta escolhida para o PDF não foi encontrada. Escolha outra."));
        }
    }
    let carimbo = Local::now().format("%Y%m%d-%H%M%S%3f").to_string();
    // Cada pasta numera por conta própria: na escolhida, o primeiro PDF leva o nome exato do motivo.
    let copiar = |base: &str, b: &[u8]| -> Res<()> {
        if let Some(p) = pasta.as_ref().map(Path::new) {
            let nome = nome_livre(base, "pdf", |x| Ok(p.join(x).exists()))?;
            gravar_novo(&p.join(nome), b)?;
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
        let pdf = montar(n, &ids, ampliacoes)?;
        let raiz = crate::armazenamento::raiz_ativa(&n.bd())?;
        let d = raiz.exigir()?.join("RELATORIOS/CONSOLIDADOS");
        std::fs::create_dir_all(&d)?;
        // Com o mesmo motivo em todas, ele dá nome ao PDF.
        let motivos = ids.iter().map(|id| motivo(n, id)).collect::<Res<std::collections::BTreeSet<_>>>()?;
        let base = match motivos.iter().next() {
            Some(m) if motivos.len() == 1 && !m.is_empty() => m.clone(),
            _ => format!("relatorio-consolidado-{carimbo}"),
        };
        let nome = nome_livre(&base, "pdf", |x| Ok(d.join(x).exists()))?;
        let h = gravar_novo(&d.join(&nome), &pdf)?;
        copiar(&base, &pdf)?;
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
            let pdf = montar(n, std::slice::from_ref(id), ampliacoes)?;
            let m = motivo(n, id)?;
            let base = if m.is_empty() { format!("relatorio-{id}") } else { m };
            let nome = nome_livre(&base, "pdf", |x| evidencias::nome_ocupado(n, id, "RELATORIOS", x))?;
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
            copiar(&base, &pdf)?;
            saida.push(r);
        }
    }
    if let Some(p) = &pasta {
        crate::banco::definir_config(&n.bd(), "pasta_pdf", p)?;
    }
    Ok(json!({"arquivos": saida, "pasta": pasta}))
}

/// Motivo ou descrição da evidência, pronto para ser nome de arquivo.
fn motivo(n: &Nucleo, id: &str) -> Res<String> {
    let t: Option<String> =
        n.bd().query_row("SELECT descricao FROM complementos WHERE evidencia_id=?1", [id], |r| r.get(0)).optional()?;
    Ok(nome_de_pasta(&t.unwrap_or_default(), 80))
}

/// Última pasta escolhida para os PDFs, se ainda existir neste computador.
pub fn pasta_pdf(n: &Nucleo) -> Res<Value> {
    n.exigir()?;
    let p = crate::banco::config(&n.bd(), "pasta_pdf")?.filter(|p| Path::new(p).is_dir());
    Ok(json!({"pasta": p}))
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

#[cfg(test)]
mod testes {
    use super::{ampliar, reunir, ALTURA_REUNIDA};
    use image::{Rgba, RgbaImage};

    #[test]
    fn partes_formam_uma_imagem_inteira() {
        let d = tempfile::tempdir().unwrap();
        let parte = |nome: &str, h: u32, cor: [u8; 4]| {
            let p = d.path().join(nome);
            RgbaImage::from_pixel(100, h, Rgba(cor)).save(&p).unwrap();
            (p, 100, h)
        };
        let (a, b) = ([200, 0, 0, 255], [0, 0, 200, 255]);
        // Curta: mantém o tamanho e não perde nem repete linhas.
        let i = image::load_from_memory(&reunir(&[parte("a.png", 30, a), parte("b.png", 20, b)]).unwrap()).unwrap();
        let i = i.into_rgba8();
        assert_eq!(i.dimensions(), (100, 50));
        assert_eq!((i.get_pixel(5, 29).0, i.get_pixel(5, 30).0, i.get_pixel(5, 49).0), (a, b, b));
        // Longa: reduz na mesma proporção.
        let i = image::load_from_memory(&reunir(&[parte("c.png", 12_000, a), parte("d.png", 8_000, b)]).unwrap());
        let i = i.unwrap().into_rgba8();
        assert_eq!(i.dimensions(), (25, ALTURA_REUNIDA));
        assert_eq!((i.get_pixel(5, 2_990).0, i.get_pixel(5, 3_010).0), (a, b));
    }
    #[test]
    fn ampliacoes_nao_cortam_conteudo() {
        // Margem cinza à esquerda e "fotos" de 100 linhas separadas por 20 vazias, em dois arquivos.
        let d = tempfile::tempdir().unwrap();
        let foto = |y: u32| y % 120 < 100;
        let parte = |nome: &str, ini: u32, h: u32, vazio: bool| {
            let p = d.path().join(nome);
            RgbaImage::from_fn(300, h, |x, y| {
                let y = y + ini;
                match x {
                    0..20 => Rgba([230, 230, 230, 255]),
                    _ if !vazio && foto(y) => Rgba([(y * 37 % 200) as u8, (x % 200) as u8, 0, 255]),
                    _ => Rgba([255; 4]),
                }
            })
            .save(&p)
            .unwrap();
            (p, 300, h)
        };
        let (l, omitidas) = ampliar(&[parte("a.png", 0, 1_150, false), parte("b.png", 1_150, 1_250, false)]).unwrap();
        assert_eq!((l.iter().map(|x| x.2).sum::<u32>(), omitidas), (2_400, 0));
        let mut y = 0;
        for (_, _, alt) in &l {
            assert!(*alt <= 375);
            y += alt;
            assert!(y == 2_400 || !foto(y), "corte em {y}");
        }
        // Fotos de transição suave: cada linha quase repete a anterior, mas não são espaço vazio.
        let p = d.path().join("d.png");
        RgbaImage::from_fn(300, 1_200, |x, y| match (x, y % 200) {
            (60..240, 0..180) => Rgba([(y % 200) as u8, 90, 160, 255]),
            _ => Rgba([240, 242, 245, 255]),
        })
        .save(&p)
        .unwrap();
        let (l, omitidas) = ampliar(&[(p, 300, 1_200)]).unwrap();
        assert_eq!(omitidas, 0);
        let mut y = 0;
        for (_, _, alt) in &l {
            y += alt;
            assert!(y == 1_200 || y % 200 >= 180, "corte em {y}");
        }
        let (l, omitidas) = ampliar(&[parte("c.png", 0, 1_000, true)]).unwrap();
        assert!(l.is_empty() && omitidas > 0);
    }
}
