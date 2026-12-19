# Segurança

## Relatar uma falha

Não abra uma issue pública. Use o [relato privado de vulnerabilidades](https://github.com/oliveiracarlosadv/LexEvidencia/security/advisories/new) do GitHub. Descreva a versão, o sistema, os passos e o impacto, sem incluir dados reais. Só a versão mais recente recebe correções.

## Como o aplicativo protege os dados

| Dado | Proteção |
|---|---|
| Senha | Hash Argon2id com sal. A senha nunca é gravada. |
| CPF e telefone | Cifrados com XChaCha20-Poly1305. A chave só abre com a senha ou com o código de recuperação. |
| CPF nos relatórios | Parcialmente oculto. |
| Originais | Somente leitura, com SHA-256 conferido após a gravação. Os registros no banco são protegidos contra alteração. |
| Histórico | Cada operação inclui o hash da anterior. |
| Acesso | Toda permissão é conferida no núcleo em Rust. Cinco senhas erradas bloqueiam a conta por um período crescente. |
| Sessão | Encerrada por inatividade, 15 minutos por padrão. |

## O que não está protegido

- **Imagens, metadados, banco e backups não são cifrados.** Nome, e-mail, registro profissional, processos e o cadastro de clientes, inclusive CPF e CNPJ, ficam legíveis para quem tiver acesso ao disco. Essa escolha permite o exame dos arquivos por terceiros. Use FileVault, BitLocker ou LUKS.
- **Quem controla o computador controla os arquivos.** Uma pessoa com acesso ao disco e conhecimento técnico pode refazer o banco inteiro, inclusive os hashes. Para uma prova mais forte, entregue o hash ou o relatório a um terceiro logo após a captura, ou use ata notarial ou carimbo do tempo.
- **O navegador de coleta abre uma porta de controle aleatória em `127.0.0.1`.** Outros programas do mesmo computador podem alcançá-la enquanto ele estiver aberto. Feche-o depois de usar.
- **O perfil do navegador de coleta guarda cookies e sessões** na pasta local de dados do aplicativo. Saia das contas ao terminar, se o computador for compartilhado.
