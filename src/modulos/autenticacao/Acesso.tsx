import { useState } from 'react'
import { Botao, Campo, useAcao } from '../../componentes/base'
import { Marca } from '../../componentes/marca'
import { api } from '../../servicos/nucleo'
import type { Perfil } from '../../servicos/tipos'

export function Acesso({ aoEntrar, mostrarCodigo }: { aoEntrar: (p: Perfil) => void; mostrarCodigo: (c: string) => void }) {
  const { ocupado, executar } = useAcao()
  const [recuperar, setRecuperar] = useState(false)
  const [email, setEmail] = useState('')
  const [senha, setSenha] = useState('')
  const [codigo, setCodigo] = useState('')
  const enviar = () =>
    executar('enviar', async () => {
      if (recuperar) {
        const r = await api<{ codigo_recuperacao: string }>('recuperar_senha', { email, codigo, nova: senha })
        setRecuperar(false)
        setSenha('')
        mostrarCodigo(r.codigo_recuperacao)
      } else aoEntrar(await api<Perfil>('entrar', { email, senha }))
    })
  return (
    <main className="acesso">
      <form className="cartao" onSubmit={(e) => { e.preventDefault(); void enviar() }}>
        <Marca />
        <h1>{recuperar ? 'Recuperar senha' : 'Entrar'}</h1>
        {recuperar && <p>Use o código de recuperação entregue no cadastro. Sem ele, peça a um administrador que redefina a senha.</p>}
        <Campo rotulo="E-mail" type="email" value={email} aoMudar={setEmail} autoComplete="username" autoFocus required />
        {recuperar && <Campo rotulo="Código de recuperação" value={codigo} aoMudar={setCodigo} autoComplete="off" required />}
        <Campo rotulo={recuperar ? 'Nova senha' : 'Senha'} type="password" value={senha} aoMudar={setSenha}
          autoComplete={recuperar ? 'new-password' : 'current-password'} ajuda={recuperar ? 'Mínimo de 10 caracteres, com letras e números ou símbolos.' : undefined} required />
        <Botao type="submit" variante="primario" ocupado={!!ocupado}>{recuperar ? 'Definir nova senha' : 'Entrar'}</Botao>
        <Botao variante="simples" onClick={() => { setRecuperar(!recuperar); setSenha('') }}>{recuperar ? 'Voltar' : 'Esqueci a senha'}</Botao>
      </form>
    </main>
  )
}
