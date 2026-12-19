import { ShieldCheck } from 'lucide-react'
import { useState } from 'react'
import type { Navegar } from '../../App'
import { Alerta, Botao, Cabecalho, Campo, useAcao, useAmbiente, useDados, Vazio } from '../../componentes/base'
import { acao, dataHora } from '../../servicos/formatos'
import { api } from '../../servicos/nucleo'
import type { Atividade, Perfil } from '../../servicos/tipos'

export function Historico({ navegar, perfil }: { navegar: Navegar; perfil: Perfil }) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const [texto, setTexto] = useState('')
  const [de, setDe] = useState('')
  const [ate, setAte] = useState('')
  const [limite, setLimite] = useState(100)
  const { dados, erro } = useDados<Atividade[]>('atividades', { texto, de, ate, limite })
  return (
    <>
      <Cabecalho titulo="Histórico">
        {perfil.papel === 'administrador' && (
          <Botao icone={<ShieldCheck size={16} />} ocupado={ocupado === 'conferir'} onClick={() => executar('conferir', async () => {
            const r = await api<{ total: number; falha: number | null }>('conferir_atividades')
            if (r.falha == null) avisar(`Histórico íntegro: ${r.total} registros encadeados.`)
            else avisar(`O registro ${r.falha} do histórico foi adulterado.`, true)
          })}>Conferir histórico</Botao>
        )}
      </Cabecalho>
      <div className="filtros">
        <Campo rotulo="Pesquisar" type="search" value={texto} aoMudar={setTexto} placeholder="Identificador, usuário ou detalhe" />
        <Campo rotulo="De" type="date" value={de} aoMudar={setDe} />
        <Campo rotulo="Até" type="date" value={ate} aoMudar={setAte} />
      </div>
      {erro && <Alerta nivel="critico">{erro}</Alerta>}
      {dados?.length === 0 && <Vazio titulo="Nenhuma atividade encontrada." />}
      {!!dados?.length && (
        <table className="tabela">
          <thead><tr><th>Data</th><th>Operação</th><th>Usuário</th><th>Detalhe</th></tr></thead>
          <tbody>
            {dados.map((a) => (
              <tr key={a.seq}>
                <td className="nowrap">{dataHora(a.quando)}</td>
                <td>{acao(a.acao)}</td>
                <td>{a.usuario}</td>
                <td className="quebra">
                  {a.alvo.startsWith('LEX-') ? <button type="button" className="ligacao" onClick={() => navegar({ tela: 'evidencia', id: a.alvo })}>{a.alvo}</button> : /^[0-9a-f-]{36}$/.test(a.alvo) ? null : a.alvo}
                  {a.detalhe && <div className="suave">{a.detalhe}</div>}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {dados?.length === limite && limite < 1000 && <Botao onClick={() => setLimite(Math.min(1000, limite + 200))}>Mostrar mais</Botao>}
    </>
  )
}
