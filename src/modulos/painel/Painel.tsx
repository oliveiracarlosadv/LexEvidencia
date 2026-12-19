import { Camera } from 'lucide-react'
import { useState } from 'react'
import type { Navegar } from '../../App'
import { Alerta, Botao, Cabecalho, Campo, useDados, Vazio } from '../../componentes/base'
import { CartaoEvidencia } from '../../componentes/CartaoEvidencia'
import { acao, dataHora, mesCurto, preencherMeses } from '../../servicos/formatos'
import type { Atividade, Resumo } from '../../servicos/tipos'

interface Dados {
  evidencias: number
  dominios: number
  clientes: number
  processos: number
  usuarios: number
  sem_verificacao: number
  ultimo_backup: { quando: string; resultado: string } | null
  por_mes: { nome: string; total: number }[]
  por_dominio: { nome: string; total: number }[]
  recentes: Resumo[]
}

export function Painel({ navegar }: { navegar: Navegar }) {
  const [texto, setTexto] = useState('')
  const [de, setDe] = useState('')
  const [ate, setAte] = useState('')
  const { dados: d, erro } = useDados<Dados>('painel', { texto, de, ate })
  const { dados: ativ } = useDados<Atividade[]>('atividades', { limite: 8 })
  const { dados: arm } = useDados<{ alertas: { nivel: 'aviso' | 'critico'; texto: string }[] }>('armazenamento')
  const filtrado = !!(texto || de || ate)
  return (
    <>
      <Cabecalho titulo="Painel">
        <Botao variante="primario" icone={<Camera size={16} />} onClick={() => navegar({ tela: 'captura' })}>Nova captura</Botao>
      </Cabecalho>
      {arm?.alertas.map((a) => <Alerta key={a.texto} nivel={a.nivel}>{a.texto}</Alerta>)}
      {erro && <Alerta nivel="critico">{erro}</Alerta>}
      <div className="filtros">
        <Campo rotulo="Pesquisar" type="search" value={texto} aoMudar={setTexto} placeholder="Título, URL, cliente ou processo" />
        <Campo rotulo="De" type="date" value={de} aoMudar={setDe} />
        <Campo rotulo="Até" type="date" value={ate} aoMudar={setAte} />
      </div>
      {d && (
        <>
          <dl className="indicadores">
            <Indicador nome="Evidências" valor={d.evidencias} />
            <Indicador nome="Domínios" valor={d.dominios} />
            <Indicador nome="Clientes" valor={d.clientes} />
            <Indicador nome="Processos" valor={d.processos} />
            <Indicador nome="Usuários ativos" valor={d.usuarios} />
            <Indicador nome="Ainda não verificadas" valor={d.sem_verificacao} />
          </dl>
          {d.evidencias === 0 ? (
            <Vazio titulo={filtrado ? 'Nenhuma evidência corresponde ao filtro.' : 'Nenhuma evidência registrada.'}>
              {!filtrado && <p>A primeira captura aparece aqui, com data, hash e dados técnicos.</p>}
            </Vazio>
          ) : (
            <>
              <section>
                <h2>Capturas recentes</h2>
                <div className="galeria">{d.recentes.map((e) => <CartaoEvidencia key={e.id} e={e} abrir={() => navegar({ tela: 'evidencia', id: e.id })} />)}</div>
              </section>
              <div className="duas">
                <section>
                  <h2>Evidências por mês</h2>
                  <Colunas itens={preencherMeses(d.por_mes)} />
                </section>
                <section>
                  <h2>Domínios mais registrados</h2>
                  {d.por_dominio.length ? (
                    <table className="tabela"><tbody>{d.por_dominio.map((x) => <tr key={x.nome}><td>{x.nome}</td><td className="num">{x.total}</td></tr>)}</tbody></table>
                  ) : <p className="suave">As capturas deste período não têm domínio informado.</p>}
                </section>
              </div>
            </>
          )}
        </>
      )}
      <section>
        <h2>Atividades recentes</h2>
        <ul className="linhas">
          {ativ?.map((a) => (
            <li key={a.seq}><time>{dataHora(a.quando)}</time><span>{acao(a.acao)}</span><span className="suave">{a.usuario}</span></li>
          ))}
        </ul>
        <Botao variante="simples" onClick={() => navegar({ tela: 'historico' })}>Ver histórico completo</Botao>
      </section>
    </>
  )
}

function Indicador({ nome, valor }: { nome: string; valor: number }) {
  return <div><dt>{nome}</dt><dd>{valor.toLocaleString('pt-BR')}</dd></div>
}

function Colunas({ itens }: { itens: { nome: string; total: number }[] }) {
  const max = Math.max(1, ...itens.map((i) => i.total))
  return (
    <div className="colunas" role="list">
      {itens.map((i) => (
        <div key={i.nome} role="listitem" tabIndex={0} aria-label={`${mesCurto(i.nome)}: ${i.total}`} title={`${mesCurto(i.nome)}: ${i.total}`}>
          <span className="valor">{i.total || ''}</span>
          <span className="barra" style={{ height: `${(i.total / max) * 100}%` }} />
          <span className="mes">{mesCurto(i.nome)}</span>
        </div>
      ))}
    </div>
  )
}
