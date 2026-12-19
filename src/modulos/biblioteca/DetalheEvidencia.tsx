import { ArrowLeft, FileDown, FileText, FolderOpen, Paperclip, PenLine, ShieldCheck, Trash2 } from 'lucide-react'
import { useEffect, useState } from 'react'
import type { Navegar } from '../../App'
import { Alerta, AreaTexto, Botao, Cabecalho, Campo, useAcao, useAmbiente, useDados, useImagem } from '../../componentes/base'
import { GerarRelatorio } from '../../componentes/GerarRelatorio'
import { dataHora, dataRegistrada, formatarProcesso, tamanho, TIPOS } from '../../servicos/formatos'
import { api, escolherArquivo, salvarComo } from '../../servicos/nucleo'
import type { Arquivo, Evidencia, Perfil } from '../../servicos/tipos'
import { Anotador } from './Anotador'

interface Verificacao { integra: boolean; detalhe: string; itens: { nome: string; situacao: string }[] }
const CAMPOS: Record<string, string> = { descricao: 'Motivo ou descrição', observacoes: 'Observações', cliente: 'Cliente', processo: 'Processo' }

export function DetalheEvidencia({ id, navegar, perfil }: { id: string; navegar: Navegar; perfil: Perfil }) {
  const { avisar, confirmar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const { dados: e, setDados, erro, recarregar } = useDados<Evidencia>('evidencia', { id })
  const [vista, setVista] = useState<string | null>(null)
  const [anotar, setAnotar] = useState(false)
  const [relatorio, setRelatorio] = useState(false)

  if (erro) return <><Cabecalho titulo="Evidência" /><Alerta nivel="critico">{erro}</Alerta><Botao onClick={() => navegar({ tela: 'biblioteca' })}>Voltar à biblioteca</Botao></>
  if (!e) return null
  const m = e.metadados
  const imagens = e.arquivos.filter((a) => a.formato === 'png' && a.categoria !== 'documento')
  const atual = imagens.find((a) => a.id === vista) ?? imagens[0]
  const por = (c: Arquivo['categoria']) => e.arquivos.filter((a) => a.categoria === c)
  const ultima = e.verificacoes[0]
  const excluida = !!e.excluida_em
  const ip = m.conexao.ip_publico

  const mover = async (acao: 'lixeira' | 'recuperar' | 'definitiva') => {
    if (acao === 'lixeira' && !(await confirmar({ titulo: 'Mover para a lixeira?', texto: <p>Os arquivos continuam na pasta e a evidência pode ser recuperada.</p>, confirmar: 'Mover para a lixeira', perigo: true }))) return
    if (acao === 'definitiva' && !(await confirmar({
      titulo: 'Excluir definitivamente?',
      texto: <p>Originais, metadados, versões anotadas, documentos e relatórios desta evidência serão apagados do disco. Não há como desfazer. Cópias em backups não são alteradas.</p>,
      confirmar: 'Excluir definitivamente', perigo: true, digitar: id,
    }))) return
    await executar(acao, async () => {
      await api('excluir', { id, acao, confirmacao: id })
      avisar({ lixeira: 'Evidência movida para a lixeira.', recuperar: 'Evidência recuperada.', definitiva: 'Evidência excluída definitivamente.' }[acao])
      if (acao === 'recuperar') await recarregar()
      else navegar({ tela: 'biblioteca' })
    })
  }
  const abrir = (arquivo: string, pasta = false) => executar('abrir', () => api('abrir', { arquivo, pasta }))

  return (
    <>
      <Botao variante="simples" icone={<ArrowLeft size={16} />} onClick={() => navegar({ tela: 'biblioteca' })}>Biblioteca</Botao>
      <Cabecalho titulo={e.titulo || TIPOS[e.tipo]}>
        {excluida ? (
          <>
            <Botao variante="primario" ocupado={ocupado === 'recuperar'} onClick={() => mover('recuperar')}>Recuperar</Botao>
            {perfil.papel === 'administrador' && <Botao variante="perigo" ocupado={ocupado === 'definitiva'} onClick={() => mover('definitiva')}>Excluir definitivamente</Botao>}
          </>
        ) : (
          <>
            <Botao variante="primario" icone={<FileText size={16} />} onClick={() => setRelatorio(true)}>Gerar relatório</Botao>
            <Botao icone={<ShieldCheck size={16} />} ocupado={ocupado === 'verificar'} onClick={() => executar('verificar', async () => {
              const r = await api<Verificacao>('verificar', { id })
              avisar(r.integra ? `Íntegra: ${r.detalhe}.` : `Integridade não confirmada. ${r.detalhe}`, !r.integra)
              await recarregar()
            })}>Verificar integridade</Botao>
            <Botao icone={<FileDown size={16} />} ocupado={ocupado === 'exportar'} onClick={() => executar('exportar', async () => {
              const destino = await salvarComo(`${id}.zip`, 'zip')
              if (!destino) return
              await api('exportar_pacote', { id, destino })
              avisar('Pacote exportado com originais, metadados e lista de hashes.')
            })}>Exportar</Botao>
            <Botao icone={<Trash2 size={16} />} onClick={() => mover('lixeira')}>Excluir</Botao>
          </>
        )}
      </Cabecalho>
      <p className="meta"><code>{e.id}</code> {TIPOS[e.tipo]}, em {dataRegistrada(e.criada_local)}, por {e.usuario}</p>
      {excluida && <Alerta>Esta evidência está na lixeira.</Alerta>}
      {ultima && !ultima.integra && <Alerta nivel="critico">Na última verificação, em {dataHora(ultima.quando)}, a integridade não foi confirmada: {ultima.detalhe}. Compare com um backup.</Alerta>}

      <div className="detalhe">
        <div className="pilha">
          <Visualizador a={atual} />
          <div className="acoes">
            {imagens.length > 1 && imagens.map((a) => <button type="button" key={a.id} className="etiqueta" aria-pressed={a.id === atual?.id} onClick={() => setVista(a.id)}>{a.nome}</button>)}
          </div>
          <div className="acoes">
            {atual && !excluida && <Botao icone={<PenLine size={16} />} onClick={() => setAnotar(true)}>Anotar uma cópia</Botao>}
            {atual && <Botao onClick={() => abrir(atual.id)}>Abrir no visualizador do sistema</Botao>}
            <Botao icone={<FolderOpen size={16} />} onClick={() => executar('abrir', () => api('abrir', { evidencia: id }))}>Abrir pasta</Botao>
          </div>
          <Complementos e={e} bloqueado={excluida} aoSalvar={setDados} />
        </div>

        <div className="pilha">
          <section>
            <h2>Dados da captura</h2>
            <dl className="ficha">
              <dt>URL</dt><dd className="quebra">{e.url ? <>{e.url}{m.origem.url.origem !== 'navegador' && <small> ({m.origem.url.origem})</small>}</> : <NaoColetado />}</dd>
              <dt>Domínio</dt><dd>{e.dominio ?? <NaoColetado />}</dd>
              <dt>Fuso horário</dt><dd>{m.momento.fuso ?? ''} (UTC{m.momento.deslocamento_utc})</dd>
              <dt>Horário em UTC</dt><dd>{dataRegistrada(m.momento.utc)}</dd>
              <dt>IP público da conexão</dt><dd>{ip.endereco ?? <NaoColetado motivo={ip.motivo} />}{ip.endereco && <small> ({new URL(ip.servico).host}, {dataHora(ip.consultado_em)})</small>}</dd>
              <dt>Servidor do domínio</dt><dd className="quebra">{m.conexao.servidor_do_dominio?.enderecos?.join(', ') ?? <NaoColetado />}</dd>
              <dt>Navegador</dt><dd className="quebra">{m.navegador ? <>{m.navegador.nome} {m.navegador.versao}<br /><small>{m.navegador.user_agent}</small></> : <NaoColetado />}</dd>
              <dt>Sistema</dt><dd>{m.dispositivo.sistema.nome} {m.dispositivo.sistema.versao} ({m.dispositivo.sistema.arquitetura})</dd>
              <dt>Resolução da tela</dt><dd>{m.dispositivo.resolucao_tela ?? <NaoColetado />}</dd>
              <dt>Responsável</dt><dd>{m.responsavel.nome}, {m.responsavel.orgao} {m.responsavel.registro}/{m.responsavel.uf}</dd>
            </dl>
            <p className="suave">O IP público é da conexão de quem capturou. Ele não identifica quem publicou o conteúdo.</p>
          </section>
          <section>
            <h2>Não coletado</h2>
            {m.nao_coletados.length ? <ul>{m.nao_coletados.map((x: { campo: string; motivo: string }) => <li key={x.campo}><strong>{x.campo}:</strong> {x.motivo}</li>)}</ul> : <p>Todas as informações previstas foram obtidas.</p>}
          </section>
          <section>
            <h2>Originais</h2>
            <Arquivos l={por('original')} abrir={abrir} />
            <div className="arquivo"><strong>metadados.json</strong><code>{e.metadados_sha256}</code></div>
            <p className="suave">{ultima ? `Última verificação: ${dataHora(ultima.quando)}, ${ultima.integra ? 'íntegra' : 'com problema'}.` : 'Ainda não verificada depois da captura.'}</p>
          </section>
          <section>
            <h2>Versões anotadas</h2>
            <Arquivos l={por('derivado')} abrir={abrir} vazio="Nenhuma. A anotação cria um arquivo separado e preserva o original." />
          </section>
          <section>
            <h2>Documentos anexos</h2>
            <Arquivos l={por('documento')} abrir={abrir} vazio="Nenhum." />
            {!excluida && <Botao icone={<Paperclip size={16} />} ocupado={ocupado === 'anexar'} onClick={() => executar('anexar', async () => {
              const caminho = await escolherArquivo('Anexar documento')
              if (!caminho) return
              await api('anexar_documento', { id, caminho })
              await recarregar()
            })}>Anexar documento</Botao>}
          </section>
          <section>
            <h2>Relatórios</h2>
            <Arquivos l={por('relatorio')} abrir={abrir} vazio="Nenhum relatório gerado." />
          </section>
          {e.alteracoes.length > 0 && (
            <details>
              <summary>Alterações nas informações complementares ({e.alteracoes.length})</summary>
              <ul>{e.alteracoes.map((a, i) => <li key={i}>{dataHora(a.quando)}, {a.usuario}. {CAMPOS[a.campo]}: “{a.anterior || 'vazio'}” passou a “{a.novo || 'vazio'}”.</li>)}</ul>
            </details>
          )}
          <details><summary>Metadados completos</summary><pre>{JSON.stringify(m, null, 2)}</pre></details>
        </div>
      </div>
      {anotar && atual && <Anotador arquivo={atual} fechar={(salvou) => { setAnotar(false); if (salvou) void recarregar() }} />}
      {relatorio && <GerarRelatorio ids={[id]} fechar={(g) => { setRelatorio(false); if (g) void recarregar() }} />}
    </>
  )
}

const NaoColetado = ({ motivo }: { motivo?: string }) => <span className="suave">Não coletado{motivo ? `. ${motivo}` : ''}</span>

function Visualizador({ a }: { a?: Arquivo }) {
  const { url, falhou } = useImagem('arquivo', a?.id ?? null)
  if (!a || falhou) return <Alerta nivel="critico">A imagem não está disponível no disco.</Alerta>
  return <div className="visualizador">{url && <img src={url} alt={a.nome} />}</div>
}

function Arquivos({ l, abrir, vazio }: { l: Arquivo[]; abrir: (id: string, pasta?: boolean) => void; vazio?: string }) {
  if (!l.length) return vazio ? <p className="suave">{vazio}</p> : null
  return (
    <>
      {l.map((a) => (
        <div key={a.id} className="arquivo">
          <button type="button" className="ligacao" onClick={() => abrir(a.id)}>{a.categoria === 'documento' ? a.descricao : a.nome}</button>
          <span className="suave">{a.formato.toUpperCase()}, {tamanho(a.tamanho)}{a.largura ? `, ${a.largura} × ${a.altura}` : ''}, {dataHora(a.criado_em)}</span>
          <code>{a.sha256}</code>
        </div>
      ))}
    </>
  )
}

function Complementos({ e, bloqueado, aoSalvar }: { e: Evidencia; bloqueado: boolean; aoSalvar: (e: Evidencia) => void }) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const de = (x: Evidencia) => ({ cliente: x.cliente, processo: x.processo, descricao: x.descricao, observacoes: x.observacoes })
  const [f, setF] = useState(de(e))
  useEffect(() => setF(de(e)), [e])
  const c = (k: keyof typeof f) => (v: string) => setF((x) => ({ ...x, [k]: v }))
  const mudou = JSON.stringify(f) !== JSON.stringify(de(e))
  return (
    <form className="quadro" onSubmit={(ev) => { ev.preventDefault(); void executar('salvar', async () => { aoSalvar(await api<Evidencia>('complementar', { id: e.id, ...f, processo: formatarProcesso(f.processo) })); avisar('Informações salvas.') }) }}>
      <h2>Informações complementares</h2>
      <p className="suave">Não modificam os arquivos originais. Cada alteração fica no histórico. A pasta mantém o nome dado na captura.</p>
      <fieldset disabled={bloqueado} className="sem-borda">
        <div className="grade2">
          <Campo rotulo="Cliente" value={f.cliente} aoMudar={c('cliente')} />
          <Campo rotulo="Processo judicial" value={f.processo} aoMudar={c('processo')} />
        </div>
        <AreaTexto rotulo="Motivo ou descrição" value={f.descricao} aoMudar={c('descricao')} />
        <AreaTexto rotulo="Observações" value={f.observacoes} aoMudar={c('observacoes')} />
        <Botao type="submit" variante="primario" disabled={!mudou} ocupado={ocupado === 'salvar'}>Salvar informações</Botao>
      </fieldset>
    </form>
  )
}
