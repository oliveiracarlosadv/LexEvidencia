# Histórico de versões

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa [versionamento semântico](https://semver.org/lang/pt-BR/).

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
