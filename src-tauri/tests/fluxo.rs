//! Testes de integração do núcleo, em pastas temporárias e com dados de teste.
use chrono::Utc;
use lex_evidencia::{
    api::{binario, executar},
    backup,
    evidencias::{codificar_png, registrar, ArquivoCapturado, Captura},
    navegador,
    nucleo::Nucleo,
    util,
};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

struct Amb {
    _d: tempfile::TempDir,
    base: PathBuf,
    n: Nucleo,
}

fn usuario(email: &str) -> Value {
    json!({"nome": "Pessoa de Teste", "cpf": "529.982.247-25", "profissao": "Advocacia", "registro": "12345", "orgao": "OAB",
        "uf": "PA", "email": email, "telefone": "(91) 99999-0000"})
}

fn vazio() -> Amb {
    let d = tempfile::tempdir().unwrap();
    let base = util::sem_prefixo_longo(&fs::canonicalize(d.path()).unwrap());
    for p in ["disco", "disco2", "bk"] {
        fs::create_dir(base.join(p)).unwrap();
    }
    let n = Nucleo::abrir(&base.join("app")).unwrap();
    Amb { _d: d, base, n }
}
fn novo() -> Amb {
    let a = vazio();
    ok(&a, "definir_pasta_inicial", json!({"caminho": a.base.join("disco")}));
    ok(&a, "registrar", usuario("admin@teste.invalid"));
    ok(&a, "salvar_configuracao", json!({"chave": "consultar_ip", "valor": "nao"}));
    a
}
fn ok(a: &Amb, c: &str, v: Value) -> Value {
    executar(&a.n, c, &v).unwrap_or_else(|e| panic!("{c}: {e:?}"))
}
fn entrar(a: &Amb, email: &str) -> Value {
    let id: String = a.n.bd().query_row("SELECT id FROM usuarios WHERE email=?1", [email], |r| r.get(0)).unwrap();
    ok(a, "entrar", json!({"id": id}))
}
fn erro(a: &Amb, c: &str, v: Value) -> &'static str {
    match executar(&a.n, c, &v) {
        Ok(r) => panic!("{c} deveria falhar: {r}"),
        Err(e) => e.codigo,
    }
}
fn capturar(a: &Amb, altura: u32) -> String {
    let img = image::RgbaImage::from_fn(300, altura, |x, y| image::Rgba([(x % 256) as u8, (y % 256) as u8, 90, 255]));
    let s = a.n.exigir().unwrap();
    let r = registrar(&a.n, &s, Captura {
        tipo: "pagina", momento: Utc::now(),
        arquivos: vec![ArquivoCapturado { nome: "original.png".into(), formato: "png", bytes: codificar_png(&img).unwrap(), dimensao: Some((300, altura)) }],
        url: Some(("http://localhost/caminho?a=1&b=\"#x\"".into(), "navegador")), titulo: Some(("Título #strong[x] $y$".into(), "navegador")),
        ip: json!({"situacao": "indisponivel", "motivo": "Sem conexão (teste)."}), navegador: None, detalhes: json!({}), resolucao: None, nao_coletados: vec![],
    }, &json!({"cliente": "Cliente A", "processo": "0000001-00.2026.8.14.0301", "descricao": "Descrição", "observacoes": ""})).unwrap();
    r["id"].as_str().unwrap().to_string()
}
fn original(a: &Amb, id: &str) -> (String, PathBuf) {
    let d = ok(a, "evidencia", json!({"id": id}));
    let x = &d["arquivos"][0];
    let aid = x["id"].as_str().unwrap().to_string();
    let p = lex_evidencia::evidencias::arquivo(&a.n, &aid).unwrap().caminho;
    (aid, p)
}
fn liberar(p: &Path) {
    let mut m = fs::metadata(p).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    m.set_readonly(false);
    fs::set_permissions(p, m).unwrap();
}

#[test]
fn cadastro_e_autenticacao() {
    let a = vazio();
    assert_eq!(erro(&a, "registrar", usuario("x@teste.invalid")), "sem_pasta");
    ok(&a, "definir_pasta_inicial", json!({"caminho": a.base.join("disco")}));
    for p in ["EVIDENCIAS", "RELATORIOS", "IMAGENS", "DOCUMENTOS", "BACKUPS", "PERFIL", "CONFIGURACOES"] {
        assert!(a.base.join("disco/LEX_EVIDENCIA").join(p).is_dir());
    }
    let mut ruim = usuario("x@teste.invalid");
    ruim["cpf"] = "123.456.789-00".into();
    assert_eq!(erro(&a, "registrar", ruim), "validacao");
    ok(&a, "registrar", usuario("Admin@Teste.invalid"));
    assert_eq!(ok(&a, "perfil", json!({}))["cpf"], "52998224725");
    ok(&a, "sair", json!({}));
    for c in [
        "perfil",
        "painel",
        "evidencias",
        "armazenamento",
        "registrar",
        "executar_backup",
        "inspecionar_backup",
        "restaurar_backup",
        "relatorios",
        "fontes",
        "capturar_tela",
        "navegador",
    ] {
        assert_eq!(erro(&a, c, json!({"autorizado": true})), "sessao", "{c}");
    }
    assert_eq!(erro(&a, "definir_pasta_inicial", json!({"caminho": a.base.join("disco2")})), "permissao");
    // Com um só usuário, abre direto. Com mais de um, é preciso escolher, e desativado não entra.
    assert_eq!(ok(&a, "estado", json!({}))["usuarios"].as_array().unwrap().len(), 1);
    let eu = ok(&a, "entrar", json!({}));
    assert_eq!((eu["cpf"].as_str(), eu["papel"].as_str()), (Some("52998224725"), Some("administrador")));
    let outro = ok(&a, "registrar", usuario("prof@teste.invalid"))["id"].clone();
    ok(&a, "sair", json!({}));
    assert_eq!(erro(&a, "entrar", json!({})), "validacao");
    assert_eq!(erro(&a, "entrar", json!({"id": "x"})), "inativo");
    entrar(&a, "admin@teste.invalid");
    ok(&a, "administrar_usuario", json!({"id": outro, "acao": "desativar"}));
    ok(&a, "sair", json!({}));
    assert_eq!(erro(&a, "entrar", json!({"id": outro})), "inativo");
    ok(&a, "entrar", json!({}));
}

/// Cadastro feito na versão com senha, com a senha e o código perdidos.
#[test]
fn cadastro_antigo_abre_sem_senha() {
    let a = novo();
    let id = capturar(&a, 200);
    a.n.bd()
        .execute_batch(
            "DROP TABLE usuarios_contato;
             UPDATE usuarios SET senha_hash='$argon2id$x', senha_sal='s', chave_senha='c', recuperacao_sal='r',
             chave_recuperacao='k', cpf_cifrado='cifrado', telefone_cifrado='cifrado', falhas=9,
             bloqueado_ate='2999-01-01T00:00:00Z';",
        )
        .unwrap();
    let Amb { _d, base, n } = a;
    drop(n);
    let a = Amb { n: Nucleo::abrir(&base.join("app")).unwrap(), _d, base };
    let p = ok(&a, "entrar", json!({}));
    assert!(p["cpf"].is_null() && p["telefone"].is_null());
    assert_eq!(p["cpf_mascarado"], "***.982.247-**");
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["integra"], true);
    ok(&a, "gerar_relatorio", json!({"ids": [id]}));
    let p = ok(&a, "atualizar_perfil", usuario("admin@teste.invalid"));
    assert_eq!(p["cpf"], "52998224725");
    let resto: i64 = a
        .n
        .bd()
        .query_row("SELECT COUNT(*) FROM usuarios WHERE senha_hash<>'' OR cpf_cifrado IS NOT NULL", [], |r| r.get(0))
        .unwrap();
    assert_eq!(resto, 0);
    assert!(ok(&a, "conferir_atividades", json!({}))["falha"].is_null());
}

#[test]
fn controle_de_acesso() {
    let a = novo();
    let id = capturar(&a, 200);
    ok(&a, "registrar", usuario("prof@teste.invalid"));
    ok(&a, "sair", json!({}));
    let p = entrar(&a, "prof@teste.invalid");
    assert_eq!(p["papel"], "profissional");
    assert_eq!(ok(&a, "evidencias", json!({}))["total"], 0);
    for (c, v) in [
        ("evidencia", json!({"id": id})),
        ("verificar", json!({"id": id})),
        ("excluir", json!({"id": id, "acao": "lixeira"})),
        ("gerar_relatorio", json!({"ids": [id]})),
        ("usuarios", json!({})),
        ("salvar_escritorio", json!({"nome": "X"})),
        ("alterar_pasta", json!({"caminho": a.base.join("disco2"), "modo": "manter"})),
        ("executar_backup", json!({})),
        ("registrar", usuario("z@teste.invalid")),
        ("salvar_configuracao", json!({"chave": "backup_ao_encerrar", "valor": "sim"})),
    ] {
        assert_eq!(erro(&a, c, v), "permissao", "{c}");
    }
}

#[test]
fn integridade_e_originais() {
    let a = novo();
    let id = capturar(&a, 200);
    let (aid, p) = original(&a, &id);
    assert!(p.to_string_lossy().contains(&id));
    let antes = fs::read(&p).unwrap();
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["integra"], true);

    // Complementos não tocam nos originais e deixam histórico.
    let d = ok(
        &a,
        "complementar",
        json!({"id": id, "cliente": "Cliente B", "descricao": "Nova", "processo": "", "observacoes": "obs"}),
    );
    assert_eq!(d["cliente"], "Cliente B");
    assert_eq!(d["alteracoes"].as_array().unwrap().len(), 4);
    let png = binario(&a.n, "arquivo", &aid).unwrap();
    use base64::Engine;
    let anot = ok(
        &a,
        "salvar_anotada",
        json!({"arquivo": aid, "png": base64::engine::general_purpose::STANDARD.encode(&png)}),
    );
    assert!(anot["caminho"].as_str().unwrap().contains("IMAGENS"));
    assert_eq!(fs::read(&p).unwrap(), antes);
    assert!(a.n.bd().execute("UPDATE arquivos SET sha256='x'", []).is_err());
    assert!(a.n.bd().execute("UPDATE evidencias SET url='x'", []).is_err());
    assert!(a.n.bd().execute("DELETE FROM atividades", []).is_err());
    assert!(ok(&a, "conferir_atividades", json!({}))["falha"].is_null());

    // Um único byte alterado é detectado e aparece no relatório.
    liberar(&p);
    let mut b = antes.clone();
    *b.last_mut().unwrap() ^= 1;
    fs::write(&p, b).unwrap();
    let v = ok(&a, "verificar", json!({"id": id}));
    assert_eq!((v["integra"].as_bool(), v["itens"][0]["situacao"].as_str()), (Some(false), Some("alterado")));
    assert_ne!(erro(&a, "exportar_pacote", json!({"id": id, "destino": a.base.join("x.zip")})), "");
    assert!(!a.base.join("x.zip").exists());
    fs::remove_file(&p).unwrap();
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["itens"][0]["situacao"], "ausente");
}

#[test]
fn relatorios_e_exportacao() {
    let a = novo();
    ok(
        &a,
        "salvar_escritorio",
        json!({"nome": "Escritório de Teste", "cnpj": "11.222.333/0001-81", "oab": "OAB/PA 12345", "cor_primaria": "#123456"}),
    );
    assert_eq!(ok(&a, "escritorio", json!({}))["oab"], "OAB/PA 12345");
    let logo = a.base.join("logo.svg");
    fs::write(&logo, r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 5"><rect width="10" height="5" fill="#123456"/></svg>"##).unwrap();
    ok(&a, "definir_logo", json!({"caminho": logo}));
    let (x, y) = (capturar(&a, 200), capturar(&a, 1500));
    let r = ok(&a, "gerar_relatorio", json!({"ids": [x, y]}));
    assert_eq!(r["arquivos"].as_array().unwrap().len(), 2);
    let p = r["arquivos"][1]["caminho"].as_str().unwrap();
    let b = fs::read(p).unwrap();
    assert!(b.starts_with(b"%PDF") && b.len() > 10_000);
    // Pasta inexistente é recusada antes de gerar. A escolhida recebe cópias idênticas e é lembrada.
    let total = || ok(&a, "relatorios", json!({})).as_array().unwrap().len();
    assert_eq!(erro(&a, "gerar_relatorio", json!({"ids": [x], "pasta": a.base.join("nao-existe")})), "ausente");
    assert_eq!(total(), 2);
    assert!(ok(&a, "pasta_pdf", json!({}))["pasta"].is_null());
    let escolhida = a.base.join("disco2");
    let r = ok(&a, "gerar_relatorio", json!({"ids": [x, y], "pasta": escolhida}));
    for (i, nome) in r["arquivos"].as_array().unwrap().iter().zip(["Descrição.pdf", "Descrição (2).pdf"]) {
        assert_eq!(fs::read(escolhida.join(nome)).unwrap(), fs::read(i["caminho"].as_str().unwrap()).unwrap());
    }
    // O PDF leva o nome do motivo. Nomes repetidos são numerados, e nada é substituído.
    let mut nomes: Vec<_> =
        fs::read_dir(&escolhida).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
    nomes.sort();
    assert_eq!(nomes, ["Descrição (2).pdf", "Descrição.pdf"].map(String::from));
    assert_eq!(ok(&a, "pasta_pdf", json!({}))["pasta"], json!(escolhida));
    let c = ok(&a, "gerar_relatorio", json!({"ids": [x, y], "consolidado": true, "pasta": a.base.join("bk")}));
    assert_eq!(c["arquivos"].as_array().unwrap().len(), 1);
    assert_eq!(fs::read_dir(a.base.join("bk")).unwrap().count(), 1);
    if let Ok(d) = std::env::var("LEX_SALVAR_PDF") {
        fs::copy(c["arquivos"][0]["caminho"].as_str().unwrap(), d).unwrap();
    }
    assert_eq!(ok(&a, "verificar", json!({"id": x}))["integra"], true);
    ok(&a, "exportar_pacote", json!({"id": x, "destino": a.base.join("p.zip")}));
    let z = zip::ZipArchive::new(fs::File::open(a.base.join("p.zip")).unwrap()).unwrap();
    assert!(z.file_names().any(|f| f == "SHA256SUMS.txt"));
    assert_eq!(
        ok(&a, "exportar_csv", json!({"destino": a.base.join("l.csv"), "filtros": {"cliente": "Cliente A"}}))
            ["quantidade"],
        2
    );
}

#[test]
fn filtros_e_exclusao() {
    let a = novo();
    let id = capturar(&a, 200);
    let q = |v: Value| ok(&a, "evidencias", v)["total"].as_i64().unwrap();
    assert_eq!(q(json!({"texto": "cliente a"})), 1);
    assert_eq!(q(json!({"texto": "100%"})), 0);
    assert_eq!(q(json!({"dominio": "localhost"})), 1);
    assert_eq!(q(json!({"ate": "2000-01-01"})), 0);
    assert_eq!(ok(&a, "painel", json!({}))["evidencias"], 1);
    let (_, p) = original(&a, &id);
    assert_eq!(erro(&a, "excluir", json!({"id": id, "acao": "definitiva", "confirmacao": id})), "validacao");
    ok(&a, "excluir", json!({"id": id, "acao": "lixeira"}));
    assert_eq!((q(json!({})), q(json!({"excluidas": true}))), (0, 1));
    assert!(p.exists());
    assert_eq!(erro(&a, "excluir", json!({"id": id, "acao": "definitiva", "confirmacao": "sim"})), "validacao");
    ok(&a, "excluir", json!({"id": id, "acao": "definitiva", "confirmacao": id}));
    assert!(!p.exists());
    assert!(ok(&a, "conferir_atividades", json!({}))["falha"].is_null());
}

#[test]
fn backup_e_restauracao() {
    let a = novo();
    let id = capturar(&a, 200);
    ok(&a, "definir_pasta_backup", json!({"caminho": a.base.join("bk")}));
    assert!(backup::vencido(&a.n, Utc::now()).unwrap());
    let b = ok(&a, "executar_backup", json!({}));
    assert_eq!(b["resultado"], "concluido", "{b}");
    assert!(!backup::vencido(&a.n, Utc::now()).unwrap());
    assert!(backup::vencido(&a.n, Utc::now() + chrono::Duration::days(8)).unwrap());
    let zip = PathBuf::from(b["destino"].as_str().unwrap());

    // Instalação nova, em outro disco.
    let z = vazio();
    ok(&z, "definir_pasta_inicial", json!({"caminho": z.base.join("disco")}));
    let i = ok(&z, "inspecionar_backup", json!({"caminho": zip}));
    assert_eq!((i["dados"]["evidencias"].as_i64(), i["conflitos"].as_i64()), (Some(1), Some(0)), "{i}");
    assert_eq!(erro(&z, "restaurar_backup", json!({"caminho": zip})), "validacao");
    ok(&z, "restaurar_backup", json!({"caminho": zip, "confirmado": true}));
    entrar(&z, "admin@teste.invalid");
    assert_eq!(ok(&z, "verificar", json!({"id": id}))["integra"], true);
    assert!(ok(&z, "conferir_atividades", json!({}))["falha"].is_null());

    // Conflito: o arquivo existente só é trocado com autorização e fica preservado ao lado.
    let (_, p) = original(&a, &id);
    liberar(&p);
    fs::write(&p, b"alterado").unwrap();
    let outra = capturar(&a, 100);
    assert_eq!(ok(&a, "inspecionar_backup", json!({"caminho": zip}))["conflitos"], 1);
    ok(&a, "restaurar_backup", json!({"caminho": zip, "confirmado": true}));
    assert_eq!(fs::read(&p).unwrap(), b"alterado");
    entrar(&a, "admin@teste.invalid");
    assert_eq!(erro(&a, "evidencia", json!({"id": outra})), "nao_encontrado");
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["integra"], false);
    ok(&a, "restaurar_backup", json!({"caminho": zip, "confirmado": true, "substituir_conflitos": true}));
    entrar(&a, "admin@teste.invalid");
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["integra"], true);
    let guardado = fs::read_dir(p.parent().unwrap())
        .unwrap()
        .any(|e| e.unwrap().file_name().to_string_lossy().contains("antes-da-restauracao"));
    assert!(guardado);

    // Backup adulterado é recusado.
    let mut bytes = fs::read(&zip).unwrap();
    let meio = bytes.len() / 3;
    bytes[meio] ^= 0xff;
    let ruim = a.base.join("ruim.zip");
    fs::write(&ruim, bytes).unwrap();
    assert!(executar(&a.n, "inspecionar_backup", &json!({"caminho": ruim})).is_err());
}

#[test]
fn migracao_de_pasta() {
    let a = novo();
    let id = capturar(&a, 200);
    let (_, p) = original(&a, &id);
    let hoje = chrono::Local::now().format("%Y-%m-%d").to_string();
    let caso =
        a.base.join("disco/LEX_EVIDENCIA/EVIDENCIAS").join("0000001-00.2026.8.14.0301").join(hoje).join("Descrição");
    assert_eq!(p, caso.join(&id).join("original.png"));
    // Mudar o processo depois não move os originais.
    ok(&a, "complementar", json!({"id": id, "processo": "outro", "descricao": "novo motivo"}));
    assert_eq!(original(&a, &id).1, p);
    assert_eq!(erro(&a, "alterar_pasta", json!({"caminho": a.base.join("disco"), "modo": "copiar"})), "validacao");
    // Um arquivo diferente no destino impede a cópia e nada muda.
    let rel = p.strip_prefix(a.base.join("disco")).unwrap().to_path_buf();
    let rival = a.base.join("disco2").join(&rel);
    fs::create_dir_all(rival.parent().unwrap()).unwrap();
    fs::write(&rival, b"outro").unwrap();
    assert_eq!(erro(&a, "alterar_pasta", json!({"caminho": a.base.join("disco2"), "modo": "copiar"})), "conflito");
    assert_eq!(fs::read(&rival).unwrap(), b"outro");
    fs::remove_file(&rival).unwrap();
    ok(&a, "alterar_pasta", json!({"caminho": a.base.join("disco2"), "modo": "copiar"}));
    assert!(p.exists() && rival.exists());
    assert_eq!(original(&a, &id).1, rival);
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["integra"], true);

    // Manter: registros antigos ficam onde estão; novos vão para a nova pasta.
    let c = a.base.join("disco3");
    fs::create_dir(&c).unwrap();
    ok(&a, "alterar_pasta", json!({"caminho": c, "modo": "manter"}));
    let nova = capturar(&a, 200);
    assert!(original(&a, &nova).1.starts_with(&c));
    assert!(original(&a, &id).1.starts_with(a.base.join("disco2")));
    let b = ok(&a, "executar_backup", json!({}));
    assert_eq!(b["resultado"], "concluido", "{b}");
    // Disco desconectado: o backup avisa que ficou parcial e a captura é recusada.
    fs::rename(a.base.join("disco2"), a.base.join("fora")).unwrap();
    assert_eq!(ok(&a, "executar_backup", json!({}))["resultado"], "parcial");
    assert!(!ok(&a, "armazenamento", json!({}))["alertas"].as_array().unwrap().is_empty());
    let ev = c.join("LEX_EVIDENCIA/EVIDENCIAS");
    fs::rename(&ev, c.join("fora")).unwrap();
    assert_eq!(erro(&a, "capturar_pagina", json!({"autorizado": true})), "pasta_indisponivel");
}

fn banco_em(p: &Path) -> PathBuf {
    p.join("LEX_EVIDENCIA/DADOS/lex-evidencia.sqlite")
}

#[test]
fn tudo_fica_na_pasta_escolhida() {
    let Amb { _d, base, n } = novo();
    let a = Amb { _d, base: base.clone(), n };
    let id = capturar(&a, 200);
    ok(&a, "salvar_cliente", json!({"nome": "Cliente A"}));
    let app = base.join("app");
    assert!(banco_em(&base.join("disco")).is_file() && !app.join("lex-evidencia.sqlite").exists());

    // Trocar de pasta leva o banco junto e guarda o anterior com outro nome.
    ok(&a, "alterar_pasta", json!({"caminho": base.join("disco2"), "modo": "copiar"}));
    assert!(banco_em(&base.join("disco2")).is_file() && !banco_em(&base.join("disco")).exists());
    assert_eq!(fs::read_dir(base.join("disco/LEX_EVIDENCIA/DADOS")).unwrap().count(), 1);
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["integra"], true);
    let Amb { _d, n, .. } = a;
    drop(n);

    // Disco ausente: avisa, recusa os comandos e não cria um banco vazio.
    fs::rename(base.join("disco2"), base.join("mudou")).unwrap();
    let a = Amb { _d, base: base.clone(), n: Nucleo::abrir(&app).unwrap() };
    assert!(ok(&a, "estado", json!({}))["pasta_ausente"]["caminho"].as_str().unwrap().contains("disco2"));
    assert_eq!(erro(&a, "registrar", usuario("x@teste.invalid")), "pasta_indisponivel");
    assert_eq!(erro(&a, "localizar_pasta", json!({})), "pasta_indisponivel");
    assert!(!base.join("disco2").exists());

    // Pasta em novo lugar: volta com os mesmos dados e os originais no caminho atual.
    ok(&a, "localizar_pasta", json!({"caminho": base.join("mudou")}));
    entrar(&a, "admin@teste.invalid");
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["integra"], true);
    assert!(original(&a, &id).1.starts_with(base.join("mudou")));
    assert_eq!(ok(&a, "clientes", json!({}))[0]["evidencias"], 1);

    // Outra instalação que escolhe a mesma pasta encontra os dados existentes.
    let Amb { _d, n, .. } = a;
    drop(n);
    let b = Amb { _d, base: base.clone(), n: Nucleo::abrir(&base.join("app2")).unwrap() };
    assert_eq!(ok(&b, "definir_pasta_inicial", json!({"caminho": base.join("mudou")}))["existente"], true);
    entrar(&b, "admin@teste.invalid");
    assert_eq!(ok(&b, "conferir_atividades", json!({}))["falha"], Value::Null);
}

#[test]
fn banco_da_versao_anterior_vai_para_a_pasta() {
    let a = novo();
    let id = capturar(&a, 200);
    let Amb { _d, base, n } = a;
    drop(n);
    // Reproduz a 0.1.0: banco em modo WAL na pasta do sistema, sem endereço gravado nem tabela de clientes.
    let app = base.join("app");
    let antigo = app.join("lex-evidencia.sqlite");
    fs::rename(banco_em(&base.join("disco")), &antigo).unwrap();
    fs::remove_file(app.join("pasta.json")).unwrap();
    rusqlite::Connection::open(&antigo)
        .unwrap()
        .execute_batch("PRAGMA journal_mode=WAL; DROP TABLE clientes; UPDATE configuracoes SET valor=valor;")
        .unwrap();

    // Com o disco desconectado, nada muda.
    fs::rename(base.join("disco"), base.join("longe")).unwrap();
    drop(Nucleo::abrir(&app).unwrap());
    assert!(antigo.is_file());
    fs::rename(base.join("longe"), base.join("disco")).unwrap();

    let a = Amb { _d, base: base.clone(), n: Nucleo::abrir(&app).unwrap() };
    assert!(banco_em(&base.join("disco")).is_file() && !antigo.exists());
    // O banco antigo é preservado com outro nome.
    let guardado =
        fs::read_dir(&app).unwrap().any(|f| f.unwrap().file_name().to_string_lossy().starts_with("banco-movido-"));
    assert!(guardado);
    entrar(&a, "admin@teste.invalid");
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["integra"], true);
    assert_eq!(ok(&a, "conferir_atividades", json!({}))["falha"], Value::Null);
    ok(&a, "salvar_cliente", json!({"nome": "Cliente A"}));
}

#[test]
fn clientes() {
    let a = novo();
    capturar(&a, 200);
    let dados = json!({"nome": "Cliente A", "documento": "529.982.247-25", "telefone": "(91) 99999-0000", "email": "c@teste.invalid"});
    let id = ok(&a, "salvar_cliente", dados.clone())["id"].clone();
    let l = ok(&a, "clientes", json!({}));
    assert_eq!((l[0]["documento"].as_str(), l[0]["evidencias"].as_i64()), (Some("529.982.247-25"), Some(1)));
    for ruim in [
        json!({"nome": ""}),
        json!({"nome": "cliente a"}),
        json!({"nome": "B", "documento": "123"}),
        json!({"nome": "B", "documento": "52998224725"}),
        json!({"nome": "B", "email": "x"}),
    ] {
        assert_eq!(erro(&a, "salvar_cliente", ruim), "validacao");
    }
    ok(&a, "salvar_cliente", json!({"id": id, "nome": "Cliente A", "telefone": "1"}));
    assert_eq!(ok(&a, "clientes", json!({})).as_array().unwrap().len(), 1);
    // O histórico, que é imutável, não guarda dados pessoais do cliente.
    let h = ok(&a, "atividades", json!({"texto": "cliente."}));
    assert_eq!(h.as_array().unwrap().len(), 2);
    assert!(!h.to_string().contains("Cliente A"));

    // Outro profissional não vê nem altera.
    let mut u = usuario("prof@teste.invalid");
    u["papel"] = json!("profissional");
    u["cpf"] = json!("111.444.777-35");
    ok(&a, "registrar", u);
    entrar(&a, "prof@teste.invalid");
    assert_eq!(ok(&a, "clientes", json!({})), json!([]));
    assert_eq!(erro(&a, "salvar_cliente", json!({"id": id, "nome": "X"})), "ausente");
    assert_eq!(erro(&a, "excluir_cliente", json!({"id": id})), "ausente");
    entrar(&a, "admin@teste.invalid");
    ok(&a, "excluir_cliente", json!({"id": id}));
    assert_eq!(ok(&a, "clientes", json!({})), json!([]));
}

/// Captura real de uma página longa com um navegador Chromium instalado, sem janela.
#[test]
fn captura_de_pagina_completa() {
    let srv = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let porta = srv.server_addr().to_ip().unwrap().port();
    std::thread::spawn(move || {
        for r in srv.incoming_requests() {
            let h = "<!doctype html><meta charset=utf-8><title>Página de teste</title><body style='margin:0'><div style='height:15000px;background:linear-gradient(red,blue)'>início</div><p>fim</p>";
            let _ = r.respond(
                tiny_http::Response::from_string(h)
                    .with_header(tiny_http::Header::from_bytes("Content-Type", "text/html").unwrap()),
            );
        }
    });
    let a = novo();
    let url = format!("http://127.0.0.1:{porta}/pagina?x=1");
    if !navegador::abrir_para_teste(&a.n, &url).unwrap() {
        eprintln!("nenhum navegador Chromium instalado: teste ignorado");
        return;
    }
    let mut aba = Value::Null;
    for _ in 0..50 {
        let e = ok(&a, "navegador", json!({}));
        if let Some(t) = e["abas"].as_array().unwrap().iter().find(|t| t["titulo"] == "Página de teste") {
            aba = t["id"].clone();
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    assert!(aba.is_string(), "aba não abriu");
    assert_eq!(erro(&a, "capturar_pagina", json!({"aba": aba})), "autorizacao");
    let r = ok(&a, "capturar_pagina", json!({"aba": aba, "autorizado": true}));
    let d = ok(&a, "evidencia", json!({"id": r["id"]}));
    let m = &d["metadados"];
    assert_eq!(m["origem"]["url"]["valor"], url.as_str());
    assert_eq!(m["origem"]["titulo"]["valor"], "Página de teste");
    assert_eq!(m["captura"]["pagina"]["status_http"], 200);
    assert!(m["navegador"]["versao"].is_string());
    let alturas: i64 = d["arquivos"].as_array().unwrap().iter().filter_map(|x| x["altura"].as_i64()).sum();
    assert!(alturas >= 15_000, "{alturas}");
    assert!(d["arquivos"].as_array().unwrap().iter().any(|x| x["formato"] == "mhtml"));
    assert_eq!(ok(&a, "verificar", json!({"id": r["id"]}))["integra"], true);

    // A mesma página não abre outra aba. Depois de um encerramento inesperado do aplicativo,
    // o navegador que ficou aberto é reconhecido, e nenhum outro é iniciado.
    assert_eq!(ok(&a, "abrir_navegador", json!({"url": url}))["abas"].as_array().unwrap().len(), 1);
    std::mem::forget(a.n.navegador.lock().unwrap().take());
    let e = ok(&a, "navegador", json!({}));
    assert_eq!((e["aberto"].as_bool(), e["abas"].as_array().unwrap().len()), (Some(true), 1));
    let outra = format!("{url}&y=2");
    for _ in 0..2 {
        ok(&a, "abrir_navegador", json!({"url": outra}));
        for _ in 0..50 {
            if ok(&a, "navegador", json!({}))["abas"].as_array().unwrap().iter().any(|t| t["url"] == outra.as_str()) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    assert_eq!(ok(&a, "navegador", json!({}))["abas"].as_array().unwrap().len(), 2);
    ok(&a, "fechar_navegador", json!({}));
    assert_eq!(ok(&a, "navegador", json!({}))["aberto"], false);
}

/// Como nas redes sociais: só existe o que está perto da tela, com atraso para aparecer, barra fixa
/// no topo e página que cresce ao rolar.
#[test]
fn captura_de_pagina_que_descarrega_conteudo() {
    const PAGINA: &str = r#"<!doctype html><meta charset=utf-8><title>Feed de teste</title><body style="margin:0;background:#fff">
<div style="position:fixed;top:0;left:0;right:0;height:50px;background:rgb(255,0,255);z-index:9"></div><div id=f style="position:relative;height:6000px"></div>
<script>const f=document.getElementById('f');let t;
const p=()=>{const a=Math.floor(scrollY/400)-1,b=Math.ceil((scrollY+innerHeight)/400)+1;
 if(scrollY+innerHeight>f.offsetHeight-800)f.style.height=f.offsetHeight+4000+'px';
 for(const x of [...f.children])if(x.dataset.i<a||x.dataset.i>b)x.remove();
 for(let i=Math.max(0,a);i<=b;i++)if(![...f.children].some(x=>x.dataset.i==i)){const d=document.createElement('div');d.dataset.i=i;d.textContent='Publicação '+i;
  d.style.cssText=`position:absolute;top:${i*400+60}px;left:0;right:0;height:300px;background:rgb(${i*4},100,50)`;f.append(d)}};
p();addEventListener('scroll',()=>{clearTimeout(t);t=setTimeout(p,60)})</script>"#;
    let srv = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let porta = srv.server_addr().to_ip().unwrap().port();
    std::thread::spawn(move || {
        for r in srv.incoming_requests() {
            let h = tiny_http::Header::from_bytes("Content-Type", "text/html").unwrap();
            let _ = r.respond(tiny_http::Response::from_string(PAGINA).with_header(h));
        }
    });
    let a = novo();
    if !navegador::abrir_para_teste(&a.n, &format!("http://127.0.0.1:{porta}/")).unwrap() {
        eprintln!("nenhum navegador Chromium instalado: teste ignorado");
        return;
    }
    let mut aba = Value::Null;
    for _ in 0..50 {
        if let Some(t) =
            ok(&a, "navegador", json!({}))["abas"].as_array().unwrap().iter().find(|t| t["titulo"] == "Feed de teste")
        {
            aba = t["id"].clone();
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    // Interrompida no meio da rolagem e, depois, no meio dos trechos: para logo e não salva nada.
    for espera in [1_500, 9_000] {
        let pedido = std::thread::scope(|t| {
            let h = t.spawn(|| {
                (erro(&a, "capturar_pagina", json!({"aba": aba, "autorizado": true})), std::time::Instant::now())
            });
            std::thread::sleep(std::time::Duration::from_millis(espera));
            assert!(!h.is_finished(), "a captura terminou antes do pedido");
            let pedido = std::time::Instant::now();
            ok(&a, "parar_captura", json!({}));
            let (codigo, fim) = h.join().unwrap();
            assert_eq!(codigo, "parada");
            fim - pedido
        });
        assert!(pedido.as_secs() < 3, "demorou {pedido:?} para parar");
        assert_eq!(ok(&a, "evidencias", json!({}))["total"], 0);
        let gravados = walkdir::WalkDir::new(a.base.join("disco/LEX_EVIDENCIA/EVIDENCIAS"));
        assert_eq!(gravados.into_iter().filter(|e| e.as_ref().unwrap().file_type().is_file()).count(), 0);
    }
    let r = ok(&a, "capturar_pagina", json!({"aba": aba, "autorizado": true}));
    ok(&a, "fechar_navegador", json!({}));
    let d = ok(&a, "evidencia", json!({"id": r["id"]}));
    assert!(d["metadados"]["captura"]["trechos"].as_u64().unwrap() > 10);
    assert!(d["metadados"]["nao_coletados"].to_string().contains("Trecho final"));
    let (mut linhas, mut borda) = (vec![], vec![]);
    let mut escala = 1.0;
    for x in d["arquivos"].as_array().unwrap().iter().filter(|x| x["formato"] == "png") {
        let i =
            image::load_from_memory(&binario(&a.n, "arquivo", x["id"].as_str().unwrap()).unwrap()).unwrap().into_rgb8();
        escala = d["metadados"]["captura"]["pagina"]["escala"].as_f64().unwrap();
        linhas.extend((0..i.height()).map(|y| i.get_pixel(i.width() / 2, y).0));
        borda.extend((0..i.height()).map(|y| i.get_pixel(i.width() - 3, y).0));
    }
    // Sem barra de rolagem em trecho algum: ela mudaria a largura e desalinharia as emendas.
    assert_eq!(linhas, borda);
    let em = |y: f64| linhas[(y * escala) as usize];
    // O feed já cresceu nas capturas interrompidas: vale a altura que ele tinha ao começar esta.
    let altura = (linhas.len() as f64 / escala).round();
    assert_eq!(altura, d["metadados"]["captura"]["altura_capturada_css"].as_f64().unwrap().round());
    assert!((20_000.0..30_000.0).contains(&altura), "{altura}");
    // Todas as publicações presentes, na posição certa, e a barra fixa só no começo.
    for i in 0..49 {
        for y in [70.0, 200.0, 350.0] {
            assert_eq!(em(i as f64 * 400.0 + y), [i * 4, 100, 50], "publicação {i}, linha {y}");
        }
    }
    let barra = linhas.iter().filter(|c| **c == [255, 0, 255]).count() as f64 / escala;
    assert_eq!(barra, 50.0);
    ok(&a, "gerar_relatorio", json!({"ids": [r["id"]]}));
}

/// A pasta some com o aplicativo aberto, volta, some de novo e o usuário começa outra.
#[test]
fn pasta_apagada_com_o_aplicativo_aberto() {
    let a = novo();
    let id = capturar(&a, 200);
    let raiz = PathBuf::from(ok(&a, "estado", json!({}))["pasta"].as_str().unwrap());
    let lixeira = a.base.join("lixeira");
    // O Windows não deixa mover uma pasta com arquivo aberto. Nele, basta o caso da pasta ausente ao abrir.
    if cfg!(windows) {
        return;
    }
    fs::rename(&raiz, &lixeira).unwrap();
    assert_eq!(erro(&a, "salvar_cliente", json!({"nome": "X"})), "pasta_indisponivel");
    let e = ok(&a, "estado", json!({}));
    assert_eq!((&e["pasta_ausente"]["caminho"], &e["sessao"]), (&json!(raiz), &json!(false)));
    assert!(!raiz.exists());

    fs::rename(&lixeira, &raiz).unwrap();
    assert_eq!(erro(&a, "recomecar_inexistente", json!({})), "pasta_indisponivel");
    ok(&a, "localizar_pasta", json!({}));
    assert_eq!(erro(&a, "recomecar", json!({})), "permissao");
    entrar(&a, "admin@teste.invalid");
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["integra"], true);

    fs::rename(&raiz, &lixeira).unwrap();
    assert!(ok(&a, "estado", json!({}))["pasta_ausente"].is_object());
    ok(&a, "recomecar", json!({}));
    let e = ok(&a, "estado", json!({}));
    assert!(e["pasta_ausente"].is_null() && e["pasta"].is_null() && e["tem_usuarios"] == false);
    let outra = a.base.join("outra");
    fs::create_dir(&outra).unwrap();
    assert_eq!(ok(&a, "definir_pasta_inicial", json!({"caminho": outra}))["existente"], false);
    // Antes do novo cadastro, ainda dá para voltar à pasta antiga, que ficou intacta.
    fs::rename(&lixeira, &raiz).unwrap();
    assert_eq!(ok(&a, "definir_pasta_inicial", json!({"caminho": raiz}))["existente"], true);
    entrar(&a, "admin@teste.invalid");
    assert_eq!(ok(&a, "verificar", json!({"id": id}))["integra"], true);
}
