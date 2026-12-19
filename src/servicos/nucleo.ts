// Comunicação com o núcleo em Rust. Toda regra de negócio e todo acesso a disco ficam lá.
import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import * as dialogo from '@tauri-apps/plugin-dialog'

export interface ErroNucleo {
  codigo: string
  mensagem: string
}

export const desktop = isTauri()
// Em desenvolvimento, a interface pode rodar no navegador comum com `npm run ponte`.
const PONTE = 'http://127.0.0.1:1421'

type AoPerderSessao = () => void
let aoPerderSessao: AoPerderSessao = () => {}
export const definirAoPerderSessao = (f: AoPerderSessao) => {
  aoPerderSessao = f
}

function tratar(e: unknown, cmd?: string): ErroNucleo {
  const x = e as Partial<ErroNucleo>
  const erro = x?.mensagem
    ? { codigo: x.codigo ?? 'erro', mensagem: x.mensagem }
    : { codigo: 'erro', mensagem: e instanceof Error ? e.message : String(e) }
  if (erro.codigo === 'sessao') aoPerderSessao()
  // `localizar_pasta` também devolve este código enquanto a pasta não volta.
  if (erro.codigo === 'pasta_indisponivel' && cmd !== 'localizar_pasta') aoPerderSessao()
  return erro
}

async function ponte(rota: string, corpo: unknown): Promise<Response> {
  const r = await fetch(PONTE + rota, { method: 'POST', body: JSON.stringify(corpo) })
  if (!r.ok) throw await r.json()
  return r
}

export async function api<T = unknown>(cmd: string, args: object = {}): Promise<T> {
  try {
    if (!desktop && import.meta.env.DEV) return await (await ponte('/api', { cmd, args })).json()
    return await invoke<T>('api', { cmd, args })
  } catch (e) {
    throw tratar(e, cmd)
  }
}

export async function binario(tipo: 'arquivo' | 'miniatura' | 'quadro', id = ''): Promise<ArrayBuffer> {
  try {
    if (!desktop && import.meta.env.DEV) return await (await ponte('/binario', { tipo, id })).arrayBuffer()
    return await invoke<ArrayBuffer>('binario', { tipo, id })
  } catch (e) {
    throw tratar(e)
  }
}

export const mensagemDe = (e: unknown) => (e as ErroNucleo)?.mensagem ?? String(e)

const semJanela = (pergunta: string) => (import.meta.env.DEV ? window.prompt(pergunta) : null)

export async function escolherPasta(titulo: string): Promise<string | null> {
  if (!desktop) return semJanela(titulo)
  return dialogo.open({ directory: true, multiple: false, title: titulo })
}

export async function escolherArquivo(titulo: string, nome?: string, extensoes?: string[]): Promise<string | null> {
  if (!desktop) return semJanela(titulo)
  return dialogo.open({
    multiple: false,
    title: titulo,
    filters: extensoes ? [{ name: nome ?? 'Arquivos', extensions: extensoes }] : undefined,
  })
}

export async function salvarComo(nome: string, extensao: string): Promise<string | null> {
  if (!desktop) return semJanela(`Salvar ${nome}`)
  return dialogo.save({ defaultPath: nome, filters: [{ name: extensao.toUpperCase(), extensions: [extensao] }] })
}

export function escutar<T>(evento: string, f: (v: T) => void): () => void {
  if (!desktop) return () => {}
  const p = listen<T>(evento, (e) => f(e.payload))
  return () => void p.then((parar) => parar())
}

export const encerrarAgora = () => invoke('encerrar_agora')
