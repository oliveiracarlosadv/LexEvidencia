import { LoaderCircle, TriangleAlert } from 'lucide-react'
import {
  createContext, useCallback, useContext, useEffect, useId, useRef, useState,
  type ButtonHTMLAttributes, type InputHTMLAttributes, type ReactNode, type TextareaHTMLAttributes,
} from 'react'
import { api, binario, mensagemDe } from '../servicos/nucleo'

type VarianteBotao = 'primario' | 'secundario' | 'perigo' | 'simples'
interface PropsBotao extends ButtonHTMLAttributes<HTMLButtonElement> {
  variante?: VarianteBotao
  icone?: ReactNode
  ocupado?: boolean
}
export function Botao({ variante = 'secundario', icone, ocupado, children, disabled, ...r }: PropsBotao) {
  return (
    <button type="button" className={`botao ${variante}`} disabled={disabled || ocupado} aria-busy={ocupado} {...r}>
      {ocupado ? <LoaderCircle className="girar" size={16} /> : icone}
      {children}
    </button>
  )
}

interface PropsCampo extends Omit<InputHTMLAttributes<HTMLInputElement>, 'onChange'> {
  rotulo: string
  ajuda?: ReactNode
  aoMudar?: (v: string) => void
}
export function Campo({ rotulo, ajuda, aoMudar, ...r }: PropsCampo) {
  const id = useId()
  return (
    <div className="campo">
      <label htmlFor={id}>{rotulo}</label>
      <input id={id} aria-describedby={ajuda ? `${id}a` : undefined} onChange={(e) => aoMudar?.(e.target.value)} {...r} />
      {ajuda && <small id={`${id}a`}>{ajuda}</small>}
    </div>
  )
}

interface PropsTexto extends Omit<TextareaHTMLAttributes<HTMLTextAreaElement>, 'onChange'> {
  rotulo: string
  aoMudar: (v: string) => void
}
export function AreaTexto({ rotulo, aoMudar, ...r }: PropsTexto) {
  const id = useId()
  return (
    <div className="campo">
      <label htmlFor={id}>{rotulo}</label>
      <textarea id={id} rows={3} onChange={(e) => aoMudar(e.target.value)} {...r} />
    </div>
  )
}

interface PropsSelecao {
  rotulo: string
  valor: string
  aoMudar: (v: string) => void
  opcoes: [string, string][]
  disabled?: boolean
  ajuda?: ReactNode
}
export function Selecao({ rotulo, valor, aoMudar, opcoes, disabled, ajuda }: PropsSelecao) {
  const id = useId()
  return (
    <div className="campo">
      <label htmlFor={id}>{rotulo}</label>
      <select id={id} value={valor} disabled={disabled} onChange={(e) => aoMudar(e.target.value)}>
        {opcoes.map(([v, t]) => <option key={v} value={v}>{t}</option>)}
      </select>
      {ajuda && <small>{ajuda}</small>}
    </div>
  )
}

export function Marcar({ marcado, aoMudar, children, disabled }: { marcado: boolean; aoMudar: (v: boolean) => void; children: ReactNode; disabled?: boolean }) {
  return (
    <label className="marcar">
      <input type="checkbox" checked={marcado} disabled={disabled} onChange={(e) => aoMudar(e.target.checked)} />
      <span>{children}</span>
    </label>
  )
}

export function Alerta({ nivel = 'aviso', children }: { nivel?: 'aviso' | 'critico' | 'info'; children: ReactNode }) {
  return (
    <div className={`alerta ${nivel}`} role={nivel === 'critico' ? 'alert' : 'status'}>
      {nivel !== 'info' && <TriangleAlert size={18} aria-hidden />}
      <div>{children}</div>
    </div>
  )
}

export function Vazio({ titulo, children }: { titulo: string; children?: ReactNode }) {
  return (
    <div className="vazio">
      <strong>{titulo}</strong>
      {children}
    </div>
  )
}

export function Cabecalho({ titulo, children }: { titulo: ReactNode; children?: ReactNode }) {
  return (
    <header className="cabecalho">
      <h1>{titulo}</h1>
      {children && <div className="acoes">{children}</div>}
    </header>
  )
}

export function Abas<T extends string>({ abas, atual, aoMudar, rotulo }: { abas: [T, string][]; atual: T; aoMudar: (a: T) => void; rotulo: string }) {
  return (
    <div className="abas" role="group" aria-label={rotulo}>
      {abas.map(([id, t]) => (
        <button type="button" key={id} aria-pressed={atual === id} onClick={() => aoMudar(id)}>{t}</button>
      ))}
    </div>
  )
}

/* Avisos e confirmação */
interface PedidoConfirmacao {
  titulo: string
  texto: ReactNode
  confirmar: string
  perigo?: boolean
  /** Texto que o usuário precisa digitar para liberar o botão. */
  digitar?: string
}
interface Ambiente {
  avisar: (texto: string, erro?: boolean) => void
  confirmar: (p: PedidoConfirmacao) => Promise<boolean>
}
const Ctx = createContext<Ambiente>(null as unknown as Ambiente)
export const useAmbiente = () => useContext(Ctx)

export function ProvedorAmbiente({ children }: { children: ReactNode }) {
  const [avisos, setAvisos] = useState<{ id: number; texto: string; erro: boolean }[]>([])
  const [pedido, setPedido] = useState<(PedidoConfirmacao & { resolver: (v: boolean) => void }) | null>(null)
  const avisar = useCallback((texto: string, erro = false) => {
    const id = Math.random()
    setAvisos((l) => [...l.slice(-3), { id, texto, erro }])
    setTimeout(() => setAvisos((l) => l.filter((a) => a.id !== id)), erro ? 9000 : 5000)
  }, [])
  const confirmar = useCallback((p: PedidoConfirmacao) => new Promise<boolean>((resolver) => setPedido({ ...p, resolver })), [])
  const [valor] = useState({ avisar, confirmar })
  const fechar = (v: boolean) => {
    pedido?.resolver(v)
    setPedido(null)
  }
  return (
    <Ctx.Provider value={valor}>
      {children}
      {pedido && <Confirmacao p={pedido} fechar={fechar} />}
      <div className="avisos" aria-live="polite">
        {avisos.map((a) => (
          <div key={a.id} className={a.erro ? 'aviso erro' : 'aviso'}>
            <span>{a.texto}</span>
            <button type="button" onClick={() => setAvisos((l) => l.filter((x) => x.id !== a.id))}>Fechar</button>
          </div>
        ))}
      </div>
    </Ctx.Provider>
  )
}

function Confirmacao({ p, fechar }: { p: PedidoConfirmacao; fechar: (v: boolean) => void }) {
  const [digitado, setDigitado] = useState('')
  return (
    <Janela titulo={p.titulo} fechar={() => fechar(false)}>
      <div className="corpo-texto">{p.texto}</div>
      {p.digitar && <Campo rotulo={`Digite ${p.digitar} para confirmar`} value={digitado} aoMudar={setDigitado} autoFocus />}
      <div className="acoes fim">
        <Botao onClick={() => fechar(false)}>Cancelar</Botao>
        <Botao variante={p.perigo ? 'perigo' : 'primario'} disabled={!!p.digitar && digitado.trim() !== p.digitar} onClick={() => fechar(true)}>
          {p.confirmar}
        </Botao>
      </div>
    </Janela>
  )
}

export function Janela({ titulo, fechar, children, larga }: { titulo: string; fechar?: () => void; children: ReactNode; larga?: boolean }) {
  const ref = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    const d = ref.current
    d?.showModal()
    return () => d?.close()
  }, [])
  return (
    <dialog
      ref={ref}
      className={larga ? 'janela larga' : 'janela'}
      aria-label={titulo}
      onCancel={(e) => {
        e.preventDefault()
        fechar?.()
      }}
    >
      <h2>{titulo}</h2>
      {children}
    </dialog>
  )
}

/** Carrega dados do núcleo e permite recarregar. */
export function useDados<T>(cmd: string, args: object = {}) {
  const chave = JSON.stringify(args)
  const [dados, setDados] = useState<T | null>(null)
  const [erro, setErro] = useState<string | null>(null)
  const [carregando, setCarregando] = useState(true)
  const vez = useRef(0)
  const recarregar = useCallback(async () => {
    const minha = ++vez.current
    setCarregando(true)
    try {
      const d = await api<T>(cmd, JSON.parse(chave))
      if (minha === vez.current) {
        setDados(d)
        setErro(null)
      }
    } catch (e) {
      if (minha === vez.current) setErro(mensagemDe(e))
    } finally {
      if (minha === vez.current) setCarregando(false)
    }
  }, [cmd, chave])
  useEffect(() => {
    void recarregar()
    return () => void vez.current++
  }, [recarregar])
  return { dados, setDados, erro, carregando, recarregar }
}

/** Executa uma ação mostrando estado ocupado e avisando erros. */
export function useAcao() {
  const { avisar } = useAmbiente()
  const [ocupado, setOcupado] = useState<string | null>(null)
  const executar = useCallback(
    async (nome: string, f: () => Promise<unknown>) => {
      setOcupado(nome)
      try {
        await f()
        return true
      } catch (e) {
        avisar(mensagemDe(e), true)
        return false
      } finally {
        setOcupado(null)
      }
    },
    [avisar],
  )
  return { ocupado, executar }
}

export function useImagem(tipo: 'arquivo' | 'miniatura' | 'quadro', id: string | null) {
  const [url, setUrl] = useState<string | null>(null)
  const [falhou, setFalhou] = useState(false)
  useEffect(() => {
    setUrl(null)
    setFalhou(false)
    if (id == null) return
    let u = ''
    let ativo = true
    binario(tipo, id)
      .then((b) => {
        if (ativo) setUrl((u = URL.createObjectURL(new Blob([b], { type: tipo === 'miniatura' ? 'image/jpeg' : 'image/png' }))))
      })
      .catch(() => ativo && setFalhou(true))
    return () => {
      ativo = false
      if (u) URL.revokeObjectURL(u)
    }
  }, [tipo, id])
  return { url, falhou }
}

export function Miniatura({ id }: { id: string | null }) {
  const { url, falhou } = useImagem('miniatura', id)
  return (
    <div className="miniatura">
      {url ? <img src={url} alt="" loading="lazy" /> : <span>{falhou ? 'Arquivo indisponível' : id ? '' : 'Sem imagem'}</span>}
    </div>
  )
}
