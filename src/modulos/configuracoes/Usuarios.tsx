import { UserPlus } from 'lucide-react'
import { useState } from 'react'
import { Alerta, Botao, Janela, Selecao, useAcao, useAmbiente, useDados } from '../../componentes/base'
import { FormPerfil, PERFIL_VAZIO } from '../../componentes/FormPerfil'
import { api } from '../../servicos/nucleo'
import type { PropsConfig } from './Configuracoes'

interface Usuario { id: string; nome: string; profissao: string; registro: string; orgao: string; uf: string; email: string; papel: string; ativo: boolean; evidencias: number }

export function Usuarios({ perfil, atualizar }: PropsConfig) {
  const { avisar, confirmar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const { dados, erro, recarregar } = useDados<Usuario[]>('usuarios')
  const [novo, setNovo] = useState(false)
  const [v, setV] = useState(PERFIL_VAZIO)
  const [papel, setPapel] = useState('profissional')
  const fechar = () => { setNovo(false); setV(PERFIL_VAZIO) }
  const administrar = (u: Usuario, acao: string, frase: string) => async () => {
    if (!(await confirmar({ titulo: `${frase}?`, texto: <p>{u.nome}, {u.email}</p>, confirmar: frase, perigo: acao === 'desativar' }))) return
    await executar(acao, async () => { await api('administrar_usuario', { id: u.id, acao }); await recarregar(); await atualizar() })
  }
  return (
    <div className="pilha">
      <p>Cada profissional vê só as próprias evidências. Administradores veem todas e cuidam de escritório, armazenamento e backups.</p>
      <p>Com mais de um usuário ativo, o aplicativo pergunta quem está usando ao abrir. Como não há senha, essa divisão organiza o trabalho, mas não impede o acesso de quem usa este computador.</p>
      <div className="acoes"><Botao variante="primario" icone={<UserPlus size={16} />} onClick={() => setNovo(true)}>Novo usuário</Botao></div>
      {erro && <Alerta nivel="critico">{erro}</Alerta>}
      <table className="tabela">
        <thead><tr><th>Nome</th><th>Registro</th><th>Papel</th><th>Evidências</th><th /></tr></thead>
        <tbody>{dados?.map((u) => (
          <tr key={u.id}>
            <td>{u.nome}{!u.ativo && <span className="suave"> (desativado)</span>}<div className="suave">{u.email}</div></td>
            <td>{u.orgao} {u.registro}/{u.uf}</td>
            <td>{u.papel === 'administrador' ? 'Administrador' : 'Profissional'}</td>
            <td className="num">{u.evidencias}</td>
            <td>{u.id !== perfil.id && (
              <div className="acoes">
                <Botao onClick={u.ativo ? administrar(u, 'desativar', 'Desativar usuário') : administrar(u, 'ativar', 'Ativar usuário')}>{u.ativo ? 'Desativar' : 'Ativar'}</Botao>
                <Botao onClick={u.papel === 'administrador' ? administrar(u, 'profissional', 'Tornar profissional') : administrar(u, 'administrador', 'Tornar administrador')}>{u.papel === 'administrador' ? 'Tornar profissional' : 'Tornar administrador'}</Botao>
              </div>
            )}</td>
          </tr>
        ))}</tbody>
      </table>
      {novo && (
        <Janela titulo="Novo usuário" larga fechar={fechar}>
          <form className="pilha" onSubmit={(e) => { e.preventDefault(); void executar('enviar', async () => {
            await api('registrar', { ...v, papel })
            fechar()
            await recarregar()
            await atualizar()
            avisar('Usuário criado.')
          }) }}>
            <FormPerfil v={v} mudar={setV} />
            <Selecao rotulo="Papel" valor={papel} aoMudar={setPapel} opcoes={[['profissional', 'Profissional'], ['administrador', 'Administrador']]} />
            <div className="acoes fim">
              <Botao onClick={fechar}>Cancelar</Botao>
              <Botao type="submit" variante="primario" ocupado={ocupado === 'enviar'}>Criar usuário</Botao>
            </div>
          </form>
        </Janela>
      )}
    </div>
  )
}
