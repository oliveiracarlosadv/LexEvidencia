import { Camera, FileText, History, Images, LayoutDashboard, LogOut, Settings, Users, WifiOff } from 'lucide-react'
import { useCallback, useEffect, useState } from 'react'
import { Botao, Janela, useAmbiente } from './componentes/base'
import { Marca } from './componentes/marca'
import { Biblioteca } from './modulos/biblioteca/Biblioteca'
import { DetalheEvidencia } from './modulos/biblioteca/DetalheEvidencia'
import { Acesso } from './modulos/autenticacao/Acesso'
import { CodigoRecuperacao } from './modulos/autenticacao/CodigoRecuperacao'
import { PastaAusente } from './modulos/autenticacao/PastaAusente'
import { PrimeiroUso } from './modulos/autenticacao/PrimeiroUso'
import { Captura } from './modulos/captura/Captura'
import { Clientes } from './modulos/clientes/Clientes'
import { Configuracoes, type AbaConfig } from './modulos/configuracoes/Configuracoes'
import { Historico } from './modulos/historico/Historico'
import { Painel } from './modulos/painel/Painel'
import { Relatorios } from './modulos/relatorios/Relatorios'
import { api, definirAoPerderSessao, encerrarAgora, escutar, mensagemDe } from './servicos/nucleo'
import type { Estado, Perfil } from './servicos/tipos'

export type Rota =
  | { tela: 'painel' | 'captura' | 'clientes' | 'biblioteca' | 'relatorios' | 'historico' }
  | { tela: 'evidencia'; id: string }
  | { tela: 'configuracoes'; aba?: AbaConfig }
export type Navegar = (r: Rota) => void

const MENU = [
  ['painel', 'Painel', LayoutDashboard],
  ['captura', 'Capturar', Camera],
  ['biblioteca', 'Biblioteca', Images],
  ['clientes', 'Clientes', Users],
  ['relatorios', 'Relatórios', FileText],
  ['historico', 'Histórico', History],
  ['configuracoes', 'Configurações', Settings],
] as const

function aplicarTema(t: string) {
  if (t === 'claro' || t === 'escuro') document.documentElement.dataset.tema = t
  else delete document.documentElement.dataset.tema
}

export function App() {
  const { avisar } = useAmbiente()
  const [estado, setEstado] = useState<Estado | null>(null)
  const [perfil, setPerfil] = useState<Perfil | null>(null)
  const [falha, setFalha] = useState<string | null>(null)
  const [codigo, setCodigo] = useState<string | null>(null)
  const [rota, setRota] = useState<Rota>({ tela: 'painel' })
  const [online, setOnline] = useState(navigator.onLine)
  const [saida, setSaida] = useState<{ fase: string; mensagem?: string } | null>(null)

  const atualizar = useCallback(async () => {
    try {
      const e = await api<Estado>('estado')
      aplicarTema(e.configuracoes.tema ?? 'sistema')
      setPerfil(e.sessao ? await api<Perfil>('perfil') : null)
      setEstado(e)
    } catch (e) {
      setFalha(mensagemDe(e))
    }
  }, [])

  useEffect(() => {
    definirAoPerderSessao(() => setPerfil(null))
    void atualizar()
    const r = () => setOnline(navigator.onLine)
    window.addEventListener('online', r)
    window.addEventListener('offline', r)
    const paradas = [
      escutar<{ fase: string; mensagem?: string }>('encerramento', setSaida),
      escutar<{ resultado: string; detalhe: string }>('backup', (b) =>
        b.resultado === 'concluido' ? avisar('Backup automático concluído.') : avisar(`Backup automático: ${b.detalhe}`, true)),
    ]
    return () => {
      window.removeEventListener('online', r)
      window.removeEventListener('offline', r)
      paradas.forEach((p) => p())
    }
  }, [atualizar, avisar])

  // O núcleo encerra a sessão por inatividade. Aqui só se confere, sem renovar o prazo.
  useEffect(() => {
    if (!perfil) return
    const t = setInterval(() => void api<Estado>('estado').then((e) => !e.sessao && setPerfil(null)).catch(() => {}), 30_000)
    return () => clearInterval(t)
  }, [perfil])

  if (falha) return <main className="acesso"><div className="cartao"><h1>Não foi possível iniciar</h1><p>{falha}</p></div></main>
  if (!estado) return null
  if (estado.pasta_ausente) return <PastaAusente {...estado.pasta_ausente} atualizar={atualizar} />
  if (codigo) return <CodigoRecuperacao codigo={codigo} continuar={() => { setCodigo(null); void atualizar() }} />
  if (!estado.tem_usuarios) return <PrimeiroUso estado={estado} atualizar={atualizar} mostrarCodigo={setCodigo} />
  if (!perfil) return <Acesso aoEntrar={(p) => { setPerfil(p); setRota({ tela: 'painel' }); void atualizar() }} mostrarCodigo={setCodigo} />

  const ativa = rota.tela === 'evidencia' ? 'biblioteca' : rota.tela
  const sair = async () => {
    await api('sair').catch(() => {})
    setPerfil(null)
  }
  return (
    <div className="estrutura">
      <nav className="lateral" aria-label="Principal">
        <Marca />
        <ul>
          {MENU.map(([id, nome, Icone]) => (
            <li key={id}>
              <button type="button" aria-current={ativa === id ? 'page' : undefined} onClick={() => setRota({ tela: id })}>
                <Icone size={18} aria-hidden /> {nome}
              </button>
            </li>
          ))}
        </ul>
        <div className="rodape-lateral">
          {!online && (
            <p className="offline"><WifiOff size={16} aria-hidden /> Sem internet. Só a consulta de IP e a abertura de páginas dependem dela.</p>
          )}
          <button type="button" className="usuario" onClick={() => setRota({ tela: 'configuracoes', aba: 'perfil' })}>
            <strong>{perfil.nome}</strong>
            <span>{perfil.orgao} {perfil.registro}/{perfil.uf}</span>
          </button>
          <button type="button" onClick={sair}><LogOut size={18} aria-hidden /> Sair</button>
        </div>
      </nav>
      <main className="conteudo">
        {perfil.senha_provisoria && (
          <div className="alerta aviso" role="status">
            <div>Sua senha foi definida por um administrador. <button type="button" className="ligacao" onClick={() => setRota({ tela: 'configuracoes', aba: 'seguranca' })}>Crie uma senha própria</button>.</div>
          </div>
        )}
        {rota.tela === 'painel' && <Painel navegar={setRota} />}
        {rota.tela === 'captura' && <Captura navegar={setRota} estado={estado} />}
        {rota.tela === 'biblioteca' && <Biblioteca navegar={setRota} perfil={perfil} />}
        {rota.tela === 'clientes' && <Clientes navegar={setRota} perfil={perfil} />}
        {rota.tela === 'evidencia' && <DetalheEvidencia key={rota.id} id={rota.id} navegar={setRota} perfil={perfil} />}
        {rota.tela === 'relatorios' && <Relatorios navegar={setRota} />}
        {rota.tela === 'historico' && <Historico navegar={setRota} perfil={perfil} />}
        {rota.tela === 'configuracoes' && (
          <Configuracoes aba={rota.aba} navegar={setRota} perfil={perfil} estado={estado} atualizar={atualizar} mostrarCodigo={setCodigo} />
        )}
      </main>
      {saida && (
        <Janela titulo={saida.fase === 'backup' ? 'Fazendo backup antes de sair' : 'O backup não foi concluído'}>
          <p>{saida.fase === 'backup' ? 'O aplicativo fecha sozinho quando o backup terminar.' : saida.mensagem}</p>
          {saida.fase === 'falha' && (
            <div className="acoes fim">
              <Botao onClick={() => setSaida(null)}>Continuar no aplicativo</Botao>
              <Botao variante="perigo" onClick={() => void encerrarAgora()}>Sair sem backup</Botao>
            </div>
          )}
        </Janela>
      )}
    </div>
  )
}
