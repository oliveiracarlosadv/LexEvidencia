import { DatabaseBackup, FolderOpen } from 'lucide-react'
import { Alerta, Botao, Marcar, Selecao, useAcao, useAmbiente, useDados } from '../../componentes/base'
import { Restauracao } from '../../componentes/Restauracao'
import { dataHora, tamanho } from '../../servicos/formatos'
import { api, escolherPasta } from '../../servicos/nucleo'
import type { Situacao } from './Armazenamento'
import type { PropsConfig } from './Configuracoes'
import { useOpcoes } from './opcao'

interface Item { quando: string; tipo: string; destino: string; tamanho: number; arquivos: number; resultado: string; detalhe: string; existe: boolean }
const RESULTADO: Record<string, string> = { concluido: 'Concluído', parcial: 'Parcial', falha: 'Falhou' }

export function Backups(p: PropsConfig) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const { valor, definir } = useOpcoes(p)
  const lista = useDados<Item[]>('backups')
  const arm = useDados<Situacao>('armazenamento')
  const ultimo = lista.dados?.[0]
  const pasta = (caminho: string | null) => executar('pasta', async () => { await api('definir_pasta_backup', { caminho }); await arm.recarregar() })
  return (
    <div className="pilha">
      <dl className="ficha larga">
        <dt>Último backup</dt><dd>{ultimo ? `${dataHora(ultimo.quando)}, ${RESULTADO[ultimo.resultado]?.toLowerCase()}, ${tamanho(ultimo.tamanho)}` : 'Nenhum'}</dd>
        <dt>Pasta de backups</dt><dd className="caminho">{arm.dados?.backups ?? ''}</dd>
      </dl>
      <Alerta nivel="info">Guarde os backups em outro disco. O arquivo contém as evidências e os dados do escritório sem senha de abertura, então proteja o disco em que ele fica.</Alerta>
      {p.admin ? (
        <>
          <div className="acoes">
            <Botao variante="primario" icone={<DatabaseBackup size={16} />} ocupado={ocupado === 'backup'} onClick={() => executar('backup', async () => {
              try {
                const r = await api<Item>('executar_backup')
                avisar(r.resultado === 'concluido' ? 'Backup concluído e conferido.' : `Backup parcial. ${r.detalhe}`, r.resultado !== 'concluido')
              } finally {
                await lista.recarregar()
              }
            })}>Fazer backup agora</Botao>
            <Botao icone={<FolderOpen size={16} />} onClick={() => executar('e', async () => { const c = await escolherPasta('Escolha a pasta de backups'); if (c) await pasta(c) })}>Escolher pasta de backups</Botao>
            <Botao onClick={() => pasta(null)}>Usar pasta padrão</Botao>
          </div>
          <div className="pilha estreita">
            <Selecao rotulo="Backup automático" valor={valor('backup_frequencia')} aoMudar={definir('backup_frequencia')}
              opcoes={[['desativado', 'Desativado'], ['diario', 'Diário'], ['semanal', 'Semanal'], ['mensal', 'Mensal']]} ajuda="Executado enquanto o aplicativo está aberto. Se o prazo vencer com ele fechado, roda na próxima abertura." />
            <Marcar marcado={valor('backup_ao_encerrar') === 'sim'} aoMudar={(v) => definir('backup_ao_encerrar')(v ? 'sim' : 'nao')}>Fazer backup ao encerrar, se houver novos arquivos</Marcar>
          </div>
        </>
      ) : <p className="suave">Só um administrador pode fazer, configurar e restaurar backups.</p>}
      <section>
        <h2>Backups realizados</h2>
        {lista.dados?.length ? (
          <table className="tabela">
            <thead><tr><th>Data</th><th>Tipo</th><th>Resultado</th><th>Tamanho</th><th>Destino</th></tr></thead>
            <tbody>{lista.dados.map((b) => (
              <tr key={b.quando}>
                <td className="nowrap">{dataHora(b.quando)}</td><td>{b.tipo}</td><td>{RESULTADO[b.resultado]}</td><td>{tamanho(b.tamanho)}</td>
                <td className="quebra">{b.destino}{b.resultado !== 'falha' && !b.existe && <span className="suave"> (não encontrado)</span>}{b.detalhe && <div className="suave">{b.detalhe}</div>}</td>
              </tr>
            ))}</tbody>
          </table>
        ) : <p className="suave">Nenhum backup realizado.</p>}
      </section>
      {p.admin && <section><h2>Restaurar</h2><Restauracao aoConcluir={p.atualizar} /></section>}
    </div>
  )
}
