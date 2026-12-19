# Histórico de versões

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa [versionamento semântico](https://semver.org/lang/pt-BR/).

## [0.1.5] - 2026-12-19

### Adicionado

- Botão Parar captura, durante a captura de página. A rolagem é interrompida e nada é salvo.

### Corrigido

- A página continua carregando durante a captura mesmo com outra janela na frente do navegador de coleta.

## [0.1.4] - 2026-12-19

### Alterado

- Quando a pasta das evidências é excluída, movida ou desconectada, o aplicativo avisa e pede uma nova. Também ajuda a recuperar a anterior e continua sozinho se ela voltar.

### Adicionado

- Escolha de uma nova pasta quando a anterior não existe mais, com novo cadastro ou backup.

### Corrigido

- Se a pasta sumia com o aplicativo aberto, ele não percebia e podia continuar gravando no banco que estava na Lixeira.

## [0.1.3] - 2026-12-19

### Alterado

- O relatório em PDF é salvo na pasta que você escolher ao gerar. O aplicativo lembra da última pasta e mantém outra via em `RELATORIOS`.
- O PDF leva o nome cadastrado em Motivo ou descrição. Nomes repetidos são numerados, e nenhum arquivo é substituído.
- Cada captura aparece inteira em uma só página do relatório, sem divisão. As compridas ganham uma página própria e são reduzidas para caber. Quando ficam pequenas demais para ler, o relatório acrescenta ampliações cortadas nos espaços vazios, o que pode ser desligado ao gerar.
- Abrir de novo a mesma página só a traz para a frente, sem criar outra aba.

### Adicionado

- Botão Capturar em Clientes, que abre a captura com o cliente já escolhido.

### Corrigido

- Páginas que descarregam o que sai da tela, como as das redes sociais, saíam com grandes espaços em branco. Agora são capturadas trecho a trecho, com o conteúdo carregado.
- Feeds que crescem ao rolar são capturados até 20 mil pixels ou até a altura que já tinham. O que ficou de fora consta no relatório.
- O navegador de coleta que ficava aberto quando o aplicativo era encerrado à força é reconhecido e reaproveitado. Antes, o aplicativo tentava abrir outro.
- No macOS, o navegador de coleta é encerrado quando todas as janelas dele são fechadas, com a tela de captura aberta.

## [0.1.2] - 2026-12-19

### Alterado

- O aplicativo abre sem senha. Com mais de um usuário ativo, ele pergunta quem está usando.
- Cadastros das versões anteriores abrem sem a senha e sem o código de recuperação. CPF e telefone precisam ser informados de novo, porque estavam cifrados com a senha.
- CPF e telefone do usuário ficam sem cifra no banco local.

### Removido

- Senha, código de recuperação, bloqueio por inatividade e a aba Segurança.

## [0.1.1] - 2026-12-19

### Adicionado

- Cadastro de clientes, com escolha na captura e acesso às evidências de cada um.
- Aviso quando a pasta dos dados não é encontrada, com opção de localizar a pasta.

### Alterado

- Tudo fica na pasta escolhida, inclusive o banco de dados. Na primeira abertura, o banco da versão 0.1.0 é copiado para ela e conferido. O antigo é mantido com outro nome.
- As novas evidências são organizadas em pastas por processo, data e motivo. As já registradas continuam onde estão.
- O relatório abre com o cabeçalho do escritório, a identificação e o print. Os dados técnicos e os hashes vêm depois, em seções numeradas.
- O relatório traz a cadeia de custódia, com as operações registradas, instruções para conferência independente dos hashes e as referências normativas em vigor.
- O relatório usa corpo 12 justificado, margens de 3 cm à esquerda e em cima e 2 cm à direita e embaixo. Páginas longas são divididas em espaços vazios, sem cortar linhas de texto.
- O papel timbrado aceita CPF no lugar do CNPJ e o registro na OAB. Sem escritório cadastrado, o cabeçalho traz o nome e o registro do profissional.
- O campo Descrição passa a se chamar Motivo ou descrição.
- A tela de captura explica como trocar de navegador.

### Corrigido

- A captura espera a página terminar de carregar. Antes, capturar cedo demais podia falhar com um erro técnico.

## [0.1.0] - 2026-12-18

Primeira versão.

### Adicionado

- Cadastro, autenticação, recuperação de senha, perfis e papéis de administrador e profissional.
- Cadastro do escritório com logotipo e cores, usado nos relatórios.
- Captura de página completa, tela, janela e área selecionada, com dados técnicos e indicação do que não foi coletado.
- Consulta do IP público no momento da captura.
- SHA-256 dos originais e dos metadados, com verificação posterior.
- Painel, biblioteca com filtros, lixeira e exportação em CSV e ZIP.
- Anotação em cópias separadas e anexos.
- Pasta principal à escolha do usuário, com migração conferida por hash.
- Backup manual, automático e ao encerrar, com inspeção e restauração.
- Relatórios em PDF/A-2b, individuais, em lote e consolidados.
- Histórico de atividades encadeado por hash.
- Modo claro e escuro.
