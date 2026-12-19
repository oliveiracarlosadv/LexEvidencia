<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="recursos/identidade/logo-escuro.svg">
    <img src="recursos/identidade/logo-claro.svg" alt="Lex Evidencia" width="460">
  </picture>
</p>

<h1 align="center">Registre a prova digital antes que ela mude</h1>

<p align="center">
  O Lex Evidencia captura páginas e telas, guarda o original com hash SHA-256<br>
  e gera um relatório técnico em PDF com o papel timbrado do seu escritório.
</p>

<p align="center">
  <a href="https://github.com/oliveiracarlosadv/LexEvidencia/releases"><img src="docs/imagens/botao-baixar.svg" alt="Baixar o Lex Evidencia" width="360" height="64"></a>
</p>

<p align="center">
  Gratuito e de código aberto, para Windows, macOS e Linux.
</p>

<p align="center">
  <a href="#para-que-serve">Para que serve</a> ·
  <a href="#recursos">Recursos</a> ·
  <a href="#baixar-e-instalar">Instalar</a> ·
  <a href="docs/MANUAL.md">Manual</a> ·
  <a href="#documentação">Documentação</a> ·
  <a href="#sobre">Sobre</a>
</p>

![Painel do aplicativo com as capturas recentes](docs/imagens/painel.png)

## Para que serve

Publicações são apagadas, páginas mudam e perfis somem. Um print solto mostra a imagem, mas não informa de onde ela veio, quando foi feita nem se foi alterada depois.

O Lex Evidencia registra o conteúdo junto com essas informações. Alguns usos:

- Ofensas, ameaças e golpes em redes sociais.
- Anúncios, ofertas e condições de compra em lojas virtuais.
- Uso indevido de marca, imagem ou texto.
- Conversas e documentos abertos na tela do computador.

## Objetivo

Dar a advogados, escritórios e outros profissionais uma forma simples de documentar a coleta da prova digital, com meios para que outra pessoa confira o resultado. Tudo fica no seu computador, na pasta que você escolhe, inclusive os cadastros. Não há servidor próprio nem conta on-line.

## Como funciona

1. **Identifique o caso.** Informe cliente, processo e motivo. A evidência é guardada na pasta do processo, separada por data e motivo.
2. **Capture.** Registre uma página inteira da internet, a tela, uma janela ou uma área.
3. **Emita o relatório.** O PDF abre com o seu papel timbrado e o print. Depois traz os dados técnicos, os hashes e a cadeia de custódia.

![Tela de nova captura, com os dados do caso e a escolha do navegador](docs/imagens/captura.png)

## O relatório

Documento A4 em PDF/A-2b, com texto justificado, corpo 12 e margens de 3 cm à esquerda e em cima e 2 cm à direita e embaixo.

![Primeira página do relatório, com papel timbrado e print, e página com hashes e cadeia de custódia](docs/imagens/relatorio.png)

O papel timbrado usa o que você cadastrar: nome, logotipo, CNPJ ou CPF, OAB, endereço e contatos. O relatório também explica como a parte contrária, o perito ou o juízo pode conferir os hashes sem usar o aplicativo.

As imagens desta página usam dados de demonstração. Elas mostram a versão 0.1.2, em preparação. O uso sem senha, o papel timbrado com OAB e CPF, a cadeia de custódia no relatório, o cadastro de clientes e a organização por processo chegam nela.

## Recursos

| Recurso | O que você tem |
|---|---|
| **Página completa** | Imagem da página inteira, URL, título, código HTTP e cópia MHTML. Funciona com Chrome, Edge, Brave, Chromium e Vivaldi. |
| **Tela, janela e área** | Captura nativa do sistema, inclusive com vários monitores. |
| **Dados técnicos** | Data, horário, fuso, IP público da conexão, sistema, navegador e resolução. O que não foi obtido aparece com o motivo. |
| **Integridade** | SHA-256 de cada original, com nova conferência quando você quiser. |
| **Preservação** | Os originais nunca são editados. Anotações e anexos são arquivos separados, com hash próprio. |
| **Clientes** | Cadastro com os dados principais, escolha na captura e acesso às evidências de cada cliente. |
| **Organização** | Pastas por processo, data e motivo. Busca por cliente, processo, domínio, tipo, responsável e data. Exportação em CSV e ZIP. |
| **Backup** | Manual, diário, semanal, mensal ou ao encerrar. A restauração confere tudo antes. |
| **Usuários** | O aplicativo abre sem senha. Com mais de um usuário, ele pergunta quem está usando. Cada profissional vê só as próprias evidências. |
| **Histórico** | Operações em sequência encadeada por hash, que permite detectar adulteração. |

## Limites que você precisa conhecer

- O hash mostra que o arquivo não mudou depois da captura. Ele não comprova quem publicou o conteúdo.
- O horário vem do relógio do computador. Não há carimbo do tempo de autoridade certificadora.
- O IP registrado é o da sua conexão. Ele não identifica o autor do conteúdo.
- O relatório não substitui ata notarial nem perícia, quando exigidas.
- Painéis com rolagem própria, como conversas do WhatsApp Web, aparecem só no trecho visível. Role e capture cada parte.
- O relatório não traz assinatura digital ICP-Brasil. Você pode assinar o PDF com o seu certificado, em um programa próprio.
- O CNJ ainda não tem resolução em vigor com requisitos para relatórios de prova digital. O [manual](docs/MANUAL.md#relatórios) mostra o que foi adotado e as fontes.

## Baixar e instalar

<p>
  <a href="https://github.com/oliveiracarlosadv/LexEvidencia/releases"><img src="docs/imagens/botao-baixar.svg" alt="Baixar o Lex Evidencia" width="270" height="48"></a>
</p>

Na página de versões, abra **Assets** e escolha o arquivo do seu sistema:

| Sistema | Arquivo |
|---|---|
| Windows 10 ou 11 | o que termina em `x64-setup.exe` |
| macOS 11 ou mais recente | o que termina em `.dmg` |
| Ubuntu 24.04, Debian e derivados | o que termina em `.deb` |
| Fedora e derivados | o que termina em `.rpm` |
| Outras distribuições Linux | o que termina em `.AppImage` |

Para capturar páginas completas, tenha um dos navegadores compatíveis instalado.

As versões atuais são pré-lançamentos. Os instaladores de Windows, Linux e Mac Intel ainda não foram testados em um computador real. As novidades de cada versão estão no [histórico](CHANGELOG.md).

Os instaladores não têm assinatura digital paga. No macOS, se o sistema bloquear a abertura, vá em Ajustes do Sistema, Privacidade e Segurança, e escolha Abrir Mesmo Assim. No Windows, o SmartScreen pode pedir confirmação.

## Manual rápido

1. Escolha a pasta principal. O aplicativo cria nela a pasta `LEX_EVIDENCIA`.
2. Preencha seu cadastro e guarde o código de recuperação fora do computador.
3. Em **Configurações**, na aba **Escritório**, cadastre os dados do papel timbrado.
4. Em **Capturar**, informe cliente, processo e motivo. Abra a página, marque a autorização e capture.
5. Confira o registro e gere o relatório em PDF.

O [manual completo](docs/MANUAL.md) explica cada tela.

## Documentação

| Documento | Conteúdo |
|---|---|
| [Manual](docs/MANUAL.md) | Uso de cada tela, relatórios, backup e conferência dos hashes |
| [Privacidade e LGPD](docs/PRIVACIDADE.md) | Dados tratados e onde ficam |
| [Arquitetura](docs/ARQUITETURA.md) | Como o aplicativo foi construído |
| [Segurança](SECURITY.md) | Como relatar uma falha |
| [Histórico de versões](CHANGELOG.md) | O que mudou em cada versão |
| [Licenças de terceiros](docs/LICENCAS-DE-TERCEIROS.md) | Componentes usados |

## Privacidade

O aplicativo só acessa a internet para três coisas: consultar o IP público no momento da captura, resolver o domínio da página capturada e abrir as páginas que você pedir. A consulta de IP pode ser desativada. Nenhuma imagem, documento ou dado pessoal é enviado. Veja a [política de segurança](SECURITY.md) e o documento de [privacidade e LGPD](docs/PRIVACIDADE.md).

## Para desenvolvedores

### Executar a partir do código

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

### Tecnologias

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

### Contribuir

Leia o [guia de contribuição](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).

## Sobre

O Lex Evidencia foi criado por Carlos Alexandre Albuquerque Oliveira, da Lex Tecnologias. Tecnologia de advogado para advogado.

Distribuído sob a licença [MIT](LICENSE). As dependências mantêm as próprias licenças.

<p align="center">
  <a href="https://github.com/oliveiracarlosadv/LexEvidencia/releases"><strong>Baixar o Lex Evidencia</strong></a>
</p>
