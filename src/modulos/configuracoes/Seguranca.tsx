import { useState } from 'react'
import { Botao, Campo, Selecao, useAcao, useAmbiente } from '../../componentes/base'
import { api } from '../../servicos/nucleo'
import type { PropsConfig } from './Configuracoes'
import { useOpcoes } from './opcao'

export function Seguranca(p: PropsConfig) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const { valor, definir } = useOpcoes(p)
  const [atual, setAtual] = useState('')
  const [nova, setNova] = useState('')
  const [repetida, setRepetida] = useState('')
  const [senhaCodigo, setSenhaCodigo] = useState('')
  return (
    <div className="pilha estreita">
      <form className="pilha" onSubmit={(e) => { e.preventDefault(); void executar('senha', async () => {
        if (nova !== repetida) throw { codigo: 'validacao', mensagem: 'As senhas digitadas são diferentes.' }
        await api('alterar_senha', { atual, nova })
        setAtual(''); setNova(''); setRepetida('')
        avisar('Senha alterada.')
        await p.atualizar()
      }) }}>
        <h2>Alterar senha</h2>
        <Campo rotulo="Senha atual" type="password" autoComplete="current-password" value={atual} aoMudar={setAtual} required />
        <Campo rotulo="Nova senha" type="password" autoComplete="new-password" value={nova} aoMudar={setNova} ajuda="Mínimo de 10 caracteres, com letras e números ou símbolos." required />
        <Campo rotulo="Repita a nova senha" type="password" autoComplete="new-password" value={repetida} aoMudar={setRepetida} required />
        <div><Botao type="submit" variante="primario" ocupado={ocupado === 'senha'}>Alterar senha</Botao></div>
      </form>
      <form className="pilha" onSubmit={(e) => { e.preventDefault(); void executar('codigo', async () => p.mostrarCodigo((await api<{ codigo_recuperacao: string }>('novo_codigo', { atual: senhaCodigo })).codigo_recuperacao)) }}>
        <h2>Código de recuperação</h2>
        <p>Gerar um novo código invalida o anterior.</p>
        <Campo rotulo="Senha atual" type="password" autoComplete="current-password" value={senhaCodigo} aoMudar={setSenhaCodigo} required />
        <div><Botao type="submit" ocupado={ocupado === 'codigo'}>Gerar novo código</Botao></div>
      </form>
      <section>
        <h2>Bloqueio por inatividade</h2>
        <Selecao disabled={!p.admin} rotulo="Encerrar a sessão depois de" valor={valor('bloqueio_minutos')} aoMudar={definir('bloqueio_minutos')}
          opcoes={[['5', '5 minutos'], ['15', '15 minutos'], ['30', '30 minutos'], ['60', '1 hora'], ['0', 'Nunca']]} />
      </section>
      <section>
        <h2>Como os dados são protegidos</h2>
        <p>A senha é guardada como hash Argon2id. CPF e telefone são cifrados com uma chave que só a sua senha ou o código de recuperação abrem.</p>
        <p>As imagens e os demais registros ficam sem cifra na pasta que você escolheu, para que possam ser examinados por terceiros. Ative a criptografia de disco do sistema (FileVault, BitLocker ou LUKS) para protegê-los em caso de perda do computador.</p>
      </section>
    </div>
  )
}
