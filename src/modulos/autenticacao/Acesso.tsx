import { Botao, useAcao } from '../../componentes/base'
import { Marca } from '../../componentes/marca'
import { api } from '../../servicos/nucleo'
import type { Estado, Perfil } from '../../servicos/tipos'

/** Aparece só quando há mais de um usuário ativo. Não há senha: a escolha define em nome de quem se registra. */
export function Acesso({ usuarios, aoEntrar }: { usuarios: Estado['usuarios']; aoEntrar: (p: Perfil) => void }) {
  const { ocupado, executar } = useAcao()
  return (
    <main className="acesso">
      <div className="cartao">
        <Marca />
        <h1>Quem está usando?</h1>
        <p>As capturas e os relatórios saem em nome de quem você escolher.</p>
        {usuarios.map((u) => (
          <Botao key={u.id} ocupado={ocupado === u.id} onClick={() => executar(u.id, async () => aoEntrar(await api<Perfil>('entrar', { id: u.id })))}>
            {u.nome}, {u.orgao} {u.registro}/{u.uf}
          </Botao>
        ))}
      </div>
    </main>
  )
}
