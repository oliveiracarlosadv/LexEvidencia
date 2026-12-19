import { Camera, FileText, History, Images, LayoutDashboard, LogOut, Settings, Users, WifiOff } from 'lucide-react'
import { useCallback, useEffect, useState } from 'react'
import { Alerta, Botao, Janela, useAmbiente } from './componentes/base'
import { Marca } from './componentes/marca'
import { Biblioteca } from './modulos/biblioteca/Biblioteca'
import { DetalheEvidencia } from './modulos/biblioteca/DetalheEvidencia'
import { Acesso } from './modulos/autenticacao/Acesso'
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
  | { tela: 'painel' | 'clientes' | 'biblioteca' | 'relatorios' | 'historico' }
  | { tela: 'captura'; cliente?: string }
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
  const [rota, setRota] = useState<Rota>({ tela: 'painel' })
  const [online, setOnline] = useState(navigator.onLine)
  const [saida, setSaida] = useState<{ fase: string; mensagem?: string } | null>(null)

  const atualizar = useCallback(async () => {
    try {
      const e = await api<Estado>('estado')
      aplicarTema(e.configuracoes.tema ?? 'sistema')
      setPerfil(e.sessao ? await api<Perfil>('perfil') : !e.pasta_ausente && e.usuarios.length === 1 ? await api<Perfil>('entrar') : null)
      setEstado(e)
    } catch (e) {
      setFalha(mensagemDe(e))
    }
  }, [])

  useEffect(() => {
    definirAoPerderSessao(() => void atualizar())
    void atualizar()
    const r = () => setOnline(navigator.onLine)
    window.addEventListener('online', r)
    window.addEventListener('offline', r)
    // Ao voltar para o aplicativo, confere se a pasta dos dados continua no lugar.
    const foco = () => void api<Estado>('estado').then((e) => { if (e.pasta_ausente) return atualizar() }).catch(() => {})
    window.addEventListener('focus', foco)
    const paradas = [
      escutar<{ fase: string; mensagem?: string }>('encerramento', setSaida),
      escutar<{ resultado: string; detalhe: string }>('backup', (b) =>
        b.resultado === 'concluido' ? avisar('Backup automático concluído.') : avisar(`Backup automático: ${b.detalhe}`, true)),
    ]
    return () => {
      window.removeEventListener('online', r)
      window.removeEventListener('offline', r)
      window.removeEventListener('focus', foco)
      paradas.forEach((p) => p())
    }
  }, [atualizar, avisar])

  if (falha) return <main className="acesso"><div className="cartao"><h1>Não foi possível iniciar</h1><p>{falha}</p></div></main>
  if (!estado) return null
  if (estado.pasta_ausente) return <PastaAusente {...estado.pasta_ausente} sistema={estado.sistema} atualizar={atualizar} />
  if (!estado.tem_usuarios) return <PrimeiroUso estado={estado} atualizar={atualizar} />
  if (!perfil) return <Acesso usuarios={estado.usuarios} aoEntrar={(p) => { setPerfil(p); setRota({ tela: 'painel' }); void atualizar() }} />

  const ativa = rota.tela === 'evidencia' ? 'biblioteca' : rota.tela
  const sair = async () => {
    await api('sair').catch(() => {})
    await atualizar()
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
          {estado.usuarios.length > 1 && <button type="button" onClick={sair}><LogOut size={18} aria-hidden /> Trocar usuário</button>}
        </div>
      </nav>
      <main className="conteudo">
        {!perfil.cpf && rota.tela !== 'configuracoes' && (
          <Alerta>Informe de novo o CPF e o telefone no <button type="button" className="ligacao" onClick={() => setRota({ tela: 'configuracoes', aba: 'perfil' })}>seu perfil</button>. Eles estavam cifrados com a senha, que não existe mais.</Alerta>
        )}
        {rota.tela === 'painel' && <Painel navegar={setRota} />}
        {rota.tela === 'captura' && <Captura navegar={setRota} estado={estado} cliente={rota.cliente} />}
        {rota.tela === 'biblioteca' && <Biblioteca navegar={setRota} perfil={perfil} />}
        {rota.tela === 'clientes' && <Clientes navegar={setRota} perfil={perfil} />}
        {rota.tela === 'evidencia' && <DetalheEvidencia key={rota.id} id={rota.id} navegar={setRota} perfil={perfil} />}
        {rota.tela === 'relatorios' && <Relatorios navegar={setRota} />}
        {rota.tela === 'historico' && <Historico navegar={setRota} perfil={perfil} />}
        {rota.tela === 'configuracoes' && (
          <Configuracoes aba={rota.aba} navegar={setRota} perfil={perfil} estado={estado} atualizar={atualizar} />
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
