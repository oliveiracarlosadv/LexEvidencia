# Arquitetura

## Visão geral

```text
Interface (React)  ->  api(cmd, args)  ->  Núcleo (Rust)  ->  SQLite local
                                                          ->  Pasta LEX_EVIDENCIA
                                                          ->  Captura nativa e navegador de coleta
```

A interface não acessa o disco, a rede nem o banco. Ela envia comandos a um único ponto, [`api.rs`](../src-tauri/src/api.rs), e cada função do núcleo confere sessão e permissão. Assim, uma falha na interface não contorna as regras.

## Escolhas

| Tema | Escolha | Motivo |
|---|---|---|
| Desktop | Tauri 2 | Instalador pequeno, permissões restritas e acesso nativo a janelas, diálogos e discos. |
| Banco | SQLite em `LEX_EVIDENCIA/DADOS`, sem WAL e com gravação síncrona | Tudo fica na pasta do usuário. Um arquivo único reduz o risco em discos externos e pastas sincronizadas. A troca de pasta copia, confere e só depois muda o endereço. |
| Arquivos | Pasta escolhida pelo usuário | Os originais continuam legíveis sem o aplicativo. |
| Captura de tela | `xcap`, com o `screencapture` do macOS como alternativa | Funciona nos três sistemas. |
| Página completa | Chromium instalado, por DevTools Protocol | O webview do Tauri não fornece a página inteira nem dados confiáveis da navegação. |
| PDF | Typst embutido | Gera PDF/A offline, com texto selecionável. Os dados entram como JSON, nunca como código. |

## Pastas do usuário

```text
LEX_EVIDENCIA/
  DADOS/                                        banco de dados e miniaturas
  EVIDENCIAS/<caso>/LEX-20261218-XXXXXXXXXX/    originais e metadados.json
  IMAGENS/<caso>/<id>/                          versões anotadas
  DOCUMENTOS/<caso>/<id>/                       anexos
  RELATORIOS/<caso>/<id>/                       PDFs da evidência
  RELATORIOS/CONSOLIDADOS/                      PDFs com várias evidências
  BACKUPS/                                      destino padrão dos backups
  PERFIL/                                       logotipos do escritório
  CONFIGURACOES/                                cópia legível das opções
```

`<caso>` é `<processo>/<data>/<motivo>`, com os dados informados na captura, sem caracteres proibidos nos sistemas e com tamanho limitado. O nome não muda depois, porque o caminho faz parte do registro imutável. Evidências da versão 0.1.0 continuam em `<ano>/<mês>`.

A pasta do sistema para o aplicativo guarda só `pasta.json`, com o endereço da pasta escolhida, e o perfil do navegador de coleta. Se a pasta não for encontrada ao abrir, o núcleo recusa os demais comandos e nunca cria um banco vazio no lugar. O banco da versão 0.1.0, que ficava na pasta do sistema, é copiado e conferido na primeira abertura, e o antigo é renomeado.

## Registro de uma evidência

1. O núcleo confere sessão, autorização, pasta e espaço.
2. Captura o conteúdo e, em paralelo, consulta o IP público.
3. Grava cada arquivo com nome temporário, sincroniza o disco, renomeia, relê e confere o SHA-256.
4. Grava `metadados.json`, que contém os hashes dos arquivos.
5. Registra tudo em uma transação do banco. Se algo falhar, remove só o que criou.

Gatilhos do SQLite impedem mudar dados de captura, hashes e histórico. Informações complementares ficam em outra tabela, com o valor anterior de cada alteração.

## Backup

O backup é um ZIP com `arquivos/`, `banco.sqlite` e `manifesto.json`. Ele recebe o nome final só depois de relido e conferido. A restauração compara hashes, faz um backup do estado atual e, se o usuário autorizar a troca de um arquivo diferente, renomeia o existente em vez de apagá-lo.

## Módulos do núcleo

| Arquivo | Responsabilidade |
|---|---|
| `api.rs` | Comandos disponíveis |
| `nucleo.rs` | Estado, sessão e leitura de argumentos |
| `banco.rs` | Esquema e histórico encadeado |
| `clientes.rs` | Cadastro de clientes |
| `seguranca.rs` | Senhas e cifragem |
| `usuarios.rs`, `escritorio.rs` | Cadastros |
| `captura.rs`, `navegador.rs`, `ip.rs` | Coleta |
| `evidencias.rs` | Registro, consulta, verificação e exportação |
| `armazenamento.rs`, `backup.rs` | Pastas, migração, backup e restauração |
| `relatorio.rs` | PDF |

## Pasta de desenvolvimento sincronizada

Se o código estiver no Google Drive, OneDrive ou Dropbox, compile em uma cópia fora da pasta sincronizada. `node_modules` e `target` somam centenas de milhares de arquivos.
