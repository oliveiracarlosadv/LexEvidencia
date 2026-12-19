import { FolderOpen } from 'lucide-react'
import type { Navegar } from '../../App'
import { Alerta, Botao, Cabecalho, useAcao, useDados, Vazio } from '../../componentes/base'
import { dataHora, tamanho } from '../../servicos/formatos'
import { api } from '../../servicos/nucleo'

interface Item { id: string; nome: string; tamanho: number; sha256: string; criado_em: string; evidencia: string; titulo: string | null }

export function Relatorios({ navegar }: { navegar: Navegar }) {
  const { dados, erro } = useDados<Item[]>('relatorios')
  const { executar } = useAcao()
  return (
    <>
      <Cabecalho titulo="Relatórios">
        <Botao icone={<FolderOpen size={16} />} onClick={() => executar('pasta', () => api('abrir', { local: 'relatorios' }))}>Abrir pasta</Botao>
        <Botao variante="primario" onClick={() => navegar({ tela: 'biblioteca' })}>Escolher evidências</Botao>
      </Cabecalho>
      {erro && <Alerta nivel="critico">{erro}</Alerta>}
      {dados?.length === 0 && <Vazio titulo="Nenhum relatório gerado."><p>Selecione uma ou mais evidências na biblioteca para gerar o PDF.</p></Vazio>}
      {!!dados?.length && (
        <table className="tabela">
          <thead><tr><th>Evidência</th><th>Gerado em</th><th>Tamanho</th><th>SHA-256</th><th /></tr></thead>
          <tbody>
            {dados.map((r) => (
              <tr key={r.id}>
                <td><button type="button" className="ligacao" onClick={() => navegar({ tela: 'evidencia', id: r.evidencia })}>{r.titulo || r.evidencia}</button></td>
                <td>{dataHora(r.criado_em)}</td>
                <td>{tamanho(r.tamanho)}</td>
                <td><code title={r.sha256}>{r.sha256.slice(0, 16)}…</code></td>
                <td><Botao onClick={() => executar('abrir', () => api('abrir', { arquivo: r.id }))}>Abrir PDF</Botao></td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      <p className="suave">Relatórios que reúnem várias evidências ficam na pasta CONSOLIDADOS.</p>
    </>
  )
}
