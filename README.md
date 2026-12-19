<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="recursos/identidade/logo-escuro.svg">
    <img src="recursos/identidade/logo-claro.svg" alt="Lex Evidencia" width="460">
  </picture>
</p>

Aplicativo de código aberto para capturar, documentar, organizar e preservar evidências digitais. Foi feito para advogados, escritórios e outros profissionais que precisam registrar conteúdos da internet ou da tela do computador.

Os arquivos ficam na pasta que você escolhe. O aplicativo não usa servidor próprio nem exige conta on-line.

![Evidência capturada, com imagem, dados técnicos e ações](docs/imagens/evidencia.png)

## O que ele faz

| Recurso | Como funciona |
|---|---|
| **Página completa** | Abre a página em um navegador com perfil separado e registra a imagem inteira, a URL, o título, o código HTTP e uma cópia MHTML. |
| **Tela, janela e área** | Usa a captura nativa do sistema operacional, inclusive com vários monitores. |
| **Dados técnicos** | Registra data, horário, fuso, IP público da conexão, sistema, navegador e resolução. O que não foi obtido aparece como não coletado, com o motivo. |
| **Integridade** | Calcula o SHA-256 de cada original, relê o arquivo gravado e permite nova verificação a qualquer momento. |
| **Preservação** | Os originais nunca são editados. Anotações, documentos e relatórios são arquivos separados, com hash próprio. |
| **Relatórios** | Gera PDF/A-2b com a identidade do escritório, por evidência, em lote ou em um único documento. |
| **Organização** | Filtra por cliente, processo, domínio, tipo, responsável e data. Exporta a lista em CSV e cada evidência em ZIP com os hashes. |
| **Backup** | Faz backup manual, diário, semanal, mensal ou ao encerrar. A restauração confere tudo antes e não troca arquivos sem confirmação. |
| **Usuários** | Cada profissional tem seu perfil e vê só as próprias evidências. Administradores veem todas. |
| **Histórico** | Registra as operações em uma sequência encadeada por hash, que acusa adulteração. |

## Limites que você precisa conhecer

- O hash mostra que o arquivo não mudou depois da captura. Ele não comprova quem publicou o conteúdo.
- O horário vem do relógio do computador. Não há carimbo do tempo de autoridade certificadora.
- O IP registrado é o da sua conexão. Ele não identifica o autor do conteúdo.
- O relatório não substitui ata notarial nem perícia, quando exigidas.
- Painéis com rolagem própria, como conversas do WhatsApp Web, aparecem só no trecho visível. Role e capture cada parte.

## Instalar

Requisitos: macOS 11 ou mais recente, Windows 10 ou 11, ou Linux com WebKitGTK 4.1 e PipeWire recente, como o Ubuntu 24.04. A captura de página completa precisa do Chrome, Edge, Brave ou Chromium instalado.

Baixe o instalador do seu sistema em [Releases](https://github.com/oliveiracarlosadv/LexEvidencia/releases). A versão 0.1.0 é um pré-lançamento: os instaladores de Windows, Linux e Mac Intel ainda não foram testados em um computador real.

Os instaladores não têm assinatura digital paga. No macOS, se o sistema bloquear a abertura, vá em Ajustes do Sistema, Privacidade e Segurança, e escolha Abrir Mesmo Assim. No Windows, o SmartScreen pode pedir confirmação.

## Executar a partir do código

Instale o [Node.js](https://nodejs.org) 20.19 ou mais recente, o [Rust](https://rustup.rs) 1.89 ou mais recente e os [pré-requisitos do Tauri](https://v2.tauri.app/start/prerequisites/). No Linux, instale também os pacotes listados em [verificar.yml](.github/workflows/verificar.yml).

```bash
git clone https://github.com/oliveiracarlosadv/LexEvidencia.git
cd LexEvidencia
npm install
npm run tauri dev
```

Para gerar o instalador do seu sistema:

```bash
npm run tauri build
```

Para rodar os testes:

```bash
npm test
cargo test --manifest-path src-tauri/Cargo.toml
```

## Usar

1. Escolha a pasta principal. O aplicativo cria nela a pasta `LEX_EVIDENCIA`.
2. Preencha seu cadastro e guarde o código de recuperação.
3. Em Configurações, cadastre o escritório e o logotipo.
4. Em Capturar, escolha o tipo, informe cliente e processo e autorize a captura.
5. Confira o registro e gere o relatório em PDF.

O [manual](docs/MANUAL.md) explica cada tela.

## Privacidade

O aplicativo só acessa a internet para três coisas: consultar o IP público no momento da captura, resolver o domínio da página capturada e abrir as páginas que você pedir. A consulta de IP pode ser desativada. Nenhuma imagem, documento ou dado pessoal é enviado. Veja a [política de segurança](SECURITY.md) e o documento de [privacidade e LGPD](docs/PRIVACIDADE.md).

## Tecnologias

Tauri 2, Rust, React, TypeScript, Vite, SQLite e Typst. Todas são gratuitas e de código aberto. A [arquitetura](docs/ARQUITETURA.md) explica as escolhas.

```text
src/                 Interface em React
  componentes/       Peças reutilizáveis
  modulos/           Uma pasta por área do aplicativo
  servicos/          Comunicação com o núcleo e formatação
src-tauri/           Núcleo em Rust
  src/               Regras, banco, captura, armazenamento, backup e relatórios
  recursos/          Modelo do relatório e fontes
  tests/             Testes de integração
recursos/identidade/ Logotipo, símbolo e ícones
docs/                Manual, arquitetura, privacidade e licenças de terceiros
scripts/             Geração da identidade e da lista de licenças
```

## Contribuir

Leia o [guia de contribuição](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md). As mudanças de cada versão estão no [histórico](CHANGELOG.md).

## Licença

[MIT](LICENSE). As dependências mantêm as próprias licenças, [listadas aqui](docs/LICENCAS-DE-TERCEIROS.md).

Criado por Carlos Alexandre Albuquerque Oliveira, da Lex Tecnologias. Tecnologia de advogado para advogado.
