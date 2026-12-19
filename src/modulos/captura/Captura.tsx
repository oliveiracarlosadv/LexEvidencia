import { ExternalLink, RefreshCw, Square, UserPlus } from 'lucide-react'
import { useCallback, useEffect, useRef, useState, type PointerEvent, type ReactNode } from 'react'
import type { Navegar } from '../../App'
import { Abas, Alerta, AreaTexto, Botao, Cabecalho, Campo, Marcar, Selecao, useAcao, useAmbiente, useDados, useImagem, Vazio } from '../../componentes/base'
import { FormCliente } from '../../componentes/FormCliente'
import { formatarProcesso } from '../../servicos/formatos'
import { api, mensagemDe, type ErroNucleo } from '../../servicos/nucleo'
import type { Cliente, Estado } from '../../servicos/tipos'

type Modo = 'pagina' | 'tela' | 'janela' | 'area'
interface Nav {
  aberto: boolean
  nome?: string
  instalados: string[]
  abas: { id: string; titulo: string; url: string }[]
}
interface Fontes {
  telas: { id: number; nome: string; largura: number; altura: number; principal: boolean }[]
  janelas: { id: number; aplicativo: string; titulo: string; largura: number; altura: number }[]
  permissao: boolean
}
interface Area { x: number; y: number; largura: number; altura: number }

const OUTRO = '\u0000outro'
const VAZIO = { cliente: '', processo: '', descricao: '', url: '', titulo: '' }

export function Captura({ navegar, estado, cliente }: { navegar: Navegar; estado: Estado; cliente?: string }) {
  const { ocupado, executar } = useAcao()
  const { avisar } = useAmbiente()
  const [modo, setModo] = useState<Modo>('pagina')
  const [f, setF] = useState({ ...VAZIO, cliente: cliente ?? '' })
  const [autorizado, setAutorizado] = useState(false)
  const filtros = useDados<{ clientes: string[]; processos: string[] }>('opcoes_filtro')

  const cadastro = useDados<Cliente[]>('clientes')
  const [novoCliente, setNovoCliente] = useState(false)
  const [digitar, setDigitar] = useState(false)
  // Administradores veem cadastros de vários profissionais, que podem repetir o nome.
  const nomes = [...new Set(cadastro.dados?.map((x) => x.nome))]

  const capturar = (cmd: string, extra: object) =>
    executar(cmd, async () => {
      const r = await api<{ id: string }>(cmd, { ...f, processo: formatarProcesso(f.processo), ...extra, autorizado })
        .catch((e) => { if ((e as ErroNucleo).codigo === 'parada') return null; throw e })
      if (!r) return avisar('Captura interrompida. Nada foi salvo.')
      avisar('Evidência registrada. Originais gravados e conferidos.')
      navegar({ tela: 'evidencia', id: r.id })
    })
  const comum = { ocupado, autorizado, capturar, executar }
  const c = (k: keyof typeof VAZIO) => (v: string) => setF((x) => ({ ...x, [k]: v }))

  return (
    <>
      <Cabecalho titulo="Nova captura" />
      <Abas rotulo="Tipo de captura" atual={modo} aoMudar={setModo} abas={[['pagina', 'Página da internet'], ['tela', 'Tela inteira'], ['janela', 'Janela'], ['area', 'Área selecionada']]} />
      <div className="captura">
        <section className="quadro">
          <h2>Identificação</h2>
          {nomes.length > 0 && !digitar ? (
            <Selecao rotulo="Cliente" valor={f.cliente} aoMudar={(v) => { c('cliente')(v === OUTRO ? '' : v); setDigitar(v === OUTRO) }}
              opcoes={[['', 'Não informado'], ...nomes.map((x): [string, string] => [x, x]), [OUTRO, 'Outro, digitar o nome']]} />
          ) : (
            <Campo rotulo="Cliente" value={f.cliente} aoMudar={c('cliente')} list="clientes" />
          )}
          <div className="acoes">
            <Botao variante="simples" icone={<UserPlus size={16} />} onClick={() => setNovoCliente(true)}>Cadastrar cliente</Botao>
            {digitar && nomes.length > 0 && <Botao variante="simples" onClick={() => { setDigitar(false); c('cliente')('') }}>Escolher da lista</Botao>}
          </div>
          <Campo rotulo="Processo judicial" value={f.processo} aoMudar={c('processo')} onBlur={() => c('processo')(formatarProcesso(f.processo))} list="processos" />
          <AreaTexto rotulo="Motivo ou descrição" value={f.descricao} aoMudar={c('descricao')} />
          <p className="suave">A evidência fica na pasta do processo, em uma subpasta com a data e outra com o início deste texto.</p>
          {modo !== 'pagina' && (
            <>
              <Campo rotulo="URL da página, se houver" type="url" value={f.url} aoMudar={c('url')} placeholder="https://" ajuda="Fica registrada como informada por você." />
              {modo !== 'janela' && <Campo rotulo="Título" value={f.titulo} aoMudar={c('titulo')} />}
            </>
          )}
          <datalist id="clientes">{filtros.dados?.clientes.map((x) => <option key={x} value={x} />)}</datalist>
          <datalist id="processos">{filtros.dados?.processos.map((x) => <option key={x} value={x} />)}</datalist>
          <Marcar marcado={autorizado} aoMudar={setAutorizado}>
            Autorizo a captura do conteúdo exibido{estado.configuracoes.consultar_ip === 'sim' ? ' e a consulta do IP público em serviço externo' : ''}.
          </Marcar>
        </section>
        <section>
          {modo === 'pagina' ? <Pagina {...comum} /> : <Nativa modo={modo} estado={estado} {...comum} />}
        </section>
      </div>
      {novoCliente && <FormCliente fechar={() => setNovoCliente(false)} aoSalvar={async (nome) => { setNovoCliente(false); await cadastro.recarregar(); setDigitar(false); c('cliente')(nome) }} />}
    </>
  )
}

interface Comum {
  ocupado: string | null
  autorizado: boolean
  capturar: (cmd: string, extra: object) => Promise<boolean>
  executar: (nome: string, f: () => Promise<unknown>) => Promise<boolean>
}

function Pagina({ ocupado, autorizado, capturar, executar }: Comum) {
  const { dados: nav, setDados, erro, recarregar } = useDados<Nav>('navegador')
  const [url, setUrl] = useState('')
  const [navegador, setNavegador] = useState('')
  const [aba, setAba] = useState('')
  const [visivel, setVisivel] = useState(false)
  const { avisar } = useAmbiente()
  const [parando, setParando] = useState(false)
  const capturando = ocupado === 'capturar_pagina'
  useEffect(() => { if (!capturando) setParando(false) }, [capturando])
  const parar = async () => {
    setParando(true)
    try {
      await api('parar_captura')
    } catch (e) {
      setParando(false)
      avisar(mensagemDe(e), true)
    }
  }

  // Enquanto o navegador de coleta está aberto, acompanha as abas e os endereços.
  const aberto = nav?.aberto
  useEffect(() => {
    if (!aberto || ocupado) return
    const t = setInterval(() => document.visibilityState === 'visible' && void recarregar(), 2500)
    return () => clearInterval(t)
  }, [aberto, ocupado, recarregar])
  useEffect(() => {
    if (nav && !nav.abas.some((x) => x.id === aba)) setAba(nav.abas[0]?.id ?? '')
  }, [nav, aba])

  if (erro) return <Alerta nivel="critico">{erro}</Alerta>
  if (!nav) return null
  if (!nav.instalados.length)
    return (
      <Vazio titulo="Nenhum navegador compatível encontrado.">
        <p>A captura de página completa usa o Chrome, Edge, Brave, Chromium ou Vivaldi instalado no computador. Sem eles, use a captura de janela.</p>
      </Vazio>
    )
  return (
    <div className="pilha">
      <p>Abra a página no navegador de coleta, que tem um perfil separado do seu. Entre na sua conta nele, se o conteúdo exigir, e volte aqui para capturar. Ele aparece no Dock ou na barra de tarefas como um segundo navegador, e as próximas páginas abrem nele mesmo.</p>
      <form className="linha-campos" onSubmit={(e) => { e.preventDefault(); void executar('abrir', async () => setDados(await api<Nav>('abrir_navegador', { url, navegador: navegador || nav.instalados[0] }))) }}>
        <Campo rotulo="Endereço da página" value={url} aoMudar={setUrl} placeholder="https://" required />
        {!nav.aberto && nav.instalados.length > 1 && (
          <Selecao rotulo="Navegador" valor={navegador || nav.instalados[0]!} aoMudar={setNavegador} opcoes={nav.instalados.map((n) => [n, n])} />
        )}
        <Botao type="submit" icone={<ExternalLink size={16} />} ocupado={ocupado === 'abrir'}>Abrir página</Botao>
      </form>
      {nav.aberto && (
        <>
          <fieldset className="opcoes">
            <legend>Página a capturar ({nav.nome})</legend>
            {nav.abas.length === 0 && <p className="suave">Nenhuma página aberta.</p>}
            {nav.abas.map((t) => (
              <Opcao key={t.id} nome="aba" marcado={aba === t.id} escolher={() => setAba(t.id)} titulo={t.titulo || t.url} sub={t.url} />
            ))}
          </fieldset>
          <Marcar marcado={visivel} aoMudar={setVisivel}>Capturar só a parte visível</Marcar>
          <p className="suave">A página inteira é rolada para carregar as imagens. Conversas em painel com rolagem própria mostram só o trecho visível. Nesses casos, role e capture cada trecho.</p>
          <div className="acoes">
            <Botao variante="primario" disabled={!autorizado || !aba} ocupado={ocupado === 'capturar_pagina'} onClick={() => capturar('capturar_pagina', { aba, somente_visivel: visivel })}>Capturar página</Botao>
            {capturando && <Botao variante="perigo" icone={<Square size={16} />} ocupado={parando} onClick={parar}>{parando ? 'Parando' : 'Parar captura'}</Botao>}
            <Botao disabled={capturando} ocupado={ocupado === 'fechar'} onClick={() => executar('fechar', async () => { await api('fechar_navegador'); await recarregar() })}>Fechar navegador de coleta</Botao>
          </div>
          {capturando && <p role="status">Capturando. Páginas longas podem levar um ou dois minutos. Não mexa no navegador de coleta. Se parar, nada é salvo.</p>}
          {!autorizado && <p className="suave">Marque a autorização para liberar a captura.</p>}
          {nav.instalados.length > 1 && <p className="suave">Para usar outro navegador, feche este. A lista de navegadores volta a aparecer.</p>}
        </>
      )}
    </div>
  )
}

function Opcao({ nome, marcado, escolher, titulo, sub }: { nome: string; marcado: boolean; escolher: () => void; titulo: ReactNode; sub: ReactNode }) {
  return (
    <label className="opcao">
      <input type="radio" name={nome} checked={marcado} onChange={escolher} />
      <span><span className="corta">{titulo}</span><span className="suave corta">{sub}</span></span>
    </label>
  )
}

function Nativa({ modo, estado, ocupado, autorizado, capturar, executar }: Comum & { modo: Modo; estado: Estado }) {
  const { dados: fontes, erro, carregando, recarregar } = useDados<Fontes>('fontes')
  const [tela, setTela] = useState('todas')
  const [janela, setJanela] = useState<number | null>(null)
  const [previa, setPrevia] = useState<string | null>(null)
  const [congelada, setCongelada] = useState<{ largura: number; altura: number } | null>(null)

  useEffect(() => setPrevia(null), [janela, modo])
  useEffect(() => {
    if (congelada && modo !== 'area') {
      setCongelada(null)
      void api('descartar_quadro').catch(() => {})
    }
  }, [modo, congelada])

  if (erro) return <Alerta nivel="critico">{erro}</Alerta>
  if (!fontes) return <p className="suave">Consultando telas e janelas.</p>
  if (!fontes.permissao)
    return (
      <Vazio titulo="O macOS ainda não autorizou a gravação de tela.">
        <p>Autorize o Lex Evidencia em Ajustes do Sistema, Privacidade e Segurança, Gravação de Tela. Depois, feche e abra o aplicativo.</p>
        <div className="acoes">
          <Botao variante="primario" onClick={() => executar('permissao', async () => { await api('pedir_permissao'); await recarregar() })}>Pedir autorização</Botao>
          <Botao onClick={() => executar('ajustes', () => api('abrir_site', { site: 'permissao_tela' }))}>Abrir Ajustes do Sistema</Botao>
        </div>
      </Vazio>
    )

  const monitor = tela === 'todas' ? undefined : Number(tela)
  const opcoesTela = fontes.telas.map((t, i): [string, string] => [String(t.id), `${t.nome || `Tela ${i + 1}`} (${t.largura} × ${t.altura})${t.principal ? ', principal' : ''}`])
  const oculta = estado.configuracoes.ocultar_janela === 'sim'
  const nota = oculta && <p className="suave">A janela do Lex Evidencia some por um instante para não aparecer na imagem.</p>

  if (modo === 'tela')
    return (
      <div className="pilha">
        <Selecao rotulo="Tela" valor={tela} aoMudar={setTela} opcoes={[['todas', 'Todas as telas, uma imagem para cada'], ...opcoesTela]} />
        {nota}
        <div className="acoes"><Botao variante="primario" disabled={!autorizado} ocupado={ocupado === 'capturar_tela'} onClick={() => capturar('capturar_tela', { monitor })}>Capturar tela</Botao></div>
      </div>
    )
  if (modo === 'janela')
    return (
      <div className="pilha">
        <fieldset className="opcoes">
          <legend>Janela a capturar</legend>
          {fontes.janelas.length === 0 && <p className="suave">Nenhuma janela aberta.</p>}
          {fontes.janelas.map((j) => <Opcao key={j.id} nome="janela" marcado={janela === j.id} escolher={() => setJanela(j.id)} titulo={j.titulo} sub={`${j.aplicativo} · ${j.largura} × ${j.altura}`} />)}
        </fieldset>
        {previa && <img className="previa" src={previa} alt="Prévia da janela escolhida" />}
        {nota}
        <div className="acoes">
          <Botao variante="primario" disabled={!autorizado || janela == null} ocupado={ocupado === 'capturar_janela'} onClick={() => capturar('capturar_janela', { janela })}>Capturar janela</Botao>
          <Botao disabled={janela == null} ocupado={ocupado === 'previa'} onClick={() => executar('previa', async () => setPrevia(await api<string>('previa_janela', { janela })))}>Ver prévia</Botao>
          <Botao icone={<RefreshCw size={16} />} ocupado={carregando} onClick={() => void recarregar()}>Atualizar lista</Botao>
        </div>
      </div>
    )
  if (congelada)
    return (
      <Seletor
        dimensao={congelada}
        ocupado={ocupado === 'capturar_area'}
        cancelar={() => { setCongelada(null); void api('descartar_quadro').catch(() => {}) }}
        capturar={(a) => capturar('capturar_area', a)}
      />
    )
  return (
    <div className="pilha">
      <p>A tela é congelada e mostrada aqui para você marcar a área. Só o trecho marcado é gravado.</p>
      <Selecao rotulo="Tela" valor={tela === 'todas' ? (opcoesTela[0]?.[0] ?? '') : tela} aoMudar={setTela} opcoes={opcoesTela} />
      {nota}
      <div className="acoes">
        <Botao variante="primario" disabled={!autorizado} ocupado={ocupado === 'congelar'}
          onClick={() => executar('congelar', async () => setCongelada(await api('congelar_tela', { monitor: monitor ?? fontes.telas[0]?.id, autorizado })))}>Selecionar área</Botao>
      </div>
    </div>
  )
}

function Seletor({ dimensao, ocupado, cancelar, capturar }: { dimensao: { largura: number; altura: number }; ocupado: boolean; cancelar: () => void; capturar: (a: Area) => void }) {
  const { url, falhou } = useImagem('quadro', '')
  const ref = useRef<HTMLDivElement>(null)
  const inicio = useRef<{ x: number; y: number } | null>(null)
  const [area, setArea] = useState<Area | null>(null)
  const ponto = useCallback((e: PointerEvent) => {
    const r = ref.current!.getBoundingClientRect()
    const lim = (v: number, m: number) => Math.round(Math.min(Math.max(v, 0), 1) * m)
    return { x: lim((e.clientX - r.left) / r.width, dimensao.largura), y: lim((e.clientY - r.top) / r.height, dimensao.altura) }
  }, [dimensao])
  const pct = (v: number, t: number) => `${(v / t) * 100}%`
  const num = (k: keyof Area) => (v: string) => {
    const a = area ?? { x: 0, y: 0, largura: dimensao.largura, altura: dimensao.altura }
    const n = { ...a, [k]: Math.max(0, Math.round(Number(v) || 0)) }
    n.x = Math.min(n.x, dimensao.largura - 1)
    n.y = Math.min(n.y, dimensao.altura - 1)
    n.largura = Math.min(n.largura, dimensao.largura - n.x)
    n.altura = Math.min(n.altura, dimensao.altura - n.y)
    setArea(n)
  }
  if (falhou) return <Alerta nivel="critico">Não foi possível exibir a tela congelada.</Alerta>
  return (
    <div className="pilha">
      <div
        ref={ref}
        className="seletor"
        onPointerDown={(e) => { e.currentTarget.setPointerCapture(e.pointerId); inicio.current = ponto(e); setArea(null) }}
        onPointerMove={(e) => {
          if (!inicio.current) return
          const a = inicio.current
          const b = ponto(e)
          setArea({ x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), largura: Math.abs(a.x - b.x), altura: Math.abs(a.y - b.y) })
        }}
        onPointerUp={() => (inicio.current = null)}
      >
        {url && <img src={url} alt="Tela congelada" draggable={false} />}
        {area && <div className="marcada" style={{ left: pct(area.x, dimensao.largura), top: pct(area.y, dimensao.altura), width: pct(area.largura, dimensao.largura), height: pct(area.altura, dimensao.altura) }} />}
      </div>
      <div className="linha-campos">
        {(['x', 'y', 'largura', 'altura'] as const).map((k) => (
          <Campo key={k} rotulo={{ x: 'Esquerda', y: 'Topo', largura: 'Largura', altura: 'Altura' }[k]} type="number" min={0} value={area?.[k] ?? ''} aoMudar={num(k)} />
        ))}
      </div>
      <div className="acoes">
        <Botao variante="primario" ocupado={ocupado} disabled={!area || area.largura < 5 || area.altura < 5} onClick={() => area && capturar(area)}>Capturar área</Botao>
        <Botao onClick={cancelar}>Cancelar</Botao>
      </div>
    </div>
  )
}
