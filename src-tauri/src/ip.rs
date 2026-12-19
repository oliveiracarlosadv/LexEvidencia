//! Consulta do IP público da conexão. Única transmissão externa feita pelo aplicativo.
use crate::util::agora;
use serde_json::{json, Value};
use std::{net::IpAddr, time::Duration};

const SERVICOS: [&str; 3] = ["https://api.ipify.org", "https://checkip.amazonaws.com", "https://icanhazip.com"];

pub fn consultar() -> Value {
    consultar_em(&SERVICOS)
}

pub fn desativado() -> Value {
    json!({"situacao": "nao_consultado", "consultado_em": agora(),
        "motivo": "A consulta está desativada nas configurações."})
}

fn consultar_em(servicos: &[&str]) -> Value {
    let ag: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(6)))
        .user_agent("LexEvidencia")
        .build()
        .into();
    let mut falhas = vec![];
    for s in servicos {
        let r = ag.get(*s).call().map_err(|e| e.to_string()).and_then(|mut r| {
            let hora = r.headers().get("date").and_then(|d| d.to_str().ok()).map(String::from);
            let t = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
            let ip: IpAddr = t.trim().parse().map_err(|_| "resposta não contém um endereço IP".to_string())?;
            Ok((ip, hora))
        });
        match r {
            Ok((ip, hora)) => {
                return json!({"situacao": "obtido", "endereco": ip.to_string(),
                "versao": if ip.is_ipv4() {"IPv4"} else {"IPv6"}, "consultado_em": agora(),
                "servico": s, "hora_informada_pelo_servico": hora})
            }
            Err(e) => falhas.push(format!("{s}: {e}")),
        }
    }
    json!({"situacao": "indisponivel", "consultado_em": agora(),
        "motivo": "Sem conexão com a internet ou serviço de consulta fora do ar.", "detalhe": falhas})
}

#[cfg(test)]
mod testes {
    #[test]
    fn falha_nao_inventa_endereco() {
        let v = super::consultar_em(&["http://127.0.0.1:9"]);
        assert_eq!(v["situacao"], "indisponivel");
        assert!(v.get("endereco").is_none());
    }
}
