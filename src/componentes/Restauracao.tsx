import { ArchiveRestore } from 'lucide-react'
import { useState } from 'react'
import { dataHora, tamanho } from '../servicos/formatos'
import { api, escolherArquivo } from '../servicos/nucleo'
import { Alerta, Botao, Marcar, useAcao, useAmbiente } from './base'

interface Inspecao {
  criado_em: string
  versao: string
  avisos: string[]
  tamanho: number
  novos: number
  iguais: number
  conflitos: number
  lista_novos: string[]
  lista_conflitos: string[]
  dados: { evidencias: number; usuarios: number; atividades: number; escritorio: string | null }
}

/** Confere o backup, mostra o que será recuperado e só então restaura. */
export function Restauracao({ aoConcluir }: { aoConcluir: () => Promise<void> }) {
  const { ocupado, executar } = useAcao()
  const { avisar, confirmar } = useAmbiente()
  const [caminho, setCaminho] = useState('')
  const [i, setI] = useState<Inspecao | null>(null)
  const [substituir, setSubstituir] = useState(false)

  const escolher = () =>
    executar('inspecionar', async () => {
      const c = await escolherArquivo('Escolha o backup', 'Backup do Lex Evidencia', ['zip'])
      if (!c) return
      setI(null)
      setSubstituir(false)
      setI(await api<Inspecao>('inspecionar_backup', { caminho: c }))
      setCaminho(c)
    })
  const restaurar = async () => {
    const sim = await confirmar({
      titulo: 'Restaurar este backup?',
      texto: (
        <>
          <p>Usuários, escritório, configurações e registros voltam ao estado de {dataHora(i!.criado_em)}. Registros criados depois deixam de aparecer na biblioteca, mas seus arquivos continuam na pasta.</p>
          <p>Antes, o aplicativo faz um backup do estado atual, se houver dados. Ao terminar, será preciso entrar de novo.</p>
        </>
      ),
      confirmar: 'Restaurar',
      perigo: true,
    })
    if (!sim) return
    await executar('restaurar', async () => {
      const r = await api<{ restaurados: number }>('restaurar_backup', { caminho, confirmado: true, substituir_conflitos: substituir })
      avisar(`Backup restaurado. ${r.restaurados} arquivo(s) recuperado(s).`)
      await aoConcluir()
    })
  }
  return (
    <div className="pilha">
      <Botao icone={<ArchiveRestore size={16} />} ocupado={ocupado === 'inspecionar'} onClick={escolher}>Escolher arquivo de backup</Botao>
      {i && (
        <div className="quadro">
          <p><strong>Backup íntegro.</strong> Todos os arquivos foram conferidos pelo hash.</p>
          <dl className="ficha">
            <dt>Criado em</dt><dd>{dataHora(i.criado_em)} (versão {i.versao}, {tamanho(i.tamanho)})</dd>
            <dt>Conteúdo</dt><dd>{i.dados.evidencias} evidência(s), {i.dados.usuarios} usuário(s), {i.dados.atividades} atividade(s)</dd>
            <dt>Escritório</dt><dd>{i.dados.escritorio ?? 'Não cadastrado'}</dd>
            <dt>Arquivos a recuperar</dt><dd>{i.novos}</dd>
            <dt>Já existentes e iguais</dt><dd>{i.iguais}</dd>
            <dt>Existentes e diferentes</dt><dd>{i.conflitos}</dd>
          </dl>
          {i.avisos.length > 0 && <Alerta>{i.avisos.join(' ')}</Alerta>}
          {i.novos > 0 && <Lista titulo="Ver arquivos a recuperar" itens={i.lista_novos} total={i.novos} />}
          {i.conflitos > 0 && (
            <>
              <Lista titulo="Ver arquivos diferentes" itens={i.lista_conflitos} total={i.conflitos} />
              <Marcar marcado={substituir} aoMudar={setSubstituir}>Trocar os arquivos diferentes pelos do backup. A versão atual é renomeada e mantida na mesma pasta.</Marcar>
            </>
          )}
          <Botao variante="primario" ocupado={ocupado === 'restaurar'} onClick={restaurar}>Restaurar backup</Botao>
        </div>
      )}
    </div>
  )
}

function Lista({ titulo, itens, total }: { titulo: string; itens: string[]; total: number }) {
  return (
    <details>
      <summary>{titulo}</summary>
      <ul className="lista-arquivos">{itens.map((x) => <li key={x}>{x}</li>)}</ul>
      {total > itens.length && <p>e mais {total - itens.length}.</p>}
    </details>
  )
}
