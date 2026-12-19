import { FolderOpen } from 'lucide-react'
import { Botao, useAcao } from '../../componentes/base'
import { Marca } from '../../componentes/marca'
import { api, escolherPasta } from '../../servicos/nucleo'

export function PastaAusente({ caminho, motivo, atualizar }: { caminho: string; motivo: string; atualizar: () => Promise<void> }) {
  const { ocupado, executar } = useAcao()
  const tentar = (nova?: string) => executar(nova ? 'localizar' : 'tentar', async () => { await api('localizar_pasta', { caminho: nova }); await atualizar() })
  return (
    <main className="acesso">
      <div className="cartao largo">
        <Marca />
        <h1>Pasta dos dados não encontrada</h1>
        <p className="caminho">{caminho}</p>
        <p>{motivo}</p>
        <p>Se ela está em um disco externo ou em uma pasta sincronizada, conecte o disco ou espere a sincronização e tente de novo. Se você mudou a pasta de lugar, indique onde ela está. Nada foi apagado.</p>
        <div className="acoes">
          <Botao variante="primario" ocupado={ocupado === 'tentar'} onClick={() => tentar()}>Tentar de novo</Botao>
          <Botao icone={<FolderOpen size={16} />} ocupado={ocupado === 'localizar'} onClick={async () => {
            const nova = await escolherPasta('Escolha a pasta que contém LEX_EVIDENCIA')
            if (nova) await tentar(nova)
          }}>Localizar pasta</Botao>
        </div>
      </div>
    </main>
  )
}
