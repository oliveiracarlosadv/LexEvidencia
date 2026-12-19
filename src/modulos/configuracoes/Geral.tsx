import { Alerta, Marcar, Selecao } from '../../componentes/base'
import type { PropsConfig } from './Configuracoes'
import { useOpcoes } from './opcao'

export function Geral(p: PropsConfig) {
  const { valor, definir } = useOpcoes(p)
  return (
    <div className="pilha estreita">
      <Selecao rotulo="Aparência" valor={valor('tema')} aoMudar={definir('tema')} opcoes={[['sistema', 'Igual ao sistema'], ['claro', 'Clara'], ['escuro', 'Escura']]} />
      {!p.admin && <Alerta nivel="info">As opções abaixo só podem ser alteradas por um administrador.</Alerta>}
      <Marcar disabled={!p.admin} marcado={valor('consultar_ip') === 'sim'} aoMudar={(v) => definir('consultar_ip')(v ? 'sim' : 'nao')}>
        Consultar o IP público durante a captura. A consulta usa ipify.org e, se ele falhar, Amazon ou icanhazip.com. Nenhum conteúdo é enviado.
      </Marcar>
      <Marcar disabled={!p.admin} marcado={valor('ocultar_janela') === 'sim'} aoMudar={(v) => definir('ocultar_janela')(v ? 'sim' : 'nao')}>
        Ocultar a janela do Lex Evidencia ao capturar a tela
      </Marcar>
      <Selecao disabled={!p.admin} rotulo="Avisar quando o espaço livre for menor que" valor={valor('alerta_espaco_gb')} aoMudar={definir('alerta_espaco_gb')} opcoes={['1', '2', '5', '10', '20'].map((g) => [g, `${g} GB`])} />
    </div>
  )
}
