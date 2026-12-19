import { FolderOpen } from 'lucide-react'
import { useState } from 'react'
import { api, escolherPasta } from '../servicos/nucleo'
import { Botao, Janela, Marcar, useAcao, useAmbiente, useDados } from './base'

export function GerarRelatorio({ ids, fechar }: { ids: string[]; fechar: (gerou: boolean) => void }) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const { dados: ultima } = useDados<{ pasta: string | null }>('pasta_pdf')
  const [consolidado, setConsolidado] = useState(false)
  const [ampliar, setAmpliar] = useState(true)
  const [escolhida, setEscolhida] = useState<string | null>(null)
  const pasta = escolhida ?? ultima?.pasta ?? null
  const varias = ids.length > 1
  const escolher = async () => {
    const p = await escolherPasta('Onde salvar o relatório em PDF')
    if (p) setEscolhida(p)
    return p
  }
  return (
    <Janela titulo={varias ? `Relatório de ${ids.length} evidências` : 'Relatório em PDF'} fechar={() => !ocupado && fechar(false)}>
      <p>{pasta ? 'O PDF será salvo nesta pasta:' : 'Ao gerar, você escolhe a pasta onde o PDF será salvo.'}</p>
      {pasta && (
        <>
          <p className="caminho">{pasta}</p>
          <div><Botao icone={<FolderOpen size={16} />} disabled={!!ocupado} onClick={() => executar('pasta', escolher)}>Escolher outra pasta</Botao></div>
        </>
      )}
      {varias && <Marcar marcado={consolidado} aoMudar={setConsolidado}>Reunir tudo em um único PDF</Marcar>}
      <Marcar marcado={ampliar} aoMudar={setAmpliar}>Em capturas compridas, acrescentar ampliações para leitura</Marcar>
      <p className="suave">Cada captura sai inteira em uma página. O aplicativo confere a integridade dos arquivos antes e guarda outra via em RELATORIOS, junto da evidência.</p>
      <div className="acoes fim">
        <Botao disabled={!!ocupado} onClick={() => fechar(false)}>Cancelar</Botao>
        <Botao variante="primario" disabled={!ultima} ocupado={ocupado === 'gerar'} onClick={() => executar('gerar', async () => {
          const destino = pasta ?? (await escolher())
          if (!destino) return
          const r = await api<{ arquivos: { id?: string }[] }>('gerar_relatorio', { ids, consolidado, pasta: destino, sem_ampliacoes: !ampliar })
          const n = r.arquivos.length
          avisar(`${n === 1 ? 'Relatório salvo' : `${n} relatórios salvos`} em ${destino}`)
          const id = r.arquivos[0]?.id
          if (n === 1) await api('abrir', id ? { arquivo: id } : { local: 'consolidados' })
          fechar(true)
        })}>Gerar PDF</Botao>
      </div>
    </Janela>
  )
}
