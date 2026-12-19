import { Camera, UserPlus } from 'lucide-react'
import { useState } from 'react'
import type { Navegar } from '../../App'
import { Alerta, Botao, Cabecalho, Campo, useAcao, useAmbiente, useDados, Vazio } from '../../componentes/base'
import { FormCliente } from '../../componentes/FormCliente'
import { api } from '../../servicos/nucleo'
import type { Cliente, Perfil } from '../../servicos/tipos'
import { filtrarPorCliente } from '../biblioteca/Biblioteca'

const simples = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

export function Clientes({ navegar, perfil }: { navegar: Navegar; perfil: Perfil }) {
  const { avisar, confirmar } = useAmbiente()
  const { executar } = useAcao()
  const { dados, erro, recarregar } = useDados<Cliente[]>('clientes')
  const [texto, setTexto] = useState('')
  const [edicao, setEdicao] = useState<Cliente | 'novo' | null>(null)
  const admin = perfil.papel === 'administrador'
  const lista = dados?.filter((c) => simples([c.nome, c.documento, c.email, c.telefone].join(' ')).includes(simples(texto))) ?? []
  const excluir = async (c: Cliente) => {
    if (!(await confirmar({ titulo: 'Excluir o cadastro?', texto: <p>Os dados de {c.nome} serão apagados. As evidências continuam na biblioteca, com o nome informado na captura. Backups já feitos ainda contêm o cadastro.</p>, confirmar: 'Excluir', perigo: true }))) return
    await executar('excluir', async () => { await api('excluir_cliente', { id: c.id }); avisar('Cadastro excluído.'); await recarregar() })
  }
  return (
    <>
      <Cabecalho titulo="Clientes">
        <Botao variante="primario" icone={<UserPlus size={16} />} onClick={() => setEdicao('novo')}>Novo cliente</Botao>
      </Cabecalho>
      {erro && <Alerta nivel="critico">{erro}</Alerta>}
      {dados?.length === 0 && <Vazio titulo="Nenhum cliente cadastrado."><p>Cadastre o cliente para escolhê-lo na captura.</p></Vazio>}
      {!!dados?.length && (
        <div className="pilha">
          <Campo rotulo="Pesquisar" type="search" value={texto} aoMudar={setTexto} placeholder="Nome, CPF, CNPJ, e-mail ou telefone" />
          {lista.length === 0 ? <Vazio titulo="Nenhum cliente encontrado." /> : (
            <table className="tabela">
              <thead><tr><th>Nome</th><th>CPF ou CNPJ</th><th>Contato</th>{admin && <th>Responsável</th>}<th>Evidências</th><th /></tr></thead>
              <tbody>{lista.map((c) => (
                <tr key={c.id}>
                  <td>{c.nome}</td>
                  <td>{c.documento}</td>
                  <td>{c.telefone}<div className="suave">{c.email}</div></td>
                  {admin && <td>{c.responsavel}</td>}
                  <td className="num">{c.evidencias}</td>
                  <td>
                    <div className="acoes">
                      <Botao variante="primario" icone={<Camera size={16} />} onClick={() => navegar({ tela: 'captura', cliente: c.nome })} aria-label={`Capturar para ${c.nome}`}>Capturar</Botao>
                      <Botao onClick={() => setEdicao(c)} aria-label={`Editar ${c.nome}`}>Editar</Botao>
                      <Botao disabled={!c.evidencias} onClick={() => { filtrarPorCliente(c.nome); navegar({ tela: 'biblioteca' }) }} aria-label={`Ver evidências de ${c.nome}`}>Ver evidências</Botao>
                      <Botao onClick={() => excluir(c)} aria-label={`Excluir ${c.nome}`}>Excluir</Botao>
                    </div>
                  </td>
                </tr>
              ))}</tbody>
            </table>
          )}
        </div>
      )}
      {edicao && <FormCliente cliente={edicao === 'novo' ? undefined : edicao} fechar={() => setEdicao(null)} aoSalvar={() => { setEdicao(null); void recarregar() }} />}
    </>
  )
}
