import { FolderOpen, FolderPlus, Trash2 } from 'lucide-react'
import { useEffect } from 'react'
import { Botao, useAcao, useAmbiente } from '../../componentes/base'
import { Marca } from '../../componentes/marca'
import { api, escolherPasta } from '../../servicos/nucleo'

interface Props { caminho: string; motivo: string; sistema: string; atualizar: () => Promise<void> }

export function PastaAusente({ caminho, motivo, sistema, atualizar }: Props) {
  const { ocupado, executar } = useAcao()
  const { avisar } = useAmbiente()

  // Volta sozinho quando a pasta reaparece: restaurada da Lixeira, disco conectado ou sincronização concluída.
  useEffect(() => {
    let ativo = true
    let t: number
    const conferir = async () => {
      const achou = await api('localizar_pasta').then(() => true, () => false)
      if (!ativo) return
      if (achou) void atualizar()
      else t = window.setTimeout(conferir, 3000)
    }
    t = window.setTimeout(conferir, 3000)
    return () => { ativo = false; window.clearTimeout(t) }
  }, [atualizar])

  const escolherNova = async () => {
    const nova = await escolherPasta('Escolha a nova pasta do Lex Evidencia')
    if (!nova) return
    await executar('nova', async () => {
      await api('recomecar')
      try {
        const r = await api<{ existente: boolean }>('definir_pasta_inicial', { caminho: nova })
        if (r.existente) avisar('Dados encontrados nesta pasta.')
      } finally {
        await atualizar()
      }
    })
  }
  const localizar = async () => {
    const nova = await escolherPasta('Escolha a pasta que contém LEX_EVIDENCIA')
    if (nova) await executar('localizar', async () => { await api('localizar_pasta', { caminho: nova }); await atualizar() })
  }
  const restaurar = sistema === 'macos' ? 'Colocar de Volta' : 'Restaurar'
  return (
    <main className="acesso">
      <div className="cartao largo">
        <Marca />
        <h1>A pasta das evidências foi excluída ou não foi encontrada</h1>
        <p className="caminho">{caminho}</p>
        <p>{motivo}</p>
        <section>
          <h2>Escolher uma nova pasta</h2>
          <p>O aplicativo começa vazio nela: você refaz o seu cadastro ou restaura um backup. As evidências da pasta anterior não vão junto.</p>
          <Botao variante="primario" icone={<FolderPlus size={16} />} ocupado={ocupado === 'nova'} onClick={escolherNova}>Escolher nova pasta</Botao>
        </section>
        <section>
          <h2>Recuperar a pasta anterior</h2>
          <p>Se ela estiver na Lixeira, clique nela com o botão direito e escolha {restaurar}. Se estiver em um disco externo ou sincronizado, conecte o disco ou espere a sincronização. O aplicativo continua sozinho quando ela voltar.</p>
          <div className="acoes">
            <Botao icone={<Trash2 size={16} />} ocupado={ocupado === 'lixeira'} onClick={() => executar('lixeira', () => api('abrir_lixeira'))}>Abrir a Lixeira</Botao>
            <Botao icone={<FolderOpen size={16} />} ocupado={ocupado === 'localizar'} onClick={localizar}>Indicar onde ela está</Botao>
          </div>
        </section>
      </div>
    </main>
  )
}
