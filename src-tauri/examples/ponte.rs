//! Ponte de desenvolvimento: expõe o núcleo real em 127.0.0.1 para testar a interface em um navegador comum.
//! Não faz parte do aplicativo distribuído. Use com dados de teste: `npm run ponte -- <pasta>`.
use lex_evidencia::{api, backup, nucleo::Nucleo};
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Arc};
use tiny_http::{Header, Method, Request, Response, Server};

const ORIGEM: &str = "http://localhost:1420";

fn main() {
    let dados = std::env::args().nth(1).map(PathBuf::from).expect("informe uma pasta para os dados de teste");
    let n = Arc::new(Nucleo::abrir(&dados).expect("abrir"));
    let s = Server::http("127.0.0.1:1421").expect("porta 1421");
    println!("ponte em http://127.0.0.1:1421");
    // Um pedido por thread, como no aplicativo: parar uma captura depende disso.
    for r in s.incoming_requests() {
        let n = n.clone();
        std::thread::spawn(move || atender(&n, r));
    }
}

fn atender(n: &Nucleo, mut r: Request) {
    let cab = |n: &str, v: &str| Header::from_bytes(n, v).unwrap();
    let cors = [cab("Access-Control-Allow-Origin", ORIGEM), cab("Access-Control-Allow-Headers", "content-type")];
    let veio = r.headers().iter().any(|h| h.field.equiv("Origin") && h.value.as_str() == ORIGEM);
    let mut corpo = String::new();
    let _ = r.as_reader().read_to_string(&mut corpo);
    let (status, bytes) = if *r.method() == Method::Options {
        (204, vec![])
    } else if !veio {
        (403, vec![])
    } else {
        let v: Value = serde_json::from_str(&corpo).unwrap_or(Value::Null);
        let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let saida = match r.url() {
            "/api" if t("cmd") == "teste_backup_vencido" => {
                backup::vencido(n, chrono::Utc::now()).map(|b| json!(b).to_string().into_bytes())
            }
            "/api" => api::executar(n, &t("cmd"), &v["args"]).map(|x| x.to_string().into_bytes()),
            _ => api::binario(n, &t("tipo"), &t("id")),
        };
        match saida {
            Ok(b) => (200, b),
            Err(e) => (400, serde_json::to_vec(&e).unwrap()),
        }
    };
    let mut resp = Response::from_data(bytes).with_status_code(status);
    for h in cors {
        resp.add_header(h);
    }
    let _ = r.respond(resp);
}
