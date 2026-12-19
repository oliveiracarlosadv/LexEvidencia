import { FolderOpen } from 'lucide-react'
import { useState } from 'react'
import { Alerta, Botao, Janela, useAcao, useAmbiente, useDados } from '../../componentes/base'
import { dataHora, tamanho } from '../../servicos/formatos'
import { api, escolherPasta } from '../../servicos/nucleo'
import type { PropsConfig } from './Configuracoes'

export interface Situacao {
  principal: string
  evidencias: string
  relatorios: string
  backups: string
  dados: string
  ocupado: number
  quantidade: number
  livre: number | null
  ultima_gravacao: string | null
  anteriores: { caminho: string; arquivos: number; acessivel: boolean }[]
  alertas: { nivel: 'aviso' | 'critico'; texto: string }[]
}

export function Armazenamento({ admin, atualizar }: PropsConfig) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const { dados: s, erro, recarregar } = useDados<Situacao>('armazenamento')
  const [nova, setNova] = useState<string | null>(null)
  const mudar = (modo: 'copiar' | 'manter') =>
    executar(modo, async () => {
      const r = await api<{ copiados: number }>('alterar_pasta', { caminho: nova, modo })
      avisar(modo === 'copiar' ? `${r.copiados} arquivo(s) copiado(s) e conferido(s). A pasta anterior foi mantida.` : 'Novos registros usarão a nova pasta.')
      setNova(null)
      await Promise.all([recarregar(), atualizar()])
    })
  const abrir = (local: string) => executar('abrir', () => api('abrir', { local }))
  if (erro) return <Alerta nivel="critico">{erro}</Alerta>
  if (!s) return <p className="suave">Calculando o espaço ocupado.</p>
  return (
    <div className="pilha">
      {s.alertas.map((a) => <Alerta key={a.texto} nivel={a.nivel}>{a.texto}</Alerta>)}
      <dl className="ficha larga">
        <dt>Pasta principal</dt><dd className="caminho">{s.principal}</dd>
        <dt>Evidências</dt><dd className="caminho">{s.evidencias}</dd>
        <dt>Relatórios</dt><dd className="caminho">{s.relatorios}</dd>
        <dt>Backups</dt><dd className="caminho">{s.backups}</dd>
        <dt>Banco de dados</dt><dd className="caminho">{s.dados}</dd>
        <dt>Espaço ocupado</dt><dd>{tamanho(s.ocupado)} em {s.quantidade} arquivo(s)</dd>
        <dt>Espaço disponível</dt><dd>{tamanho(s.livre)}</dd>
        <dt>Última gravação</dt><dd>{dataHora(s.ultima_gravacao)}</dd>
      </dl>
      <div className="acoes">
        {admin && <Botao variante="primario" icone={<FolderOpen size={16} />} onClick={() => executar('escolher', async () => setNova(await escolherPasta('Escolha a nova pasta principal')))}>Alterar pasta principal</Botao>}
        <Botao onClick={() => abrir('principal')}>Abrir pasta principal</Botao>
      </div>
      {!admin && <p className="suave">Só um administrador pode alterar a pasta principal.</p>}
      {s.anteriores.length > 0 && (
        <section>
          <h2>Pastas anteriores em uso</h2>
          <ul>{s.anteriores.map((a) => <li key={a.caminho}><span className="caminho">{a.caminho}</span>, {a.arquivos} arquivo(s){a.acessivel ? '' : ', inacessível'}</li>)}</ul>
        </section>
      )}
      {nova && (
        <Janela titulo="Alterar pasta principal" fechar={() => !ocupado && setNova(null)}>
          <p className="caminho">{nova}</p>
          <p><strong>Copiar tudo:</strong> leva arquivos e configurações para a nova pasta e confere cada cópia. A pasta anterior não é apagada.</p>
          <p>Nos dois casos, o banco de dados passa para a nova pasta.</p>
          <p><strong>Só novos registros:</strong> os arquivos atuais ficam onde estão e continuam acessíveis enquanto o disco estiver conectado.</p>
          <div className="acoes fim">
            <Botao disabled={!!ocupado} onClick={() => setNova(null)}>Cancelar</Botao>
            <Botao disabled={!!ocupado} ocupado={ocupado === 'manter'} onClick={() => mudar('manter')}>Só novos registros</Botao>
            <Botao variante="primario" disabled={!!ocupado} ocupado={ocupado === 'copiar'} onClick={() => mudar('copiar')}>Copiar tudo</Botao>
          </div>
        </Janela>
      )}
    </div>
  )
}
