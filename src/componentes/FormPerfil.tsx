import { mascaraCpf, mascaraTelefone } from '../servicos/formatos'
import { Campo, Selecao } from './base'

export interface DadosPerfil {
  nome: string
  cpf: string
  profissao: string
  registro: string
  orgao: string
  uf: string
  email: string
  telefone: string
}
export const PERFIL_VAZIO: DadosPerfil = { nome: '', cpf: '', profissao: '', registro: '', orgao: '', uf: '', email: '', telefone: '' }
const UFS = 'AC AL AP AM BA CE DF ES GO MA MT MS MG PA PB PR PE PI RJ RN RS RO RR SC SP SE TO'.split(' ')

export function FormPerfil({ v, mudar }: { v: DadosPerfil; mudar: (v: DadosPerfil) => void }) {
  const m = (k: keyof DadosPerfil, f = (s: string) => s) => (s: string) => mudar({ ...v, [k]: f(s) })
  return (
    <div className="grade2">
      <Campo rotulo="Nome completo" value={v.nome} aoMudar={m('nome')} autoComplete="name" required />
      <Campo rotulo="CPF" value={v.cpf} aoMudar={m('cpf', mascaraCpf)} inputMode="numeric" ajuda="Guardado cifrado. Aparece parcialmente oculto nos relatórios." required />
      <Campo rotulo="Profissão" value={v.profissao} aoMudar={m('profissao')} required />
      <Campo rotulo="Órgão de registro" value={v.orgao} aoMudar={m('orgao')} placeholder="OAB, CRC, CREA" required />
      <Campo rotulo="Número de registro" value={v.registro} aoMudar={m('registro')} required />
      <Selecao rotulo="Estado do registro" valor={v.uf} aoMudar={m('uf')} opcoes={[['', 'Selecione'], ...UFS.map((u): [string, string] => [u, u])]} />
      <Campo rotulo="E-mail" type="email" value={v.email} aoMudar={m('email')} autoComplete="email" required />
      <Campo rotulo="Telefone" value={v.telefone} aoMudar={m('telefone', mascaraTelefone)} inputMode="tel" required />
    </div>
  )
}
