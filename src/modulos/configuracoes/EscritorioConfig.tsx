import { useEffect, useState } from 'react'
import { Alerta, Botao, Campo, useAcao, useAmbiente, useDados } from '../../componentes/base'
import { mascaraDocumento, mascaraTelefone } from '../../servicos/formatos'
import { api, escolherArquivo } from '../../servicos/nucleo'
import type { Escritorio } from '../../servicos/tipos'
import type { PropsConfig } from './Configuracoes'

const VAZIO: Escritorio = { nome: '', cnpj: '', oab: '', endereco: '', telefone: '', email: '', site: '', cor_primaria: '#2F4A2B', cor_secundaria: '#E0B83C', logo: null }

export function EscritorioConfig({ admin }: PropsConfig) {
  const { avisar, confirmar } = useAmbiente()
  const { ocupado, executar } = useAcao()
  const { dados, erro, setDados } = useDados<Escritorio | null>('escritorio')
  const [v, setV] = useState(VAZIO)
  useEffect(() => { if (dados) setV(dados) }, [dados])
  const m = (k: keyof Escritorio, f = (s: string) => s) => (s: string) => setV((x) => ({ ...x, [k]: f(s) }))
  if (erro) return <Alerta nivel="critico">{erro}</Alerta>
  return (
    <form className="pilha" onSubmit={(e) => { e.preventDefault(); void executar('salvar', async () => { setDados(await api<Escritorio>('salvar_escritorio', v)); avisar('Escritório salvo.') }) }}>
      <p>Estes dados formam o papel timbrado dos relatórios. Só aparecem os campos preenchidos.{!admin && ' Só um administrador pode alterá-los.'}</p>
      <fieldset disabled={!admin} className="sem-borda">
        <div className="grade2">
          <Campo rotulo="Nome do escritório ou instituição" value={v.nome} aoMudar={m('nome')} required />
          <Campo rotulo="CNPJ ou CPF" value={v.cnpj} aoMudar={m('cnpj', mascaraDocumento)} ajuda="Aparece completo no relatório." />
          <Campo rotulo="OAB" value={v.oab} aoMudar={m('oab')} ajuda="Exemplo: OAB/PA 12345" />
          <Campo rotulo="Endereço" value={v.endereco} aoMudar={m('endereco')} />
          <Campo rotulo="Telefone" value={v.telefone} aoMudar={m('telefone', mascaraTelefone)} inputMode="tel" />
          <Campo rotulo="E-mail" type="email" value={v.email} aoMudar={m('email')} />
          <Campo rotulo="Site" value={v.site} aoMudar={m('site')} />
          <Campo rotulo="Cor principal" type="color" value={v.cor_primaria} aoMudar={m('cor_primaria')} ajuda="Usada nos títulos. Prefira tons escuros." />
          <Campo rotulo="Cor de apoio" type="color" value={v.cor_secundaria} aoMudar={m('cor_secundaria')} ajuda="Usada no fio sob o cabeçalho." />
        </div>
        <Botao type="submit" variante="primario" ocupado={ocupado === 'salvar'}>Salvar escritório</Botao>
      </fieldset>
      <section>
        <h2>Logotipo</h2>
        {v.logo ? <div className="logo-escritorio"><img src={v.logo} alt="Logotipo do escritório" /></div> : <p className="suave">Nenhum logotipo enviado.</p>}
        {admin && (
          <div className="acoes">
            <Botao disabled={!dados} ocupado={ocupado === 'logo'} onClick={() => executar('logo', async () => {
              const caminho = await escolherArquivo('Escolha o logotipo', 'Imagens', ['png', 'jpg', 'jpeg', 'svg'])
              if (caminho) setDados(await api<Escritorio>('definir_logo', { caminho }))
            })}>{v.logo ? 'Substituir logotipo' : 'Enviar logotipo'}</Botao>
            {v.logo && <Botao onClick={async () => { if (await confirmar({ titulo: 'Remover o logotipo?', texto: <p>Os próximos relatórios sairão sem logotipo.</p>, confirmar: 'Remover', perigo: true })) await executar('remover', async () => setDados(await api<Escritorio>('definir_logo'))) }}>Remover</Botao>}
          </div>
        )}
        {admin && !dados && <p className="suave">Salve os dados do escritório para enviar o logotipo.</p>}
      </section>
    </form>
  )
}
