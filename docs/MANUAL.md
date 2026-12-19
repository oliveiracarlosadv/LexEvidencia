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

Para escolher o navegador, use a lista **Navegador** antes de abrir a página. Ela mostra os compatíveis instalados: Chrome, Edge, Brave, Chromium e Vivaldi. Com o navegador de coleta aberto, feche-o para trocar. Firefox e Safari não permitem esse tipo de captura. Com eles, use a captura de janela.

## Onde a evidência é salva

A pasta recebe o número do processo e o motivo informados na captura, por exemplo `EVIDENCIAS/0000001-00.2026.8.14.0301 - Ofensa em rede social/LEX-…`. Capturas com o mesmo processo e motivo ficam juntas, cada uma em sua subpasta. Motivos longos são abreviados, e caracteres que o sistema não aceita em nomes de pasta viram espaço.

Preencha processo e motivo antes de capturar. Se você mudar esses dados depois, a pasta mantém o nome original, para preservar o registro. Como o motivo aparece no nome da pasta, evite incluir nele dados sigilosos.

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

O PDF abre com o cabeçalho do escritório, a identificação e o print. Depois vêm os dados técnicos, os hashes, a cadeia de custódia, as instruções para conferência independente, as limitações e as referências normativas.

O texto usa corpo 12 justificado, com margens de 3 cm à esquerda e em cima e de 2 cm à direita e embaixo. A integridade é conferida na emissão. Se houver problema, o aviso aparece na primeira página. Cadastre o escritório e o logotipo antes, em Configurações.

Em dezembro de 2026, não há resolução do CNJ em vigor que defina requisitos para relatórios de prova digital. Uma [minuta](https://www.cnj.jus.br/minuta-apresentada-ao-presidente-do-cnj-define-parametros-para-analise-de-provas-digitais/) está em análise no Conselho. O relatório adota os pontos técnicos divulgados sobre ela que o aplicativo consegue atender: hash, metadados, rastreabilidade e meios de contraprova. Ele não tem carimbo do tempo nem assinatura ICP-Brasil. Você pode assinar o PDF com o seu certificado, em um programa próprio, depois de gerá-lo.

Ao juntar aos autos, identifique como sensível o documento que exponha a intimidade de alguém, conforme o art. 5º da [Resolução CNJ 408/2021](https://atos.cnj.jus.br/atos/detalhar/4065).

## Configurações

| Aba | O que faz |
|---|---|
| Geral | Aparência, consulta de IP, ocultação da janela e alerta de espaço |
| Armazenamento | Pastas, espaço e troca da pasta principal |
| Backups | Destino, frequência, lista e restauração |
| Perfil | Cadastro profissional e exportação dos seus dados |
| Escritório | Papel timbrado dos relatórios: nome, logotipo, CNPJ ou CPF, OAB, endereço, contatos e cores |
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
