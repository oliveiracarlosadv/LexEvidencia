# Como contribuir

Relatos de problemas, sugestões, correções e melhorias na documentação são bem-vindos.

## Relatar um problema

Abra uma [issue](https://github.com/oliveiracarlosadv/LexEvidencia/issues) com a versão do aplicativo, o sistema operacional, os passos e o resultado esperado. Não anexe evidências reais, backups, relatórios ou dados pessoais. Falhas de segurança seguem o [SECURITY.md](SECURITY.md).

## Preparar o ambiente

Siga a seção "Executar a partir do código" do [README](README.md).

Para trabalhar na interface com um navegador comum e o núcleo real, use a ponte de desenvolvimento, sempre com dados de teste:

```bash
npm run ponte -- -- /tmp/lex-teste
```

Em outro terminal:

```bash
npm run dev
```

A ponte atende só em `127.0.0.1` e não entra no aplicativo distribuído. Se uma tela ficar sem resposta, recarregue a página: o servidor HTTP da ponte pode deixar uma conexão esperando. O aplicativo instalado não usa esse servidor.

## Regras do projeto

- **Originais são intocáveis.** Nenhuma mudança pode alterar, substituir ou recomprimir um arquivo original.
- **Não invente dados.** Se uma informação não foi obtida, registre-a em `nao_coletados` com o motivo.
- **As regras ficam no núcleo.** A interface não decide permissão nem acessa o disco.
- **Nada sai do computador** sem autorização expressa do usuário.
- **Dependências** precisam de licença compatível com a MIT. Depois de mudá-las, rode `npm run licencas`.
- **Textos** em português brasileiro, diretos e sem jargão.

## Antes de enviar

```bash
npm run build
npm test
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

Inclua um teste para cada regra nova ou falha corrigida. Use commits pequenos, com mensagem descritiva, e explique no pull request o motivo da mudança.

Ao contribuir, você concorda em licenciar seu código sob a [MIT](LICENSE).
