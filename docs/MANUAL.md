# Manual

## Primeiro uso

Escolha a pasta principal. Pode ser Documentos, outro disco ou um SSD externo. Depois, preencha o cadastro. O primeiro usuário é o administrador.

Não há senha: o aplicativo abre direto no seu cadastro. Quem entra na sua conta do computador também abre o aplicativo. Use senha na conta do sistema e bloqueie a tela ao sair.

Se a pasta escolhida já tiver dados do Lex Evidencia, o aplicativo passa a usá-los.

Se você já tem um backup, escolha a pasta e use **Já tenho um backup**.

## Capturar uma página da internet

1. Em **Capturar**, escolha **Página da internet**.
2. Informe o endereço e use **Abrir página**. Uma janela do navegador de coleta é aberta, com perfil separado do seu. O cache de sessões anteriores é apagado nesse momento, e os acessos salvos são mantidos.
3. Se precisar, entre na sua conta e navegue até o conteúdo.
4. Volte ao aplicativo, selecione a aba, marque a autorização e use **Capturar página**.

Páginas muito longas são gravadas em partes. Em redes sociais, o aplicativo rola a página e fotografa trecho a trecho, o que pode levar um ou dois minutos. Não mexa no navegador de coleta enquanto isso. Para desistir, use **Parar captura**: nada é salvo. Feeds sem fim são registrados até 20 mil pixels. Para provar uma publicação específica, abra-a e capture só ela: o resultado é mais legível. O aplicativo também guarda uma cópia MHTML, que abre no Chrome ou no Edge.

Em conversas com rolagem própria, como no WhatsApp Web, só o trecho visível aparece. Role e capture cada parte.

Para escolher o navegador, use a lista **Navegador** antes de abrir a página. Ela mostra os compatíveis instalados: Chrome, Edge, Brave, Chromium e Vivaldi. Com o navegador de coleta aberto, feche-o para trocar. Firefox e Safari não permitem esse tipo de captura. Com eles, use a captura de janela.

## Onde tudo é salvo

Tudo fica em `LEX_EVIDENCIA`, dentro da pasta que você escolheu: cadastros, evidências, relatórios e backups. As evidências são organizadas por processo, data e motivo:

```text
EVIDENCIAS/
  0000001-00.2026.8.14.0301/
    2026-12-19/
      Ofensa em rede social/
        LEX-20261219-XXXXXXXXXX/
```

Assim, as capturas do mesmo processo ficam juntas, e cada uma tem a própria pasta. Sem processo ou motivo informado, a pasta se chama `Sem processo` ou `Sem motivo`. Textos longos são abreviados, e caracteres que o sistema não aceita viram espaço. Os relatórios seguem a mesma organização em `RELATORIOS`.

Preencha processo e motivo antes de capturar. Se você mudar esses dados depois, a pasta mantém o nome original, para preservar o registro. Como o motivo aparece no nome da pasta, evite incluir nele dados sigilosos.

Fora dessa pasta ficam só o endereço dela e o perfil do navegador de coleta, que guarda os acessos às suas contas e não deve ir para discos compartilhados.

Não altere nem apague a pasta `DADOS`. Ela contém o banco do aplicativo. Se a pasta principal estiver no Google Drive, OneDrive ou Dropbox, use o aplicativo em um computador por vez e espere a sincronização terminar antes de abrir em outro.

## Clientes

Em **Clientes**, cadastre nome, CPF ou CNPJ, telefone, e-mail, endereço e observações. Só o nome é obrigatório. Na captura, escolha o cliente na lista ou use **Cadastrar cliente** sem sair da tela.

**Capturar**, ao lado do nome, abre a captura com o cliente já escolhido. Cada profissional vê os próprios clientes. Administradores veem todos. **Ver evidências** abre a biblioteca filtrada pelo cliente.

Mudar ou excluir um cadastro não altera as evidências, que mantêm o nome informado na captura.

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

Ao gerar o PDF, escolha a pasta onde ele será salvo. O aplicativo lembra dela na próxima vez, e você pode trocar em **Escolher outra pasta**. Outra via fica em `RELATORIOS`, junto da evidência.

O PDF leva o nome que você cadastrou em **Motivo ou descrição**, até 80 caracteres. Se já houver um arquivo com esse nome, o novo recebe um número, como `Motivo (2).pdf`. Sem motivo cadastrado, o nome é o identificador da evidência.

Cada captura aparece inteira em uma só página. Se ela for muito comprida, a imagem é reduzida para caber, e as páginas seguintes trazem ampliações para leitura. Você pode desligar as ampliações ao gerar. O original em tamanho real continua na pasta da evidência. Para destacar um trecho, faça também uma captura com **Capturar só a parte visível**.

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
| Usuários | Novos usuários e papéis. Com mais de um ativo, o aplicativo pergunta quem está usando ao abrir. |

### Trocar a pasta principal

**Copiar tudo** leva os arquivos e confere cada cópia. **Só novos registros** mantém os antigos onde estão. Nos dois casos, o banco de dados passa para a nova pasta, e a pasta anterior não é apagada.

### Restaurar um backup

O aplicativo confere o arquivo e mostra o que será recuperado. Antes de restaurar, faz um backup do estado atual.

## Problemas comuns

| Situação | O que fazer |
|---|---|
| A pasta das evidências foi excluída ou não foi encontrada | Use **Escolher nova pasta** para começar em outro lugar, com novo cadastro ou um backup. Para recuperar a anterior, restaure-a da Lixeira, conecte o disco ou use **Indicar onde ela está**. O aplicativo continua sozinho quando ela voltar. |
| O navegador de coleta não responde | Feche as janelas dele e abra de novo. |
| O IP aparece como não coletado | Confira a internet. A captura continua válida, e o motivo fica registrado. |
| O aplicativo pede uma senha | Essa é a versão 0.1.1 ou anterior. Instale a 0.1.2, que abre sem senha nem código e mantém cadastros, evidências e relatórios. |
| O CPF e o telefone sumiram do perfil | Eles estavam cifrados com a senha antiga. Informe-os de novo em **Configurações, Perfil**. |
