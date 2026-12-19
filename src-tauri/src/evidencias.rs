//! Registro, consulta, complementação, verificação e exportação de evidências.
use crate::{
    armazenamento::{self, exigir_espaco, raiz_ativa, raiz_por_id},
    banco::atividade,
    erro::{Erro, Res},
    nucleo::{Args, Nucleo, Sessao},
    util::*,
};
use chrono::{DateTime, Local, Utc};
use image::ImageEncoder;
use rusqlite::{params, params_from_iter, types::Value as Sql, OptionalExtension};
use serde_json::{json, Map, Value};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub struct ArquivoCapturado {
    pub nome: String,
    pub formato: &'static str,
    pub bytes: Vec<u8>,
    pub dimensao: Option<(u32, u32)>,
}

/// Dados reunidos por um dos métodos de captura, antes da gravação.
pub struct Captura {
    pub tipo: &'static str,
    pub momento: DateTime<Utc>,
    pub arquivos: Vec<ArquivoCapturado>,
    /// Valor e origem ("navegador" ou "informada pelo usuário").
    pub url: Option<(String, &'static str)>,
    pub titulo: Option<(String, &'static str)>,
    pub ip: Value,
    pub navegador: Option<Value>,
    pub detalhes: Value,
    pub resolucao: Option<String>,
    pub nao_coletados: Vec<(&'static str, String)>,
}

pub fn codificar_png(img: &image::RgbaImage) -> Res<Vec<u8>> {
    let mut v = vec![];
    image::codecs::png::PngEncoder::new_with_quality(
        &mut v,
        image::codecs::png::CompressionType::Fast,
        image::codecs::png::FilterType::Adaptive,
    )
    .write_image(img, img.width(), img.height(), image::ExtendedColorType::Rgba8)?;
    Ok(v)
}

pub fn dominio(u: &str) -> Option<String> {
    url::Url::parse(u).ok()?.host_str().map(|h| h.trim_start_matches("www.").to_lowercase())
}

fn dns(host: &str) -> Value {
    use std::net::ToSocketAddrs;
    match (host, 443).to_socket_addrs() {
        Ok(l) => {
            let mut e: Vec<String> = l.map(|x| x.ip().to_string()).collect();
            e.sort();
            e.dedup();
            json!({"situacao": "obtido", "enderecos": e, "consultado_em": agora(),
                "observacao": "Endereços do servidor (ou da rede de distribuição) que hospeda o domínio. Não identificam o autor do conteúdo nem a conexão de quem capturou."})
        }
        Err(e) => json!({"situacao": "indisponivel", "consultado_em": agora(), "motivo": e.to_string()}),
    }
}

pub fn sistema() -> Value {
    let i = os_info::get();
    json!({"nome": i.os_type().to_string().replace("Mac OS", "macOS"), "versao": i.version().to_string(), "arquitetura": std::env::consts::ARCH})
}

struct Complemento {
    descricao: String,
    observacoes: String,
    cliente: String,
    processo: String,
}
fn complemento(a: &Args) -> Res<Complemento> {
    Ok(Complemento {
        descricao: a.longo("descricao")?,
        observacoes: a.longo("observacoes")?,
        cliente: a.longo("cliente")?,
        processo: a.longo("processo")?,
    })
}

/// Confere, antes de qualquer captura, sessão, autorização expressa e pasta disponível.
pub fn preparar_captura(n: &Nucleo, v: &Value) -> Res<Sessao> {
    let s = n.exigir()?;
    if !Args(v).logico("autorizado") {
        return Err(Erro::novo("autorizacao", "Confirme a autorização para realizar a captura."));
    }
    let r = raiz_ativa(&n.bd())?;
    armazenamento::testar_escrita(r.exigir()?)?;
    Ok(s)
}

/// Grava os originais, os metadados e o registro no banco. Em caso de falha, desfaz tudo.
pub fn registrar(n: &Nucleo, s: &Sessao, cap: Captura, v: &Value) -> Res<Value> {
    let comp = complemento(&Args(v))?;
    let _uso = travar(&n.arquivos_em_uso);
    let (raiz, resp) = {
        let c = n.bd();
        let resp = c.query_row(
            "SELECT nome,profissao,registro,orgao,uf,cpf_mascarado FROM usuarios WHERE id=?1",
            [&s.id],
            |r| {
                Ok(json!({"id": s.id, "nome": r.get::<_,String>(0)?, "profissao": r.get::<_,String>(1)?,
                    "registro": r.get::<_,String>(2)?, "orgao": r.get::<_,String>(3)?, "uf": r.get::<_,String>(4)?,
                    "cpf_mascarado": r.get::<_,String>(5)?}))
            },
        )?;
        (raiz_ativa(&c)?, resp)
    };
    let base = raiz.exigir()?;
    exigir_espaco(base, cap.arquivos.iter().map(|a| a.bytes.len() as u64).sum())?;

    let local = cap.momento.with_timezone(&Local);
    let id =
        format!("LEX-{}-{}", local.format("%Y%m%d"), uuid::Uuid::new_v4().simple().to_string()[..10].to_uppercase());
    let data = local.format("%Y-%m-%d").to_string();
    let rel = format!("EVIDENCIAS/{}/{id}", crate::util::pasta_do_caso(&comp.processo, &data, &comp.descricao));
    let pasta = base.join(relativo_seguro(&rel)?);
    let dom = cap.url.as_ref().and_then(|u| dominio(&u.0));
    let fuso = iana_time_zone::get_timezone().ok();

    let mut nao: Vec<Value> = cap.nao_coletados.iter().map(|(c, m)| json!({"campo": c, "motivo": m})).collect();
    let mut falta = |campo: &str, motivo: &str| nao.push(json!({"campo": campo, "motivo": motivo}));
    if cap.url.is_none() {
        falta("URL e domínio", "Este modo de captura não tem acesso ao endereço da página e ele não foi informado.");
    }
    if cap.titulo.is_none() {
        falta("Título", "Não disponível neste modo de captura.");
    }
    if cap.navegador.is_none() {
        falta("Navegador", "Este modo de captura não identifica o navegador nem sua versão.");
    }
    if cap.ip["situacao"] != "obtido" {
        falta("IP público da conexão", cap.ip["motivo"].as_str().unwrap_or("Indisponível."));
    }
    if cap.resolucao.is_none() {
        falta("Resolução da tela", "Não informada pelo sistema.");
    }
    if fuso.is_none() {
        falta("Nome do fuso horário", "Não informado pelo sistema; o deslocamento em relação ao UTC foi registrado.");
    }

    if pasta.exists() {
        return Err(Erro::interno("Identificador repetido. Tente novamente."));
    }
    fs::create_dir_all(&pasta)?;
    let r = (|| -> Res<()> {
        let mut regs = vec![];
        for a in &cap.arquivos {
            let p = pasta.join(&a.nome);
            let hash = gravar_novo(&p, &a.bytes)?;
            somente_leitura(&p, true);
            regs.push((uuid::Uuid::new_v4().to_string(), a, hash, agora()));
        }
        let meta = json!({
            "esquema": "lex-evidencia/1",
            "identificador": id,
            "tipo": cap.tipo,
            "aplicativo": {"nome": "Lex Evidencia", "versao": env!("CARGO_PKG_VERSION")},
            "momento": {"utc": iso(cap.momento), "local": local.to_rfc3339(), "fuso": fuso,
                "deslocamento_utc": local.format("%:z").to_string(), "fonte": "relógio do computador"},
            "autorizacao": {"concedida": true, "por": s.nome},
            "responsavel": resp,
            "origem": {
                "url": cap.url.as_ref().map(|(v, o)| json!({"valor": v, "origem": o})),
                "dominio": dom,
                "titulo": cap.titulo.as_ref().map(|(v, o)| json!({"valor": v, "origem": o})),
            },
            "conexao": {"ip_publico": cap.ip, "servidor_do_dominio": dom.as_deref().map(dns)},
            "navegador": cap.navegador,
            "dispositivo": {"sistema": sistema(), "resolucao_tela": cap.resolucao},
            "captura": cap.detalhes,
            "arquivos": regs.iter().map(|(i, a, h, q)| json!({"id": i, "nome": a.nome, "formato": a.formato,
                "tamanho": a.bytes.len(), "sha256": h, "gravado_em": q,
                "largura": a.dimensao.map(|d| d.0), "altura": a.dimensao.map(|d| d.1)})).collect::<Vec<_>>(),
            "nao_coletados": nao,
        });
        let texto = serde_json::to_string_pretty(&meta)?;
        let mh = gravar_novo(&pasta.join("metadados.json"), texto.as_bytes())?;
        somente_leitura(&pasta.join("metadados.json"), true);

        let mut c = n.bd();
        let t = c.transaction()?;
        t.execute(
            "INSERT INTO evidencias VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,NULL)",
            params![
                id,
                s.id,
                s.nome,
                iso(cap.momento),
                local.to_rfc3339(),
                fuso.clone().unwrap_or_else(|| local.format("%:z").to_string()),
                cap.tipo,
                cap.url.as_ref().map(|u| &u.0),
                dom,
                cap.titulo.as_ref().map(|u| &u.0),
                cap.ip["endereco"].as_str(),
                texto,
                mh,
                raiz.id,
                rel
            ],
        )?;
        for (i, a, h, q) in &regs {
            t.execute(
                "INSERT INTO arquivos(id,evidencia_id,categoria,nome,caminho,raiz_id,formato,tamanho,sha256,criado_em,largura,altura)
                 VALUES(?1,?2,'original',?3,?4,?5,?6,?7,?8,?9,?10,?11)",
                params![i, id, a.nome, format!("{rel}/{}", a.nome), raiz.id, a.formato, a.bytes.len() as i64, h, q,
                    a.dimensao.map(|d| d.0), a.dimensao.map(|d| d.1)],
            )?;
        }
        t.execute(
            "INSERT INTO complementos VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![id, comp.descricao, comp.observacoes, comp.cliente, comp.processo, agora(), s.nome],
        )?;
        atividade(
            &t,
            s.autor(),
            "evidencia.registrada",
            &id,
            &format!("Captura: {}. Metadados SHA-256 {mh}", cap.tipo),
        )?;
        t.commit()?;
        Ok(())
    })();
    if let Err(e) = r {
        // A pasta foi criada por esta chamada e não chegou a ser registrada.
        for a in cap.arquivos.iter().map(|a| a.nome.as_str()).chain(["metadados.json"]) {
            somente_leitura(&pasta.join(a), false);
        }
        let _ = fs::remove_dir_all(&pasta);
        // As pastas do motivo, da data e do processo só são removidas se tiverem ficado vazias.
        for d in pasta.ancestors().skip(1).take(3) {
            let _ = fs::remove_dir(d);
        }
        let _ = atividade(&n.bd(), s.autor(), "evidencia.falha", &id, &e.mensagem);
        return Err(e);
    }
    Ok(json!({"id": id}))
}

/// Confere a existência e o direito de acesso. Profissionais só veem os próprios registros.
pub fn acesso(n: &Nucleo, s: &Sessao, id: &str) -> Res<()> {
    let dono: String = n.bd().query_row("SELECT usuario_id FROM evidencias WHERE id=?1", [id], |r| r.get(0))?;
    if s.admin || dono == s.id {
        Ok(())
    } else {
        Err(Erro::permissao())
    }
}

fn filtro(s: &Sessao, a: &Args) -> (String, Vec<Sql>) {
    let mut w = vec![format!("e.excluida_em IS {}NULL", if a.logico("excluidas") { "NOT " } else { "" })];
    let mut p: Vec<Sql> = vec![];
    if !s.admin {
        p.push(s.id.clone().into());
        w.push(format!("e.usuario_id=?{}", p.len()));
    }
    if let Some(t) = a.opt("texto") {
        let t = t.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        p.push(format!("%{t}%").into());
        let i = p.len();
        let campos = [
            "e.id",
            "e.url",
            "e.titulo",
            "e.dominio",
            "k.cliente",
            "k.processo",
            "k.descricao",
            "k.observacoes",
            "e.usuario_nome",
        ];
        w.push(format!("({})", campos.map(|c| format!("IFNULL({c},'') LIKE ?{i} ESCAPE '\\'")).join(" OR ")));
    }
    for (k, col) in [
        ("dominio", "e.dominio"),
        ("cliente", "k.cliente"),
        ("processo", "k.processo"),
        ("usuario", "e.usuario_id"),
        ("tipo", "e.tipo"),
    ] {
        if let Some(x) = a.opt(k) {
            p.push(x.into());
            w.push(format!("{col}=?{}", p.len()));
        }
    }
    for (k, op) in [("de", ">="), ("ate", "<=")] {
        if let Some(x) = a.opt(k) {
            p.push(x.into());
            w.push(format!("substr(e.criada_local,1,10){op}?{}", p.len()));
        }
    }
    (w.join(" AND "), p)
}

const DE: &str = "FROM evidencias e JOIN complementos k ON k.evidencia_id=e.id WHERE";

fn resumo(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({"id": r.get::<_,String>(0)?, "criada_local": r.get::<_,String>(1)?, "tipo": r.get::<_,String>(2)?,
        "url": r.get::<_,Option<String>>(3)?, "dominio": r.get::<_,Option<String>>(4)?, "titulo": r.get::<_,Option<String>>(5)?,
        "usuario": r.get::<_,String>(6)?, "cliente": r.get::<_,String>(7)?, "processo": r.get::<_,String>(8)?,
        "descricao": r.get::<_,String>(9)?, "imagem": r.get::<_,Option<String>>(10)?, "ip": r.get::<_,Option<String>>(11)?,
        "excluida_em": r.get::<_,Option<String>>(12)?}))
}
const COLUNAS: &str = "e.id,e.criada_local,e.tipo,e.url,e.dominio,e.titulo,e.usuario_nome,k.cliente,k.processo,k.descricao,
 (SELECT id FROM arquivos x WHERE x.evidencia_id=e.id AND categoria='original' AND formato='png' ORDER BY rowid LIMIT 1),e.ip_publico,e.excluida_em";

pub fn listar(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let (w, p) = filtro(&s, &a);
    let (lim, desl) = (a.int("limite").unwrap_or(50).clamp(1, 500), a.int("inicio").unwrap_or(0).max(0));
    let c = n.bd();
    let total: i64 = c.query_row(&format!("SELECT COUNT(*) {DE} {w}"), params_from_iter(&p), |r| r.get(0))?;
    let mut st =
        c.prepare(&format!("SELECT {COLUNAS} {DE} {w} ORDER BY e.criada_em DESC LIMIT {lim} OFFSET {desl}"))?;
    let l = st.query_map(params_from_iter(&p), resumo)?.collect::<Result<Vec<_>, _>>()?;
    Ok(json!({"total": total, "itens": l}))
}

/// Valores existentes para os filtros da biblioteca.
pub fn opcoes_filtro(n: &Nucleo) -> Res<Value> {
    let s = n.exigir()?;
    let c = n.bd();
    let q = |col: &str| -> Res<Vec<String>> {
        let mut st = c.prepare(&format!(
            "SELECT DISTINCT {col} {DE} e.excluida_em IS NULL AND IFNULL({col},'')<>'' AND (?1 OR e.usuario_id=?2) ORDER BY 1"
        ))?;
        let l = st.query_map(params![s.admin, s.id], |r| r.get(0))?.collect::<Result<_, _>>()?;
        Ok(l)
    };
    let mut st = c.prepare("SELECT DISTINCT e.usuario_id,u.nome FROM evidencias e JOIN usuarios u ON u.id=e.usuario_id WHERE ?1 OR u.id=?2 ORDER BY 2")?;
    let us = st
        .query_map(params![s.admin, s.id], |r| Ok(json!({"id": r.get::<_,String>(0)?, "nome": r.get::<_,String>(1)?})))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({"dominios": q("e.dominio")?, "clientes": q("k.cliente")?, "processos": q("k.processo")?, "usuarios": us}))
}

pub fn detalhe(n: &Nucleo, id: &str) -> Res<Value> {
    let s = n.exigir()?;
    acesso(n, &s, id)?;
    let c = n.bd();
    let mut v = c.query_row(&format!("SELECT {COLUNAS} {DE} e.id=?1"), [id], resumo)?;
    let (meta, mh): (String, String) =
        c.query_row("SELECT metadados,metadados_sha256 FROM evidencias WHERE id=?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    v["metadados"] = serde_json::from_str(&meta)?;
    v["metadados_sha256"] = mh.into();
    v["observacoes"] = c
        .query_row("SELECT observacoes FROM complementos WHERE evidencia_id=?1", [id], |r| r.get::<_, String>(0))?
        .into();
    let lista = |sql: &str, f: fn(&rusqlite::Row) -> rusqlite::Result<Value>| -> Res<Value> {
        let mut st = c.prepare(sql)?;
        let l = st.query_map([id], f)?.collect::<Result<Vec<_>, _>>()?;
        Ok(l.into())
    };
    v["arquivos"] = lista(
        "SELECT id,categoria,nome,formato,tamanho,sha256,criado_em,largura,altura,origem_id,descricao FROM arquivos WHERE evidencia_id=?1 ORDER BY rowid",
        |r| Ok(json!({"id": r.get::<_,String>(0)?, "categoria": r.get::<_,String>(1)?, "nome": r.get::<_,String>(2)?,
            "formato": r.get::<_,String>(3)?, "tamanho": r.get::<_,i64>(4)?, "sha256": r.get::<_,String>(5)?,
            "criado_em": r.get::<_,String>(6)?, "largura": r.get::<_,Option<i64>>(7)?, "altura": r.get::<_,Option<i64>>(8)?,
            "origem_id": r.get::<_,Option<String>>(9)?, "descricao": r.get::<_,String>(10)?})),
    )?;
    v["verificacoes"] = lista(
        "SELECT quando,usuario_nome,integra,detalhe FROM verificacoes WHERE evidencia_id=?1 ORDER BY id DESC",
        |r| {
            Ok(
                json!({"quando": r.get::<_,String>(0)?, "usuario": r.get::<_,String>(1)?, "integra": r.get::<_,bool>(2)?,
            "detalhe": r.get::<_,String>(3)?}),
            )
        },
    )?;
    v["alteracoes"] = lista(
        "SELECT quando,usuario_nome,campo,anterior,novo FROM complementos_historico WHERE evidencia_id=?1 ORDER BY id DESC",
        |r| Ok(json!({"quando": r.get::<_,String>(0)?, "usuario": r.get::<_,String>(1)?, "campo": r.get::<_,String>(2)?,
            "anterior": r.get::<_,String>(3)?, "novo": r.get::<_,String>(4)?})),
    )?;
    Ok(v)
}

/// Atualiza só as informações complementares e guarda o valor anterior de cada campo.
pub fn complementar(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let id = a.texto("id", "evidência")?;
    acesso(n, &s, &id)?;
    let k = complemento(&a)?;
    {
        let mut c = n.bd();
        let t = c.transaction()?;
        let mut mudou = vec![];
        for (campo, novo) in [
            ("descricao", &k.descricao),
            ("observacoes", &k.observacoes),
            ("cliente", &k.cliente),
            ("processo", &k.processo),
        ] {
            let ant: String =
                t.query_row(&format!("SELECT {campo} FROM complementos WHERE evidencia_id=?1"), [&id], |r| r.get(0))?;
            if ant != *novo {
                t.execute(
                    "INSERT INTO complementos_historico(evidencia_id,quando,usuario_nome,campo,anterior,novo) VALUES(?1,?2,?3,?4,?5,?6)",
                    params![id, agora(), s.nome, campo, ant, novo],
                )?;
                t.execute(
                    &format!(
                        "UPDATE complementos SET {campo}=?1,atualizado_em=?2,atualizado_por=?3 WHERE evidencia_id=?4"
                    ),
                    params![novo, agora(), s.nome, id],
                )?;
                mudou.push(campo);
            }
        }
        if !mudou.is_empty() {
            atividade(&t, s.autor(), "evidencia.complementada", &id, &mudou.join(", "))?;
        }
        t.commit()?;
    }
    detalhe(n, &id)
}

pub struct Registro {
    pub id: String,
    pub evidencia: String,
    pub categoria: String,
    pub nome: String,
    pub formato: String,
    pub sha256: String,
    pub caminho: PathBuf,
}

pub fn arquivos_de(n: &Nucleo, evidencia: &str) -> Res<Vec<Registro>> {
    let c = n.bd();
    let mut st = c.prepare(
        "SELECT a.id,a.evidencia_id,a.categoria,a.nome,a.formato,a.sha256,r.caminho,a.caminho FROM arquivos a
         JOIN raizes r ON r.id=a.raiz_id WHERE a.evidencia_id=?1 ORDER BY a.rowid",
    )?;
    let l = st.query_map([evidencia], linha_registro)?.collect::<Result<Vec<_>, _>>()?;
    l.into_iter().map(|(r, rel)| completar(r, &rel)).collect()
}
fn linha_registro(r: &rusqlite::Row) -> rusqlite::Result<(Registro, String)> {
    Ok((
        Registro {
            id: r.get(0)?,
            evidencia: r.get(1)?,
            categoria: r.get(2)?,
            nome: r.get(3)?,
            formato: r.get(4)?,
            sha256: r.get(5)?,
            caminho: PathBuf::from(r.get::<_, String>(6)?),
        },
        r.get(7)?,
    ))
}
fn completar(mut r: Registro, rel: &str) -> Res<Registro> {
    r.caminho.push(relativo_seguro(rel)?);
    Ok(r)
}

pub fn arquivo(n: &Nucleo, id: &str) -> Res<Registro> {
    let s = n.exigir()?;
    let (r, rel) = n.bd().query_row(
        "SELECT a.id,a.evidencia_id,a.categoria,a.nome,a.formato,a.sha256,r.caminho,a.caminho FROM arquivos a
         JOIN raizes r ON r.id=a.raiz_id WHERE a.id=?1",
        [id],
        linha_registro,
    )?;
    acesso(n, &s, &r.evidencia)?;
    completar(r, &rel)
}

/// Miniatura em JPEG, guardada em cache no perfil local do aplicativo.
pub fn miniatura(n: &Nucleo, id: &str) -> Res<Vec<u8>> {
    let r = arquivo(n, id)?;
    let pasta = n.dados().join("miniaturas");
    let p = pasta.join(format!("{}.jpg", r.id));
    if let Ok(b) = fs::read(&p) {
        return Ok(b);
    }
    let img = image::open(&r.caminho)?.into_rgb8();
    // Páginas muito longas mostram só o topo.
    let h = img.height().min(img.width() * 5 / 4);
    let topo = image::imageops::crop_imm(&img, 0, 0, img.width(), h).to_image();
    let m = image::imageops::thumbnail(&topo, 480, (480 * h / img.width().max(1)).max(1));
    let mut b = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 82).encode_image(&m)?;
    fs::create_dir_all(&pasta)?;
    privado(&pasta);
    fs::write(&p, &b)?;
    Ok(b)
}

/// Recalcula os hashes de todos os arquivos e dos metadados e registra o resultado.
pub fn verificar(n: &Nucleo, id: &str) -> Res<Value> {
    let s = n.exigir()?;
    acesso(n, &s, id)?;
    let mut itens = vec![];
    let mut integra = true;
    let mut conferir = |nome: &str, categoria: &str, p: &Path, esperado: &str| {
        let (sit, obtido) = match sha256_arquivo(p) {
            Ok((h, _)) if h == esperado => ("integro", Some(h)),
            Ok((h, _)) => ("alterado", Some(h)),
            Err(_) => ("ausente", None),
        };
        integra &= sit == "integro";
        itens.push(
            json!({"nome": nome, "categoria": categoria, "situacao": sit, "esperado": esperado, "obtido": obtido}),
        );
    };
    for r in arquivos_de(n, id)? {
        conferir(&r.nome, &r.categoria, &r.caminho, &r.sha256);
    }
    let (texto, mh, raiz, pasta): (String, String, String, String) =
        n.bd().query_row("SELECT metadados,metadados_sha256,raiz_id,pasta FROM evidencias WHERE id=?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?;
    let base = raiz_por_id(&n.bd(), &raiz)?.caminho;
    conferir("metadados.json", "metadados", &base.join(relativo_seguro(&pasta)?).join("metadados.json"), &mh);
    if sha256_bytes(texto.as_bytes()) != mh {
        integra = false;
        itens.push(
            json!({"nome": "metadados no banco", "categoria": "metadados", "situacao": "alterado", "esperado": mh}),
        );
    }
    let problemas: Vec<String> = itens
        .iter()
        .filter(|i| i["situacao"] != "integro")
        .map(|i| format!("{}: {}", i["nome"].as_str().unwrap_or(""), i["situacao"].as_str().unwrap_or("")))
        .collect();
    let det = if integra { format!("{} arquivo(s) conferidos", itens.len()) } else { problemas.join("; ") };
    let quando = agora();
    let c = n.bd();
    c.execute(
        "INSERT INTO verificacoes(evidencia_id,quando,usuario_nome,integra,detalhe) VALUES(?1,?2,?3,?4,?5)",
        params![id, quando, s.nome, integra, det],
    )?;
    atividade(&c, s.autor(), if integra { "integridade.confirmada" } else { "integridade.falha" }, id, &det)?;
    Ok(json!({"id": id, "integra": integra, "quando": quando, "detalhe": det, "itens": itens}))
}

pub fn verificar_todas(n: &Nucleo) -> Res<Value> {
    let s = n.exigir()?;
    let ids: Vec<String> = {
        let c = n.bd();
        let mut st = c.prepare("SELECT id FROM evidencias WHERE excluida_em IS NULL AND (?1 OR usuario_id=?2)")?;
        let l = st.query_map(params![s.admin, s.id], |r| r.get(0))?.collect::<Result<_, _>>()?;
        l
    };
    let mut falhas = vec![];
    for id in &ids {
        let r = verificar(n, id)?;
        if r["integra"] != true {
            falhas.push(json!({"id": id, "detalhe": r["detalhe"]}));
        }
    }
    Ok(json!({"total": ids.len(), "falhas": falhas}))
}

/// Grava um arquivo ligado à evidência fora da pasta dos originais.
pub struct NovoArquivo<'a> {
    pub categoria: &'a str,
    pub pasta: &'a str,
    pub nome: String,
    pub formato: String,
    pub bytes: &'a [u8],
    pub dimensao: Option<(u32, u32)>,
    pub origem: Option<String>,
    pub descricao: String,
}
/// O nome já existe na pasta da evidência ou já foi registrado, ainda que o arquivo tenha sumido.
pub fn nome_ocupado(n: &Nucleo, id: &str, pasta: &str, nome: &str) -> Res<bool> {
    let c = n.bd();
    let p: String = c.query_row("SELECT pasta FROM evidencias WHERE id=?1", [id], |r| r.get(0))?;
    let rel = format!("{}/{nome}", p.replacen("EVIDENCIAS", pasta, 1));
    let registrado: bool =
        c.query_row("SELECT EXISTS(SELECT 1 FROM arquivos WHERE caminho=?1)", [&rel], |r| r.get(0))?;
    Ok(registrado || raiz_ativa(&c)?.exigir()?.join(relativo_seguro(&rel)?).exists())
}

pub fn anexar(n: &Nucleo, s: &Sessao, id: &str, f: NovoArquivo) -> Res<Value> {
    let _uso = travar(&n.arquivos_em_uso);
    let (raiz, pasta) = {
        let c = n.bd();
        let p: String = c.query_row("SELECT pasta FROM evidencias WHERE id=?1", [id], |r| r.get(0))?;
        (raiz_ativa(&c)?, p)
    };
    let rel = format!("{}/{}", pasta.replacen("EVIDENCIAS", f.pasta, 1), f.nome);
    let p = raiz.exigir()?.join(relativo_seguro(&rel)?);
    exigir_espaco(&raiz.caminho, f.bytes.len() as u64)?;
    if let Some(d) = p.parent() {
        fs::create_dir_all(d)?;
    }
    let h = gravar_novo(&p, f.bytes)?;
    let aid = uuid::Uuid::new_v4().to_string();
    let r = (|| -> Res<()> {
        let mut c = n.bd();
        let t = c.transaction()?;
        t.execute(
            "INSERT INTO arquivos VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![
                aid,
                id,
                f.categoria,
                f.nome,
                rel,
                raiz.id,
                f.formato,
                f.bytes.len() as i64,
                h,
                agora(),
                f.dimensao.map(|d| d.0),
                f.dimensao.map(|d| d.1),
                f.origem,
                f.descricao
            ],
        )?;
        atividade(&t, s.autor(), &format!("arquivo.{}", f.categoria), id, &format!("{} SHA-256 {h}", f.nome))?;
        t.commit()?;
        Ok(())
    })();
    if let Err(e) = r {
        let _ = fs::remove_file(&p);
        return Err(e);
    }
    Ok(json!({"id": aid, "nome": f.nome, "sha256": h, "caminho": p}))
}

fn carimbo() -> String {
    Local::now().format("%Y%m%d-%H%M%S%3f").to_string()
}

/// Salva uma versão anotada. O original permanece intacto e é referenciado pela cópia.
pub fn salvar_anotada(n: &Nucleo, v: &Value) -> Res<Value> {
    use base64::Engine;
    let s = n.exigir()?;
    let a = Args(v);
    let origem = arquivo(n, &a.texto("arquivo", "arquivo")?)?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(a.bruto("png"))
        .map_err(|_| Erro::validacao("Imagem inválida."))?;
    let img = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)?;
    anexar(
        n,
        &s,
        &origem.evidencia,
        NovoArquivo {
            categoria: "derivado",
            pasta: "IMAGENS",
            nome: format!("anotada-{}.png", carimbo()),
            formato: "png".into(),
            bytes: &bytes,
            dimensao: Some((img.width(), img.height())),
            origem: Some(origem.id.clone()),
            descricao: a.opt("descricao").unwrap_or_else(|| format!("Versão anotada de {}", origem.nome)),
        },
    )
}

pub fn anexar_documento(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let id = a.texto("id", "evidência")?;
    acesso(n, &s, &id)?;
    let p = PathBuf::from(a.texto("caminho", "arquivo")?);
    if fs::metadata(&p)?.len() > 500 * 1024 * 1024 {
        return Err(Erro::validacao("O documento deve ter no máximo 500 MB."));
    }
    let bytes = fs::read(&p)?;
    let nome_orig = p.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
    let limpo: String =
        nome_orig.chars().map(|c| if c.is_alphanumeric() || "-_. ()".contains(c) { c } else { '_' }).collect();
    let formato = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_else(|| "arquivo".into());
    anexar(
        n,
        &s,
        &id,
        NovoArquivo {
            categoria: "documento",
            pasta: "DOCUMENTOS",
            nome: format!("{}-{limpo}", carimbo()),
            formato,
            bytes: &bytes,
            dimensao: None,
            origem: None,
            descricao: nome_orig,
        },
    )
}

/// Exclusão em duas etapas: lixeira (reversível) e remoção definitiva (administrador, com confirmação do ID).
pub fn excluir(n: &Nucleo, v: &Value) -> Res<Value> {
    let a = Args(v);
    let id = a.texto("id", "evidência")?;
    let acao = a.texto("acao", "ação")?;
    let s = if acao == "definitiva" { n.exigir_admin()? } else { n.exigir()? };
    acesso(n, &s, &id)?;
    match acao.as_str() {
        "lixeira" | "recuperar" => {
            let c = n.bd();
            c.execute(
                "UPDATE evidencias SET excluida_em=?1 WHERE id=?2",
                params![(acao == "lixeira").then(agora), id],
            )?;
            atividade(&c, s.autor(), &format!("evidencia.{acao}"), &id, "")?;
        }
        "definitiva" => {
            if a.opt("confirmacao").as_deref() != Some(id.as_str()) {
                return Err(Erro::validacao("Digite o identificador completo para confirmar a exclusão definitiva."));
            }
            let _uso = travar(&n.arquivos_em_uso);
            let na_lixeira: bool =
                n.bd().query_row("SELECT excluida_em IS NOT NULL FROM evidencias WHERE id=?1", [&id], |r| r.get(0))?;
            if !na_lixeira {
                return Err(Erro::validacao("Mova a evidência para a lixeira antes de excluir definitivamente."));
            }
            let arqs = arquivos_de(n, &id)?;
            let (raiz, pasta): (String, String) =
                n.bd().query_row("SELECT raiz_id,pasta FROM evidencias WHERE id=?1", [&id], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?;
            let raiz = raiz_por_id(&n.bd(), &raiz)?;
            let dir = raiz.exigir()?.join(relativo_seguro(&pasta)?);
            let mut alvos: Vec<PathBuf> = arqs.iter().map(|r| r.caminho.clone()).collect();
            alvos.push(dir.join("metadados.json"));
            for p in alvos.iter().filter(|p| p.exists()) {
                somente_leitura(p, false);
                fs::remove_file(p)?;
                // Remove só pastas que ficaram vazias, sem passar de EVIDENCIAS, RELATORIOS etc.
                let fixa = |d: &Path| d.file_name().is_some_and(|x| armazenamento::PASTAS.iter().any(|f| x == *f));
                for d in p.ancestors().skip(1).take_while(|d| !fixa(d)).take(4) {
                    if fs::remove_dir(d).is_err() {
                        break;
                    }
                }
            }
            for r in &arqs {
                let _ = fs::remove_file(n.dados().join("miniaturas").join(format!("{}.jpg", r.id)));
            }
            let hashes: Vec<_> = arqs.iter().map(|r| format!("{} {}", r.nome, r.sha256)).collect();
            let mut c = n.bd();
            let t = c.transaction()?;
            t.execute("DELETE FROM evidencias WHERE id=?1", [&id])?;
            atividade(&t, s.autor(), "evidencia.excluida_definitivamente", &id, &hashes.join("; "))?;
            t.commit()?;
        }
        _ => return Err(Erro::validacao("Ação desconhecida.")),
    }
    Ok(Value::Null)
}

/// Exporta a evidência em ZIP: arquivos, metadados, complementos e lista de hashes.
pub fn exportar_pacote(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let id = a.texto("id", "evidência")?;
    let destino = PathBuf::from(a.texto("destino", "destino")?);
    let det = detalhe(n, &id)?;
    // O seletor do sistema já confirmou a substituição; grava-se à parte e só então se renomeia.
    let tmp = destino.with_extension("zip.partial");
    let r = (|| -> Res<()> {
        let mut z = zip::ZipWriter::new(fs::File::create(&tmp)?);
        let op = zip::write::SimpleFileOptions::default().large_file(true);
        let mut lista = String::new();
        for r in arquivos_de(n, &id)? {
            let nome = format!("{}/{}", r.categoria, r.nome);
            z.start_file(&nome, op)?;
            let mut f = fs::File::open(&r.caminho)?;
            std::io::copy(&mut f, &mut z)?;
            let h = sha256_arquivo(&r.caminho)?.0;
            if h != r.sha256 {
                return Err(Erro::novo("integridade", format!("{} não confere com o hash registrado.", r.nome)));
            }
            lista += &format!("{h}  {nome}\n");
        }
        let (texto, mh): (String, String) =
            n.bd().query_row("SELECT metadados,metadados_sha256 FROM evidencias WHERE id=?1", [&id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?;
        z.start_file("metadados.json", op)?;
        z.write_all(texto.as_bytes())?;
        lista += &format!("{mh}  metadados.json\n");
        let comp =
            serde_json::to_vec_pretty(&json!({"descricao": det["descricao"], "observacoes": det["observacoes"],
            "cliente": det["cliente"], "processo": det["processo"], "alteracoes": det["alteracoes"]}))?;
        z.start_file("complementos.json", op)?;
        z.write_all(&comp)?;
        lista += &format!("{}  complementos.json\n", sha256_bytes(&comp));
        z.start_file("SHA256SUMS.txt", op)?;
        z.write_all(lista.as_bytes())?;
        z.finish()?.sync_all()?;
        fs::rename(&tmp, &destino)?;
        Ok(())
    })();
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r?;
    let h = sha256_arquivo(&destino)?.0;
    atividade(&n.bd(), s.autor(), "evidencia.exportada", &id, &format!("{} SHA-256 {h}", destino.display()))?;
    Ok(json!({"caminho": destino, "sha256": h}))
}

pub fn exportar_csv(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let destino = a.texto("destino", "destino")?;
    let filtros = v.get("filtros").cloned().unwrap_or(json!({}));
    let (w, p) = filtro(&s, &Args(&filtros));
    let campo = |t: &str| {
        // Evita que planilhas interpretem o texto como fórmula.
        let t = if t.starts_with(['=', '+', '-', '@', '\t']) { format!("'{t}") } else { t.to_string() };
        format!("\"{}\"", t.replace('"', "\"\""))
    };
    let mut o = String::from("\u{feff}Identificador;Data e hora;Tipo;Título;URL;Domínio;IP público;Cliente;Processo;Descrição;Responsável;SHA-256 dos originais\r\n");
    let mut q = 0;
    {
        let c = n.bd();
        let mut st = c.prepare(&format!("SELECT {COLUNAS},(SELECT group_concat(nome||' '||sha256,' | ') FROM arquivos x WHERE x.evidencia_id=e.id AND categoria='original') {DE} {w} ORDER BY e.criada_em DESC"))?;
        let mut l = st.query(params_from_iter(&p))?;
        while let Some(r) = l.next()? {
            let t = |i| r.get::<_, Option<String>>(i).map(Option::unwrap_or_default);
            let linha = [t(0)?, t(1)?, t(2)?, t(5)?, t(3)?, t(4)?, t(11)?, t(7)?, t(8)?, t(9)?, t(6)?, t(13)?];
            o += &linha.iter().map(|x| campo(x)).collect::<Vec<_>>().join(";");
            o += "\r\n";
            q += 1;
        }
    }
    fs::write(&destino, o)?;
    atividade(&n.bd(), s.autor(), "biblioteca.exportada", &destino, &format!("{q} registro(s)"))?;
    Ok(json!({"caminho": destino, "quantidade": q}))
}

pub fn painel(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let (w, p) = filtro(&s, &a);
    let c = n.bd();
    let um = |sel: &str| -> Res<i64> {
        Ok(c.query_row(&format!("SELECT {sel} {DE} {w}"), params_from_iter(&p), |r| r.get(0))?)
    };
    let grupo = |col: &str, ordem: &str, lim: i64| -> Res<Vec<Value>> {
        let mut st = c.prepare(&format!(
            "SELECT {col} g,COUNT(*) q {DE} {w} AND IFNULL({col},'')<>'' GROUP BY g ORDER BY {ordem} LIMIT {lim}"
        ))?;
        let l = st
            .query_map(params_from_iter(&p), |r| {
                Ok(json!({"nome": r.get::<_,String>(0)?, "total": r.get::<_,i64>(1)?}))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(l)
    };
    let mut st = c.prepare(&format!("SELECT {COLUNAS} {DE} {w} ORDER BY e.criada_em DESC LIMIT 6"))?;
    let recentes = st.query_map(params_from_iter(&p), resumo)?.collect::<Result<Vec<_>, _>>()?;
    let sem_verificacao =
        um("COUNT(*) FILTER(WHERE NOT EXISTS(SELECT 1 FROM verificacoes x WHERE x.evidencia_id=e.id))")?;
    let usuarios: i64 = c.query_row("SELECT COUNT(*) FROM usuarios WHERE ativo=1", [], |r| r.get(0))?;
    let ult: Option<Value> = c
        .query_row("SELECT quando,resultado FROM backups ORDER BY quando DESC LIMIT 1", [], |r| {
            Ok(json!({"quando": r.get::<_,String>(0)?, "resultado": r.get::<_,String>(1)?}))
        })
        .optional()?;
    let mut meses = grupo("substr(e.criada_local,1,7)", "g DESC", 12)?;
    meses.reverse();
    Ok(json!({
        "evidencias": um("COUNT(*)")?, "dominios": um("COUNT(DISTINCT e.dominio)")?,
        "clientes": um("COUNT(DISTINCT NULLIF(k.cliente,''))")?, "processos": um("COUNT(DISTINCT NULLIF(k.processo,''))")?,
        "usuarios": usuarios, "sem_verificacao": sem_verificacao, "ultimo_backup": ult,
        "por_mes": meses, "por_dominio": grupo("e.dominio", "q DESC, g", 6)?, "recentes": recentes
    }))
}

pub fn atividades(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let a = Args(v);
    let t = format!("%{}%", a.opt("texto").unwrap_or_default());
    let lim = a.int("limite").unwrap_or(100).clamp(1, 1000);
    let (de, ate) = (a.opt("de").unwrap_or_default(), a.opt("ate").unwrap_or_else(|| "9999".into()) + "T99");
    let c = n.bd();
    let mut st = c.prepare(
        "SELECT seq,quando,usuario_nome,acao,alvo,detalhe FROM atividades WHERE (?1 OR usuario_id=?2)
         AND (alvo LIKE ?3 OR acao LIKE ?3 OR detalhe LIKE ?3 OR usuario_nome LIKE ?3) AND quando>=?4 AND quando<=?5
         ORDER BY seq DESC LIMIT ?6",
    )?;
    let l = st
        .query_map(params![s.admin, s.id, t, de, ate, lim], |r| {
            Ok(json!({"seq": r.get::<_,i64>(0)?, "quando": r.get::<_,String>(1)?, "usuario": r.get::<_,String>(2)?,
            "acao": r.get::<_,String>(3)?, "alvo": r.get::<_,String>(4)?, "detalhe": r.get::<_,String>(5)?}))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(l.into())
}

/// Cópia dos dados pessoais do titular (LGPD, art. 18).
pub fn meus_dados(n: &Nucleo, v: &Value) -> Res<Value> {
    let s = n.exigir()?;
    let destino = Args(v).texto("destino", "destino")?;
    let perfil = crate::usuarios::perfil(n)?;
    let total: i64 = n.bd().query_row("SELECT COUNT(*) FROM evidencias WHERE usuario_id=?1", [&s.id], |r| r.get(0))?;
    let mut m = Map::new();
    m.insert("exportado_em".into(), agora().into());
    m.insert("perfil".into(), perfil);
    m.insert("evidencias_registradas".into(), total.into());
    m.insert("atividades".into(), atividades(n, &json!({"texto": s.nome, "limite": 1000}))?);
    fs::write(&destino, serde_json::to_vec_pretty(&m)?)?;
    privado(Path::new(&destino));
    atividade(&n.bd(), s.autor(), "dados_pessoais.exportados", &s.id, "")?;
    Ok(json!({"caminho": destino}))
}
