# Privacidade e LGPD

O Lex Evidencia é um programa instalado no seu computador. A Lex Tecnologias não recebe, não armazena e não acessa os dados. Quem usa o aplicativo decide o que coletar e responde por esse tratamento, em regra como controlador.

## Dados guardados

| Dado | Finalidade | Onde |
|---|---|---|
| Nome, profissão, registro e e-mail | Identificar o responsável pela coleta | Banco local e metadados das evidências |
| CPF e telefone | Cadastro profissional | Banco local, sem cifra. O CPF parcial também consta nos metadados e relatórios. |
| Dados do escritório | Identidade dos relatórios | Banco local |
| Cadastro de clientes | Identificar o caso | Banco local, sem cifra. O nome também consta nos relatórios. |
| IP público, sistema e navegador | Contexto técnico da captura | Metadados da evidência |
| Conteúdo capturado | Prova | Pasta escolhida pelo usuário |

O banco local fica na pasta escolhida pelo usuário. Se ela for sincronizada com um serviço de nuvem, esse serviço também recebe os dados.

## Transmissões

| Quando | Para onde | O que segue |
|---|---|---|
| Na captura, se ativado | `api.ipify.org`. Se falhar, `checkip.amazonaws.com` e `icanhazip.com`. | Uma requisição sem conteúdo. O serviço vê o IP da conexão. |
| Na captura com URL | Servidor DNS do computador | O domínio da página |
| Ao abrir uma página | O site indicado | A navegação comum do navegador |

## Recursos para cumprir a LGPD

- Exportação dos próprios dados em Configurações, Perfil.
- Correção do cadastro a qualquer momento.
- Exclusão do cadastro de clientes. O histórico de operações guarda só o identificador, sem dados pessoais do cliente.
- Exclusão definitiva de evidências por administrador, com confirmação. Cópias em backups precisam ser apagadas à parte.
- Acesso por perfil e histórico de operações.

## Cuidados de quem usa

Colete só o necessário para a finalidade do caso. Evidências podem conter dados sensíveis e de terceiros. Proteja o disco com criptografia, defina quem acessa os backups e descarte o que não precisa mais ser guardado.
