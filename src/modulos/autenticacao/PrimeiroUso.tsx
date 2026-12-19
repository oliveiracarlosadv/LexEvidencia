import { FolderOpen } from 'lucide-react'
import { useState } from 'react'
import { Botao, Campo, useAcao, useAmbiente } from '../../componentes/base'
import { FormPerfil, PERFIL_VAZIO } from '../../componentes/FormPerfil'
import { Marca } from '../../componentes/marca'
import { Restauracao } from '../../componentes/Restauracao'
import { api, escolherPasta } from '../../servicos/nucleo'
import type { Estado } from '../../servicos/tipos'

export function PrimeiroUso({ estado, atualizar, mostrarCodigo }: { estado: Estado; atualizar: () => Promise<void>; mostrarCodigo: (c: string) => void }) {
  const { ocupado, executar } = useAcao()
  const { avisar } = useAmbiente()
  const [dados, setDados] = useState(PERFIL_VAZIO)
  const [senha, setSenha] = useState('')
  const [repetida, setRepetida] = useState('')
  const [restaurar, setRestaurar] = useState(false)

  const pasta = () =>
    executar('pasta', async () => {
      const caminho = await escolherPasta('Escolha a pasta principal do Lex Evidencia')
      if (!caminho) return
      const r = await api<{ existente: boolean }>('definir_pasta_inicial', { caminho })
      if (r.existente) avisar('Dados encontrados nesta pasta. Entre com o seu cadastro.')
      await atualizar()
    })
  const criar = () =>
    executar('criar', async () => {
      if (senha !== repetida) throw { codigo: 'validacao', mensagem: 'As senhas digitadas são diferentes.' }
      mostrarCodigo((await api<{ codigo_recuperacao: string }>('registrar', { ...dados, senha })).codigo_recuperacao)
    })

  return (
    <main className="acesso">
      <div className="cartao largo">
        <Marca />
        <h1>Preparar o aplicativo</h1>
        <section>
          <h2>Pasta principal</h2>
          <p>Tudo fica na pasta que você escolher: cadastros, evidências, relatórios e backups. Pode ser em Documentos, em outro disco ou em um SSD externo. O aplicativo cria nela a pasta LEX_EVIDENCIA. Se ela já existir com dados, eles serão usados.</p>
          {estado.pasta && <p className="caminho">{estado.pasta}</p>}
          <Botao variante={estado.pasta ? 'secundario' : 'primario'} icone={<FolderOpen size={16} />} ocupado={ocupado === 'pasta'} onClick={pasta}>
            {estado.pasta ? 'Escolher outra pasta' : 'Escolher pasta'}
          </Botao>
        </section>
        {estado.pasta && !restaurar && (
          <form onSubmit={(e) => { e.preventDefault(); void criar() }}>
            <h2>Seu cadastro</h2>
            <p>O primeiro usuário é o administrador. Tudo fica neste computador.</p>
            <FormPerfil v={dados} mudar={setDados} />
            <div className="grade2">
              <Campo rotulo="Senha" type="password" autoComplete="new-password" value={senha} aoMudar={setSenha} ajuda="Mínimo de 10 caracteres, com letras e números ou símbolos." required />
              <Campo rotulo="Repita a senha" type="password" autoComplete="new-password" value={repetida} aoMudar={setRepetida} required />
            </div>
            <div className="acoes">
              <Botao type="submit" variante="primario" ocupado={ocupado === 'criar'}>Criar cadastro</Botao>
              <Botao variante="simples" onClick={() => setRestaurar(true)}>Já tenho um backup</Botao>
            </div>
          </form>
        )}
        {restaurar && (
          <section>
            <h2>Restaurar um backup</h2>
            <Restauracao aoConcluir={atualizar} />
            <Botao variante="simples" onClick={() => setRestaurar(false)}>Voltar ao cadastro</Botao>
          </section>
        )}
      </div>
    </main>
  )
}
