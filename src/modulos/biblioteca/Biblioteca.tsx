import { FileText, ShieldCheck, Table } from 'lucide-react'
import { useEffect, useState } from 'react'
import type { Navegar } from '../../App'
import { Alerta, Botao, Cabecalho, Campo, Selecao, useAcao, useAmbiente, useDados, Vazio } from '../../componentes/base'
import { CartaoEvidencia } from '../../componentes/CartaoEvidencia'
import { GerarRelatorio } from '../../componentes/GerarRelatorio'
import { TIPOS } from '../../servicos/formatos'
import { api, salvarComo } from '../../servicos/nucleo'
import type { Perfil, Resumo } from '../../servicos/tipos'

const F = { texto: '', cliente: '', processo: '', dominio: '', tipo: '', usuario: '', de: '', ate: '', excluidas: false }
const PAGINA = 24
// Mantém os filtros ao voltar de uma evidência.
let memoria = F
export const filtrarPorCliente = (cliente: string) => void (memoria = { ...F, cliente })

export function Biblioteca({ navegar, perfil }: { navegar: Navegar; perfil: Perfil }) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const [f, setF] = useState(memoria)
  const [inicio, setInicio] = useState(0)
  const [sel, setSel] = useState<Set<string>>(new Set())
  const [relatorio, setRelatorio] = useState(false)
  const op = useDados<{ dominios: string[]; clientes: string[]; processos: string[]; usuarios: { id: string; nome: string }[] }>('opcoes_filtro').dados
  const { dados, erro } = useDados<{ total: number; itens: Resumo[] }>('evidencias', { ...f, limite: PAGINA, inicio })
  useEffect(() => {
    memoria = f
    setInicio(0)
    setSel(new Set())
  }, [f])
  const m = (k: keyof typeof F) => (v: string) => setF((x) => ({ ...x, [k]: v }))
  const lista = (t: string, l: string[] = []): [string, string][] => [['', t], ...l.map((x): [string, string] => [x, x])]
  const marcar = (id: string) => setSel((s) => { const n = new Set(s); if (!n.delete(id)) n.add(id); return n })
  const itens = dados?.itens ?? []
  const todos = itens.length > 0 && itens.every((e) => sel.has(e.id))

  return (
    <>
      <Cabecalho titulo={f.excluidas ? 'Lixeira' : 'Biblioteca'}>
        {!f.excluidas && (
          <>
            <Botao icone={<ShieldCheck size={16} />} ocupado={ocupado === 'verificar'} onClick={() => executar('verificar', async () => {
              const r = await api<{ total: number; falhas: { id: string }[] }>('verificar_todas')
              if (r.falhas.length) avisar(`${r.falhas.length} de ${r.total} com problema: ${r.falhas.map((x) => x.id).join(', ')}`, true)
              else avisar(`${r.total} evidência(s) íntegra(s).`)
            })}>Verificar todas</Botao>
            <Botao icone={<Table size={16} />} ocupado={ocupado === 'csv'} onClick={() => executar('csv', async () => {
              const destino = await salvarComo('evidencias.csv', 'csv')
              if (!destino) return
              const r = await api<{ quantidade: number }>('exportar_csv', { destino, filtros: f })
              avisar(`${r.quantidade} registro(s) exportado(s).`)
            })}>Exportar lista</Botao>
          </>
        )}
        <Botao onClick={() => setF({ ...F, excluidas: !f.excluidas })}>{f.excluidas ? 'Voltar à biblioteca' : 'Lixeira'}</Botao>
      </Cabecalho>
      <div className="filtros">
        <Campo rotulo="Pesquisar" type="search" value={f.texto} aoMudar={m('texto')} placeholder="Título, URL, descrição ou identificador" />
        <Selecao rotulo="Cliente" valor={f.cliente} aoMudar={m('cliente')} opcoes={lista('Todos', op?.clientes)} />
        <Selecao rotulo="Processo" valor={f.processo} aoMudar={m('processo')} opcoes={lista('Todos', op?.processos)} />
        <Selecao rotulo="Domínio" valor={f.dominio} aoMudar={m('dominio')} opcoes={lista('Todos', op?.dominios)} />
        <Selecao rotulo="Tipo" valor={f.tipo} aoMudar={m('tipo')} opcoes={[['', 'Todos'], ...Object.entries(TIPOS)]} />
        {perfil.papel === 'administrador' && <Selecao rotulo="Responsável" valor={f.usuario} aoMudar={m('usuario')} opcoes={[['', 'Todos'], ...(op?.usuarios ?? []).map((u): [string, string] => [u.id, u.nome])]} />}
        <Campo rotulo="De" type="date" value={f.de} aoMudar={m('de')} />
        <Campo rotulo="Até" type="date" value={f.ate} aoMudar={m('ate')} />
      </div>
      {erro && <Alerta nivel="critico">{erro}</Alerta>}
      {dados && itens.length === 0 && <Vazio titulo={f.excluidas ? 'A lixeira está vazia.' : 'Nenhuma evidência encontrada.'} />}
      {itens.length > 0 && (
        <>
          <div className="barra-selecao">
            <span>{dados!.total} evidência(s)</span>
            {!f.excluidas && (
              <>
                <Botao variante="simples" onClick={() => setSel((s) => { const n = new Set(s); itens.forEach((e) => (todos ? n.delete(e.id) : n.add(e.id))); return n })}>{todos ? 'Desmarcar página' : 'Selecionar página'}</Botao>
                {sel.size > 0 && <Botao variante="primario" icone={<FileText size={16} />} onClick={() => setRelatorio(true)}>Gerar relatório de {sel.size}</Botao>}
              </>
            )}
          </div>
          <div className="galeria">
            {itens.map((e) => (
              <CartaoEvidencia key={e.id} e={e} abrir={() => navegar({ tela: 'evidencia', id: e.id })}>
                {!f.excluidas && <input type="checkbox" className="selecionar" checked={sel.has(e.id)} onChange={() => marcar(e.id)} aria-label={`Selecionar ${e.titulo || e.id}`} />}
              </CartaoEvidencia>
            ))}
          </div>
          {dados!.total > PAGINA && (
            <div className="acoes">
              <Botao disabled={inicio === 0} onClick={() => setInicio(inicio - PAGINA)}>Anteriores</Botao>
              <span>{inicio + 1} a {Math.min(inicio + PAGINA, dados!.total)} de {dados!.total}</span>
              <Botao disabled={inicio + PAGINA >= dados!.total} onClick={() => setInicio(inicio + PAGINA)}>Próximas</Botao>
            </div>
          )}
        </>
      )}
      {relatorio && <GerarRelatorio ids={[...sel]} fechar={() => setRelatorio(false)} />}
    </>
  )
}
