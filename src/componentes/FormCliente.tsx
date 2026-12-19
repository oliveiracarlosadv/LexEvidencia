import { useState } from 'react'
import { mascaraDocumento, mascaraTelefone } from '../servicos/formatos'
import { api } from '../servicos/nucleo'
import type { Cliente } from '../servicos/tipos'
import { AreaTexto, Botao, Campo, Janela, useAcao, useAmbiente } from './base'

const VAZIO = { nome: '', documento: '', telefone: '', email: '', endereco: '', observacoes: '' }

export function FormCliente({ cliente, fechar, aoSalvar }: { cliente?: Cliente; fechar: () => void; aoSalvar: (nome: string) => void }) {
  const { avisar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const [v, setV] = useState({ ...VAZIO, ...cliente })
  const m = (k: keyof typeof VAZIO, f = (s: string) => s) => (s: string) => setV((x) => ({ ...x, [k]: f(s) }))
  return (
    <Janela titulo={cliente ? 'Editar cliente' : 'Novo cliente'} larga fechar={fechar}>
      <form className="pilha" onSubmit={(e) => { e.preventDefault(); void executar('salvar', async () => {
        const r = await api<{ nome: string }>('salvar_cliente', v)
        avisar('Cliente salvo.')
        aoSalvar(r.nome)
      }) }}>
        <div className="grade2">
          <Campo rotulo="Nome" value={v.nome} aoMudar={m('nome')} required autoFocus />
          <Campo rotulo="CPF ou CNPJ" value={v.documento} aoMudar={m('documento', mascaraDocumento)} />
          <Campo rotulo="Telefone" value={v.telefone} aoMudar={m('telefone', mascaraTelefone)} inputMode="tel" />
          <Campo rotulo="E-mail" type="email" value={v.email} aoMudar={m('email')} />
        </div>
        <Campo rotulo="Endereço" value={v.endereco} aoMudar={m('endereco')} />
        <AreaTexto rotulo="Observações" value={v.observacoes} aoMudar={m('observacoes')} />
        {cliente && cliente.evidencias > 0 && <p className="suave">As evidências já registradas mantêm o nome informado na captura, mesmo se você mudar o nome aqui.</p>}
        <div className="acoes fim">
          <Botao onClick={fechar}>Cancelar</Botao>
          <Botao type="submit" variante="primario" ocupado={ocupado === 'salvar'}>Salvar cliente</Botao>
        </div>
      </form>
    </Janela>
  )
}
