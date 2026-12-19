import { useState } from 'react'
import { Alerta, Botao, useAcao, useAmbiente } from '../../componentes/base'
import { FormPerfil } from '../../componentes/FormPerfil'
import { mascaraCpf, mascaraTelefone } from '../../servicos/formatos'
import { api, salvarComo } from '../../servicos/nucleo'
import type { PropsConfig } from './Configuracoes'

export function PerfilConfig({ perfil, atualizar }: PropsConfig) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const [v, setV] = useState({ ...perfil, cpf: mascaraCpf(perfil.cpf ?? ''), telefone: mascaraTelefone(perfil.telefone ?? '') })
  return (
    <form className="pilha" onSubmit={(e) => { e.preventDefault(); void executar('salvar', async () => { await api('atualizar_perfil', v); await atualizar(); avisar('Perfil salvo.') }) }}>
      {!perfil.cpf && <Alerta>Sua senha foi redefinida por um administrador. Informe de novo o CPF e o telefone, que estavam cifrados com a senha antiga.</Alerta>}
      <FormPerfil v={v} mudar={(x) => setV({ ...v, ...x })} />
      <p className="suave">As mudanças valem para as próximas capturas. Evidências já registradas mantêm os dados do momento da coleta.</p>
      <div className="acoes">
        <Botao type="submit" variante="primario" ocupado={ocupado === 'salvar'}>Salvar perfil</Botao>
        <Botao ocupado={ocupado === 'dados'} onClick={() => executar('dados', async () => {
          const destino = await salvarComo('meus-dados.json', 'json')
          if (!destino) return
          await api('exportar_meus_dados', { destino })
          avisar('Dados pessoais exportados.')
        })}>Exportar meus dados</Botao>
      </div>
    </form>
  )
}
