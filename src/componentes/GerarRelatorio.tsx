import { useState } from 'react'
import { api, escolherPasta } from '../servicos/nucleo'
import { Botao, Janela, Marcar, useAcao, useAmbiente } from './base'

export function GerarRelatorio({ ids, fechar }: { ids: string[]; fechar: (gerou: boolean) => void }) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const [consolidado, setConsolidado] = useState(false)
  const [pasta, setPasta] = useState<string | null>(null)
  const varias = ids.length > 1
  return (
    <Janela titulo={varias ? `Relatório de ${ids.length} evidências` : 'Relatório em PDF'} fechar={() => !ocupado && fechar(false)}>
      <p>A integridade dos arquivos é conferida antes, e o resultado consta no documento. O PDF fica na pasta de relatórios.</p>
      {varias && <Marcar marcado={consolidado} aoMudar={setConsolidado}>Reunir tudo em um único PDF</Marcar>}
      {pasta && <p className="caminho">Cópia em: {pasta}</p>}
      <div className="acoes fim">
        <Botao disabled={!!ocupado} onClick={() => executar('pasta', async () => setPasta((await escolherPasta('Salvar uma cópia em')) ?? pasta))}>Salvar cópia em outra pasta</Botao>
        <Botao disabled={!!ocupado} onClick={() => fechar(false)}>Cancelar</Botao>
        <Botao variante="primario" ocupado={ocupado === 'gerar'} onClick={() => executar('gerar', async () => {
          const r = await api<{ arquivos: { id?: string }[] }>('gerar_relatorio', { ids, consolidado, pasta })
          avisar(`${r.arquivos.length} relatório(s) gerado(s).`)
          const id = r.arquivos[0]?.id
          if (r.arquivos.length === 1) await api('abrir', id ? { arquivo: id } : { local: 'consolidados' })
          fechar(true)
        })}>Gerar PDF</Botao>
      </div>
    </Janela>
  )
}
