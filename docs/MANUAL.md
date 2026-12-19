# Manual

## Primeiro uso

Escolha a pasta principal. Pode ser Documentos, outro disco ou um SSD externo. Depois, preencha o cadastro. O primeiro usuário é o administrador.

O aplicativo mostra um **código de recuperação** uma única vez. Guarde-o fora do computador. Ele redefine a senha sem perder os dados cifrados.

Se você já tem um backup, escolha a pasta e use **Já tenho um backup**.

## Capturar uma página da internet

1. Em **Capturar**, escolha **Página da internet**.
2. Informe o endereço e use **Abrir página**. Uma janela do navegador de coleta é aberta, com perfil separado do seu. O cache de sessões anteriores é apagado nesse momento, e os acessos salvos são mantidos.
3. Se precisar, entre na sua conta e navegue até o conteúdo.
4. Volte ao aplicativo, selecione a aba, marque a autorização e use **Capturar página**.

Páginas muito longas são gravadas em partes. O aplicativo também guarda uma cópia MHTML, que abre no Chrome ou no Edge.

Em conversas com rolagem própria, como no WhatsApp Web, só o trecho visível aparece. Role e capture cada parte.

## Capturar tela, janela ou área

No macOS, a primeira captura exige autorização em Ajustes do Sistema, Privacidade e Segurança, Gravação de Tela. Feche e abra o aplicativo depois de autorizar.

Esses modos não leem o endereço da página. Se você digitar a URL, ela fica registrada como informada por você.

Na captura de área, a tela é congelada e mostrada no aplicativo. Arraste para marcar ou digite as medidas.

## Biblioteca

Use os filtros para achar registros. Marque várias evidências para gerar relatórios em lote. **Verificar todas** recalcula os hashes. **Exportar lista** gera um CSV com o resultado do filtro.

## Evidência

- **Verificar integridade** compara os arquivos com os hashes registrados.
- **Informações complementares** não alteram os originais e guardam o histórico de mudanças.
- **Anotar uma cópia** cria outra imagem. A ferramenta Ocultar cobre o trecho com preto sólido.
- **Exportar** gera um ZIP com tudo e a lista `SHA256SUMS.txt`.
- **Excluir** move para a lixeira. Só o administrador exclui definitivamente, digitando o identificador.

Para conferir um hash sem o aplicativo, use no macOS ou no Linux:

```bash
shasum -a 256 original.png
```

No Windows, pelo PowerShell:

```powershell
Get-FileHash original.png -Algorithm SHA256
```

## Relatórios

O PDF confere a integridade ao ser emitido. Se houver problema, o aviso aparece na primeira página. Cadastre o escritório e o logotipo antes, em Configurações.

## Configurações

| Aba | O que faz |
|---|---|
| Geral | Aparência, consulta de IP, ocultação da janela e alerta de espaço |
| Armazenamento | Pastas, espaço e troca da pasta principal |
| Backups | Destino, frequência, lista e restauração |
| Perfil | Cadastro profissional e exportação dos seus dados |
| Escritório | Dados, cores e logotipo dos relatórios |
| Usuários | Novos usuários, papéis e redefinição de senha |
| Segurança | Senha, código de recuperação e bloqueio por inatividade |

### Trocar a pasta principal

**Copiar tudo** leva os arquivos e confere cada cópia. **Só novos registros** mantém os antigos onde estão. Nos dois casos, a pasta anterior não é apagada.

### Restaurar um backup

O aplicativo confere o arquivo e mostra o que será recuperado. Antes de restaurar, faz um backup do estado atual. Ao final, entre de novo com a senha que valia na data do backup.

## Problemas comuns

| Situação | O que fazer |
|---|---|
| A pasta principal não está acessível | Conecte o disco. Se ele foi perdido, restaure um backup em uma nova pasta. |
| O navegador de coleta não responde | Feche as janelas dele e abra de novo. |
| O IP aparece como não coletado | Confira a internet. A captura continua válida, e o motivo fica registrado. |
| Conta bloqueada | Aguarde o tempo indicado ou use o código de recuperação. |
| Esqueci a senha e perdi o código | Peça a um administrador que redefina a senha. Será preciso informar CPF e telefone de novo. |
